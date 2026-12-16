//! Static ROM set descriptors for the Data East Tumblepop Bootleg / SemiCom / Unico
//! 68000 hardware family (21 sets from audited MAME `mame0289`
//! `src/mame/dataeast/tumbleb.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::tumbleb::DRIVER_ID;

const SUPRTRIO_REFRESH_HZ: f64 = 7_000_000.0 / (442.0 * 274.0);

const SCREEN_58HZ: ScreenSpec =
    ScreenSpec { width: 320, height: 240, refresh_hz: 58.0, orientation: Orientation::Horizontal };

const SCREEN_60HZ: ScreenSpec =
    ScreenSpec { width: 320, height: 240, refresh_hz: 60.0, orientation: Orientation::Horizontal };

const SCREEN_SUPRTRIO: ScreenSpec = ScreenSpec {
    width: 320,
    height: 240,
    refresh_hz: SUPRTRIO_REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// --- tumbleb (Tumble Pop (bootleg)) ---

static TUMBLEB_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "thumbpop.12",
        size: 0x40000,
        crc32: 0x0c984703,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "thumbpop.13",
        size: 0x40000,
        crc32: 0x864c4053,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static TUMBLEB_TILEGFX: &[RomEntry] = &[
    RomEntry {
        name: "thumbpop.19",
        size: 0x40000,
        crc32: 0x0795aab4,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "thumbpop.18",
        size: 0x40000,
        crc32: 0xad58df43,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static TUMBLEB_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "map-01.rom",
        size: 0x80000,
        crc32: 0xe81ffa09,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "map-00.rom",
        size: 0x80000,
        crc32: 0x8c879cfe,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static TUMBLEB_OKI: &[RomEntry] = &[RomEntry {
    name: "thumbpop.snd",
    size: 0x80000,
    crc32: 0xfabbf15d,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static TUMBLEB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: TUMBLEB_MAINCPU },
    RomRegionDesc { name: "tilegfx", total_size: 0x80000, fill_byte: 0, entries: TUMBLEB_TILEGFX },
    RomRegionDesc { name: "sprgfx", total_size: 0x100000, fill_byte: 0, entries: TUMBLEB_SPRGFX },
    RomRegionDesc { name: "oki", total_size: 0x80000, fill_byte: 0, entries: TUMBLEB_OKI },
];

static SET_TUMBLEB: RomSetDesc = RomSetDesc {
    shortname: "tumbleb",
    parent: Some("tumblep"),
    bios: None,
    description: "Tumble Pop (bootleg)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_58HZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TUMBLEB_REGIONS,
};

// --- tumbleb2 (Tumble Pop (bootleg with PIC)) ---

static TUMBLEB2_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "wj-2",
        size: 0x40000,
        crc32: 0x34b016e1,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "wj-3",
        size: 0x40000,
        crc32: 0x89501c71,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static TUMBLEB2_TILEGFX: &[RomEntry] = &[
    RomEntry {
        name: "wj-9",
        size: 0x40000,
        crc32: 0x0795aab4,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "wj-8",
        size: 0x40000,
        crc32: 0xad58df43,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static TUMBLEB2_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "wj-6",
        size: 0x40000,
        crc32: 0xee91db18,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "wj-7",
        size: 0x40000,
        crc32: 0x87cffb06,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "wj-4",
        size: 0x40000,
        crc32: 0x79a29725,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "wj-5",
        size: 0x40000,
        crc32: 0xdda8932e,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static TUMBLEB2_OKI: &[RomEntry] = &[RomEntry {
    name: "wj-1",
    size: 0x80000,
    crc32: 0xfabbf15d,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static TUMBLEB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: TUMBLEB2_MAINCPU },
    RomRegionDesc { name: "tilegfx", total_size: 0x80000, fill_byte: 0, entries: TUMBLEB2_TILEGFX },
    RomRegionDesc { name: "sprgfx", total_size: 0x100000, fill_byte: 0, entries: TUMBLEB2_SPRGFX },
    RomRegionDesc { name: "oki", total_size: 0x80000, fill_byte: 0, entries: TUMBLEB2_OKI },
];

static SET_TUMBLEB2: RomSetDesc = RomSetDesc {
    shortname: "tumbleb2",
    parent: Some("tumblep"),
    bios: None,
    description: "Tumble Pop (bootleg with PIC)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_58HZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TUMBLEB2_REGIONS,
};

// --- jumpkids (Jump Kids) ---

static JUMPKIDS_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "23-ic29.15c",
        size: 0x40000,
        crc32: 0x6ba11e91,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "24-ic30.17c",
        size: 0x40000,
        crc32: 0x5795d98b,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static JUMPKIDS_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "22-ic19.3c",
    size: 0x08000,
    crc32: 0xbd619530,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static JUMPKIDS_TILEGFX: &[RomEntry] = &[
    RomEntry {
        name: "30-ic125.15j",
        size: 0x40000,
        crc32: 0x44b9a089,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "29-ic124.13j",
        size: 0x40000,
        crc32: 0x3f98ec69,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static JUMPKIDS_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "25-ic69.1g",
        size: 0x40000,
        crc32: 0x176ae857,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "28-ic131.1l",
        size: 0x40000,
        crc32: 0xed837757,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "26-ic70.2g",
        size: 0x40000,
        crc32: 0xe8b34980,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "27-ic100.1j",
        size: 0x40000,
        crc32: 0x3918dda3,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static JUMPKIDS_OKI2: &[RomEntry] = &[RomEntry {
    name: "21-ic17.1c",
    size: 0x80000,
    crc32: 0xe5094f75,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static JUMPKIDS_OKI: &[RomEntry] = &[RomEntry {
    name: "ic18.2c",
    size: 0x20000,
    crc32: 0xa63736c3,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static JUMPKIDS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: JUMPKIDS_MAINCPU },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: JUMPKIDS_AUDIOCPU,
    },
    RomRegionDesc { name: "tilegfx", total_size: 0x80000, fill_byte: 0, entries: JUMPKIDS_TILEGFX },
    RomRegionDesc { name: "sprgfx", total_size: 0x100000, fill_byte: 0, entries: JUMPKIDS_SPRGFX },
    RomRegionDesc { name: "oki2", total_size: 0x80000, fill_byte: 0, entries: JUMPKIDS_OKI2 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: JUMPKIDS_OKI },
];

static SET_JUMPKIDS: RomSetDesc = RomSetDesc {
    shortname: "jumpkids",
    parent: None,
    bios: None,
    description: "Jump Kids",
    year: "1993",
    manufacturer: "Comad",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JUMPKIDS_REGIONS,
};

// --- pangpang (Pang Pang) ---

static PANGPANG_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "2.bin",
        size: 0x40000,
        crc32: 0x45436666,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "3.bin",
        size: 0x40000,
        crc32: 0x2725cbe7,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static PANGPANG_TILEGFX_RAW: &[RomEntry] = &[
    RomEntry {
        name: "11.bin",
        size: 0x40000,
        crc32: 0xa2b9fec8,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x40000,
        crc32: 0x4f59d7b9,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x40000,
        crc32: 0x1ebbc4f1,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x40000,
        crc32: 0xcd544173,
        offset: 0xc0000,
        flags: RomFlags::NONE,
    },
];

static PANGPANG_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "8.bin",
        size: 0x40000,
        crc32: 0xea0fa1e0,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "9.bin",
        size: 0x40000,
        crc32: 0x1da5fe49,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "4.bin",
        size: 0x40000,
        crc32: 0x4f282eb1,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "5.bin",
        size: 0x40000,
        crc32: 0x00694df9,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static PANGPANG_OKI: &[RomEntry] = &[RomEntry {
    name: "1.bin",
    size: 0x80000,
    crc32: 0xe722bb02,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static PANGPANG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: PANGPANG_MAINCPU },
    RomRegionDesc {
        name: "tilegfx_raw",
        total_size: 0x100000,
        fill_byte: 0,
        entries: PANGPANG_TILEGFX_RAW,
    },
    RomRegionDesc { name: "sprgfx", total_size: 0x100000, fill_byte: 0, entries: PANGPANG_SPRGFX },
    RomRegionDesc { name: "oki", total_size: 0x80000, fill_byte: 0, entries: PANGPANG_OKI },
];

static SET_PANGPANG: RomSetDesc = RomSetDesc {
    shortname: "pangpang",
    parent: None,
    bios: None,
    description: "Pang Pang",
    year: "1994",
    manufacturer: "Dong Gue La Mi Ltd.",
    driver_id: DRIVER_ID,
    screen: SCREEN_58HZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PANGPANG_REGIONS,
};

// --- suprtrio (Super Trio) ---

static SUPRTRIO_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "rom2",
        size: 0x40000,
        crc32: 0x4102e59d,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rom1",
        size: 0x40000,
        crc32: 0xcc3a83c3,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static SUPRTRIO_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "rom4l",
    size: 0x10000,
    crc32: 0x466aa96d,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static SUPRTRIO_TILEGFX_RAW: &[RomEntry] = &[
    RomEntry {
        name: "rom4",
        size: 0x80000,
        crc32: 0xcd2dfae4,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom5",
        size: 0x80000,
        crc32: 0x4e64da64,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static SUPRTRIO_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "rom9l",
        size: 0x40000,
        crc32: 0xcc45f437,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rom8l",
        size: 0x40000,
        crc32: 0x9bc90169,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rom7l",
        size: 0x40000,
        crc32: 0xbfc7c756,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rom6l",
        size: 0x40000,
        crc32: 0xbb3499af,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static SUPRTRIO_OKI_RAW: &[RomEntry] = &[
    RomEntry {
        name: "rom3h",
        size: 0x80000,
        crc32: 0x34ea7ec9,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom3l",
        size: 0x20000,
        crc32: 0x1b73233b,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static SUPRTRIO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: SUPRTRIO_MAINCPU },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: SUPRTRIO_AUDIOCPU,
    },
    RomRegionDesc {
        name: "tilegfx_raw",
        total_size: 0x100000,
        fill_byte: 0,
        entries: SUPRTRIO_TILEGFX_RAW,
    },
    RomRegionDesc { name: "sprgfx", total_size: 0x100000, fill_byte: 0, entries: SUPRTRIO_SPRGFX },
    RomRegionDesc { name: "oki_raw", total_size: 0xa0000, fill_byte: 0, entries: SUPRTRIO_OKI_RAW },
];

static SET_SUPRTRIO: RomSetDesc = RomSetDesc {
    shortname: "suprtrio",
    parent: None,
    bios: None,
    description: "Super Trio",
    year: "1994",
    manufacturer: "Gameace",
    driver_id: DRIVER_ID,
    screen: SCREEN_SUPRTRIO,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SUPRTRIO_REGIONS,
};

// --- fncywld (Fancy World - Earth of Crisis (set 1)) ---

static FNCYWLD_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "01_fw02.bin",
        size: 0x80000,
        crc32: 0xecb978c1,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "02_fw03.bin",
        size: 0x80000,
        crc32: 0x2d233b42,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static FNCYWLD_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "05_fw06.bin",
        size: 0x40000,
        crc32: 0xe141ecdc,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "06_fw07.bin",
        size: 0x40000,
        crc32: 0x0058a812,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "03_fw04.bin",
        size: 0x40000,
        crc32: 0x6ad38c14,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "04_fw05.bin",
        size: 0x40000,
        crc32: 0xb8d079a6,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static FNCYWLD_TILEGFX: &[RomEntry] = &[
    RomEntry {
        name: "08_fw09.bin",
        size: 0x40000,
        crc32: 0xa4a00de9,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "07_fw08.bin",
        size: 0x40000,
        crc32: 0xb48cd1d4,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "10_fw11.bin",
        size: 0x40000,
        crc32: 0xf21bab48,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "09_fw10.bin",
        size: 0x40000,
        crc32: 0x6aea8e0f,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static FNCYWLD_OKI: &[RomEntry] = &[RomEntry {
    name: "00_fw01.bin",
    size: 0x40000,
    crc32: 0xb395fe01,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static FNCYWLD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: FNCYWLD_MAINCPU },
    RomRegionDesc { name: "sprgfx", total_size: 0x100000, fill_byte: 0, entries: FNCYWLD_SPRGFX },
    RomRegionDesc { name: "tilegfx", total_size: 0x100000, fill_byte: 0, entries: FNCYWLD_TILEGFX },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: FNCYWLD_OKI },
];

static SET_FNCYWLD: RomSetDesc = RomSetDesc {
    shortname: "fncywld",
    parent: None,
    bios: None,
    description: "Fancy World - Earth of Crisis (set 1)",
    year: "1996",
    manufacturer: "Unico",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: FNCYWLD_REGIONS,
};

// --- magipur (Magic Purple) ---

static MAGIPUR_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "unico_2-27c040.bin",
        size: 0x80000,
        crc32: 0x135c5de7,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "unico_3-27c040.bin",
        size: 0x80000,
        crc32: 0xee4b16da,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static MAGIPUR_SPRGFX_RAW: &[RomEntry] = &[
    RomEntry {
        name: "unico_4-27c040.bin",
        size: 0x80000,
        crc32: 0xe460a77d,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "unico_5-27c040.bin",
        size: 0x80000,
        crc32: 0x79c53627,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static MAGIPUR_TILEGFX_RAW: &[RomEntry] = &[
    RomEntry {
        name: "unico_6-27c040.bin",
        size: 0x80000,
        crc32: 0xb25b5872,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "unico_7-27c040.bin",
        size: 0x80000,
        crc32: 0xd3c3a672,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static MAGIPUR_OKI: &[RomEntry] = &[RomEntry {
    name: "unico_1-27c020.bin",
    size: 0x40000,
    crc32: 0x84dcf771,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static MAGIPUR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: MAGIPUR_MAINCPU },
    RomRegionDesc {
        name: "sprgfx_raw",
        total_size: 0x100000,
        fill_byte: 0,
        entries: MAGIPUR_SPRGFX_RAW,
    },
    RomRegionDesc {
        name: "tilegfx_raw",
        total_size: 0x100000,
        fill_byte: 0,
        entries: MAGIPUR_TILEGFX_RAW,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: MAGIPUR_OKI },
];

static SET_MAGIPUR: RomSetDesc = RomSetDesc {
    shortname: "magipur",
    parent: None,
    bios: None,
    description: "Magic Purple",
    year: "1996",
    manufacturer: "Unico",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: MAGIPUR_REGIONS,
};

// --- metlsavr (Metal Saver) ---

static METLSAVR_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "first-3.ub18",
        size: 0x40000,
        crc32: 0x87bf4ed2,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "first-4.ub17",
        size: 0x40000,
        crc32: 0x667a494d,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static METLSAVR_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "first-2.ua7",
    size: 0x10000,
    crc32: 0x49505edf,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static METLSAVR_USER1: &[RomEntry] = &[RomEntry {
    name: "protdata.bin",
    size: 0x200,
    crc32: 0x17aa17a9,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static METLSAVR_OKI: &[RomEntry] = &[RomEntry {
    name: "first-1.uc1",
    size: 0x40000,
    crc32: 0xe943dacb,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static METLSAVR_TILEGFX: &[RomEntry] = &[
    RomEntry {
        name: "first-5.rom5",
        size: 0x40000,
        crc32: 0xdd4af746,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "first-6.rom6",
        size: 0x40000,
        crc32: 0x808b0e0b,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static METLSAVR_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "first-7.uor1",
        size: 0x80000,
        crc32: 0xa6816747,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "first-8.uor2",
        size: 0x80000,
        crc32: 0x377020e5,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "first-9.uor3",
        size: 0x80000,
        crc32: 0xfccf1bb7,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "first-10.uor4",
        size: 0x80000,
        crc32: 0xa22b587b,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];

static METLSAVR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0,
        entries: METLSAVR_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: METLSAVR_AUDIOCPU,
    },
    RomRegionDesc { name: "user1", total_size: 0x200, fill_byte: 0, entries: METLSAVR_USER1 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: METLSAVR_OKI },
    RomRegionDesc { name: "tilegfx", total_size: 0x80000, fill_byte: 0, entries: METLSAVR_TILEGFX },
    RomRegionDesc { name: "sprgfx", total_size: 0x200000, fill_byte: 0, entries: METLSAVR_SPRGFX },
];

static SET_METLSAVR: RomSetDesc = RomSetDesc {
    shortname: "metlsavr",
    parent: None,
    bios: None,
    description: "Metal Saver",
    year: "1994",
    manufacturer: "First Amusement",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: METLSAVR_REGIONS,
};

// --- magicbal (Magicball Fighting (Korea)) ---

static MAGICBAL_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "jb17",
        size: 0x40000,
        crc32: 0x501e64dd,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jb18",
        size: 0x40000,
        crc32: 0x84dcdf68,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static MAGICBAL_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ub5",
    size: 0x10000,
    crc32: 0x48a9e99d,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static MAGICBAL_USER1: &[RomEntry] = &[RomEntry {
    name: "protdata.bin",
    size: 0x200,
    crc32: 0xfb67d20d,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static MAGICBAL_OKI: &[RomEntry] = &[RomEntry {
    name: "uc1",
    size: 0x40000,
    crc32: 0x6e4cec27,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static MAGICBAL_TILEGFX: &[RomEntry] = &[
    RomEntry {
        name: "rom5",
        size: 0x40000,
        crc32: 0xb9561ae0,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rom6",
        size: 0x40000,
        crc32: 0xb03a19ea,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static MAGICBAL_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "uor1",
        size: 0x80000,
        crc32: 0x1835ac6f,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor2",
        size: 0x80000,
        crc32: 0xc9db161e,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor3",
        size: 0x80000,
        crc32: 0x69f54d5a,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor4",
        size: 0x80000,
        crc32: 0x3736eef4,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];

static MAGICBAL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0,
        entries: MAGICBAL_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: MAGICBAL_AUDIOCPU,
    },
    RomRegionDesc { name: "user1", total_size: 0x200, fill_byte: 0, entries: MAGICBAL_USER1 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: MAGICBAL_OKI },
    RomRegionDesc { name: "tilegfx", total_size: 0x80000, fill_byte: 0, entries: MAGICBAL_TILEGFX },
    RomRegionDesc { name: "sprgfx", total_size: 0x200000, fill_byte: 0, entries: MAGICBAL_SPRGFX },
];

static SET_MAGICBAL: RomSetDesc = RomSetDesc {
    shortname: "magicbal",
    parent: None,
    bios: None,
    description: "Magicball Fighting (Korea)",
    year: "1994",
    manufacturer: "SemiCom",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: MAGICBAL_REGIONS,
};

// --- chokchok (Choky! Choky!) ---

static CHOKCHOK_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ub18.bin",
        size: 0x40000,
        crc32: 0xb183852a,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ub17.bin",
        size: 0x40000,
        crc32: 0xecdb45ca,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static CHOKCHOK_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ub5.bin",
    size: 0x10000,
    crc32: 0x30c2171d,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static CHOKCHOK_PROTECTION: &[RomEntry] = &[RomEntry {
    name: "p87c52ebpn.bin",
    size: 0x2000,
    crc32: 0x0d6b4918,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static CHOKCHOK_OKI: &[RomEntry] = &[RomEntry {
    name: "uc1.bin",
    size: 0x40000,
    crc32: 0xf3f57abd,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

// Canonical 2-chip SemiCom tilegfx_raw: [even_ab, odd_ab]
static CHOKCHOK_TILEGFX_RAW: &[RomEntry] = &[
    RomEntry {
        name: "srom6.bin",
        size: 0x80000,
        crc32: 0x31d5715d,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "srom5.bin",
        size: 0x80000,
        crc32: 0x836608b8,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static CHOKCHOK_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "uor1.bin",
        size: 0x80000,
        crc32: 0xded6642a,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor2.bin",
        size: 0x80000,
        crc32: 0x493f9516,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor3.bin",
        size: 0x80000,
        crc32: 0xe2dc3e12,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor4.bin",
        size: 0x80000,
        crc32: 0x6f377530,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];

static CHOKCHOK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0,
        entries: CHOKCHOK_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: CHOKCHOK_AUDIOCPU,
    },
    RomRegionDesc {
        name: "protection",
        total_size: 0x2000,
        fill_byte: 0,
        entries: CHOKCHOK_PROTECTION,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: CHOKCHOK_OKI },
    RomRegionDesc {
        name: "tilegfx_raw",
        total_size: 0x100000,
        fill_byte: 0,
        entries: CHOKCHOK_TILEGFX_RAW,
    },
    RomRegionDesc { name: "sprgfx", total_size: 0x200000, fill_byte: 0, entries: CHOKCHOK_SPRGFX },
];

static SET_CHOKCHOK: RomSetDesc = RomSetDesc {
    shortname: "chokchok",
    parent: None,
    bios: None,
    description: "Choky! Choky!",
    year: "1995",
    manufacturer: "SemiCom",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CHOKCHOK_REGIONS,
};

// --- wlstar (Wonder League Star - Sok-Magicball Fighting (Korea)) ---

static WLSTAR_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "n-3.u818",
        size: 0x40000,
        crc32: 0xf01bc623,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "n-4.u817",
        size: 0x40000,
        crc32: 0xfc3e829b,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static WLSTAR_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ua7",
    size: 0x10000,
    crc32: 0x90cafa5f,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static WLSTAR_PROTECTION: &[RomEntry] = &[RomEntry {
    name: "87c52.mcu",
    size: 0x2000,
    crc32: 0xab5e2a7e,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static WLSTAR_OKI: &[RomEntry] = &[RomEntry {
    name: "ua1",
    size: 0x40000,
    crc32: 0xde217d30,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static WLSTAR_TILEGFX_RAW: &[RomEntry] = &[
    RomEntry {
        name: "6.srom6",
        size: 0x80000,
        crc32: 0x34ace2a8,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.srom5",
        size: 0x80000,
        crc32: 0xf7f8c859,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static WLSTAR_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "7.udr1",
        size: 0x80000,
        crc32: 0x6e47c31d,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "8.udr2",
        size: 0x80000,
        crc32: 0x09c5d57c,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "9.udr3",
        size: 0x80000,
        crc32: 0x3ec064f0,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "10.udr4",
        size: 0x80000,
        crc32: 0xb4693cdd,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];

static WLSTAR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: WLSTAR_MAINCPU },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: WLSTAR_AUDIOCPU },
    RomRegionDesc {
        name: "protection",
        total_size: 0x2000,
        fill_byte: 0,
        entries: WLSTAR_PROTECTION,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: WLSTAR_OKI },
    RomRegionDesc {
        name: "tilegfx_raw",
        total_size: 0x100000,
        fill_byte: 0,
        entries: WLSTAR_TILEGFX_RAW,
    },
    RomRegionDesc { name: "sprgfx", total_size: 0x200000, fill_byte: 0, entries: WLSTAR_SPRGFX },
];

static SET_WLSTAR: RomSetDesc = RomSetDesc {
    shortname: "wlstar",
    parent: None,
    bios: None,
    description: "Wonder League Star - Sok-Magicball Fighting (Korea)",
    year: "1995",
    manufacturer: "Mijin",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: WLSTAR_REGIONS,
};

// --- htchctch (Hatch Catch) ---

static HTCHCTCH_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "p03.b16",
        size: 0x20000,
        crc32: 0xeff14c40,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "p04.b17",
        size: 0x20000,
        crc32: 0x6991483a,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static HTCHCTCH_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "p02.b5",
    size: 0x10000,
    crc32: 0xc5a03186,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static HTCHCTCH_PROTECTION: &[RomEntry] = &[RomEntry {
    name: "87c51fa.bin",
    size: 0x2000,
    crc32: 0xa30312f3,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static HTCHCTCH_OKI: &[RomEntry] = &[RomEntry {
    name: "p01.c1",
    size: 0x20000,
    crc32: 0x18c06829,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static HTCHCTCH_TILEGFX: &[RomEntry] = &[
    RomEntry {
        name: "p06srom5.bin",
        size: 0x40000,
        crc32: 0x3d2cbb0d,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "p07srom6.bin",
        size: 0x40000,
        crc32: 0x0207949c,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static HTCHCTCH_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "p08uor1.bin",
        size: 0x20000,
        crc32: 0x6811e7b6,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "p09uor2.bin",
        size: 0x20000,
        crc32: 0x1c6549cf,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "p10uor3.bin",
        size: 0x20000,
        crc32: 0x6462e6e0,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "p11uor4.bin",
        size: 0x20000,
        crc32: 0x9c511d98,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static HTCHCTCH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0,
        entries: HTCHCTCH_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: HTCHCTCH_AUDIOCPU,
    },
    RomRegionDesc {
        name: "protection",
        total_size: 0x2000,
        fill_byte: 0,
        entries: HTCHCTCH_PROTECTION,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: HTCHCTCH_OKI },
    RomRegionDesc { name: "tilegfx", total_size: 0x80000, fill_byte: 0, entries: HTCHCTCH_TILEGFX },
    RomRegionDesc { name: "sprgfx", total_size: 0x80000, fill_byte: 0, entries: HTCHCTCH_SPRGFX },
];

static SET_HTCHCTCH: RomSetDesc = RomSetDesc {
    shortname: "htchctch",
    parent: None,
    bios: None,
    description: "Hatch Catch",
    year: "1995",
    manufacturer: "SemiCom",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HTCHCTCH_REGIONS,
};

// --- cookbib (Cookie & Bibi (set 1)) ---

static COOKBIB_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "prg1.ub16",
        size: 0x20000,
        crc32: 0xcda6335f,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "prg2.ub17",
        size: 0x20000,
        crc32: 0x2664a335,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static COOKBIB_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "prg-s.ub5",
    size: 0x10000,
    crc32: 0x547d6ea3,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static COOKBIB_USER1: &[RomEntry] = &[RomEntry {
    name: "protdata.bin",
    size: 0x200,
    crc32: 0xa77d13f4,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static COOKBIB_OKI: &[RomEntry] = &[RomEntry {
    name: "sound.uc1",
    size: 0x20000,
    crc32: 0x545e19b6,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static COOKBIB_TILEGFX: &[RomEntry] = &[
    RomEntry {
        name: "srom5.bin",
        size: 0x40000,
        crc32: 0x73a46e43,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "srom6.bin",
        size: 0x40000,
        crc32: 0xade2dbec,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static COOKBIB_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "uor1.bin",
        size: 0x20000,
        crc32: 0xa7d91f23,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor2.bin",
        size: 0x20000,
        crc32: 0x9aacbec2,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor3.bin",
        size: 0x20000,
        crc32: 0x3fee0c3c,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor4.bin",
        size: 0x20000,
        crc32: 0xbed9ed2d,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static COOKBIB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: COOKBIB_MAINCPU },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: COOKBIB_AUDIOCPU,
    },
    RomRegionDesc { name: "user1", total_size: 0x200, fill_byte: 0, entries: COOKBIB_USER1 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: COOKBIB_OKI },
    RomRegionDesc { name: "tilegfx", total_size: 0x80000, fill_byte: 0, entries: COOKBIB_TILEGFX },
    RomRegionDesc { name: "sprgfx", total_size: 0x80000, fill_byte: 0, entries: COOKBIB_SPRGFX },
];

static SET_COOKBIB: RomSetDesc = RomSetDesc {
    shortname: "cookbib",
    parent: None,
    bios: None,
    description: "Cookie & Bibi (set 1)",
    year: "1995",
    manufacturer: "SemiCom",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: COOKBIB_REGIONS,
};

// --- cookbiba (Cookie & Bibi (set 2)) ---

static COOKBIBA_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "d13.u818",
        size: 0x20000,
        crc32: 0x19c75b1f,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "d14.u817",
        size: 0x20000,
        crc32: 0x0021349f,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static COOKBIBA_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "d12.ub5",
    size: 0x10000,
    crc32: 0x0a16e0b4,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static COOKBIBA_USER1: &[RomEntry] = &[RomEntry {
    name: "cookbiba_protdata.bin",
    size: 0x200,
    crc32: 0x7f05b832,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static COOKBIBA_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "d17.uor1",
        size: 0x20000,
        crc32: 0x2fab7c2d,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "d18.uor2",
        size: 0x20000,
        crc32: 0x341750a0,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "d19.uor3",
        size: 0x20000,
        crc32: 0x343d2e41,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "d20.uor4",
        size: 0x20000,
        crc32: 0xc35cc03d,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static COOKBIBA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0,
        entries: COOKBIBA_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: COOKBIBA_AUDIOCPU,
    },
    RomRegionDesc { name: "user1", total_size: 0x200, fill_byte: 0, entries: COOKBIBA_USER1 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: COOKBIB_OKI },
    RomRegionDesc { name: "tilegfx", total_size: 0x80000, fill_byte: 0, entries: COOKBIB_TILEGFX },
    RomRegionDesc { name: "sprgfx", total_size: 0x80000, fill_byte: 0, entries: COOKBIBA_SPRGFX },
];

static SET_COOKBIBA: RomSetDesc = RomSetDesc {
    shortname: "cookbiba",
    parent: Some("cookbib"),
    bios: None,
    description: "Cookie & Bibi (set 2)",
    year: "1995",
    manufacturer: "SemiCom",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: COOKBIBA_REGIONS,
};

// --- carket (Carket Ball) ---

static CARKET_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "27020.ub18",
        size: 0x20000,
        crc32: 0x3bedee05,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "27020.ub17",
        size: 0x20000,
        crc32: 0xb43fb7b6,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static CARKET_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "27512.ub5",
    size: 0x10000,
    crc32: 0x750516fe,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static CARKET_USER1: &[RomEntry] = &[RomEntry {
    name: "carket_protdata.bin",
    size: 0x200,
    crc32: 0x5778470a,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static CARKET_OKI: &[RomEntry] = &[RomEntry {
    name: "27010.uc1",
    size: 0x20000,
    crc32: 0xb825bb9c,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static CARKET_TILEGFX_RAW: &[RomEntry] = &[
    RomEntry {
        name: "27040.srom6",
        size: 0x80000,
        crc32: 0x0291be4c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27040.srom5",
        size: 0x80000,
        crc32: 0xd3e2c243,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static CARKET_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "27020.uor1",
        size: 0x40000,
        crc32: 0xe6a94756,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "27020.uor2",
        size: 0x40000,
        crc32: 0xf7158b76,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "27020.uor3",
        size: 0x40000,
        crc32: 0x9295c315,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "27020.uor4",
        size: 0x40000,
        crc32: 0x333f1ed1,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static CARKET_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: CARKET_MAINCPU },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: CARKET_AUDIOCPU },
    RomRegionDesc { name: "user1", total_size: 0x200, fill_byte: 0, entries: CARKET_USER1 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: CARKET_OKI },
    RomRegionDesc {
        name: "tilegfx_raw",
        total_size: 0x100000,
        fill_byte: 0,
        entries: CARKET_TILEGFX_RAW,
    },
    RomRegionDesc { name: "sprgfx", total_size: 0x100000, fill_byte: 0, entries: CARKET_SPRGFX },
];

static SET_CARKET: RomSetDesc = RomSetDesc {
    shortname: "carket",
    parent: None,
    bios: None,
    description: "Carket Ball",
    year: "1996",
    manufacturer: "SemiCom",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CARKET_REGIONS,
};

// --- wondl96 (Wonder League '96 (Korea)) ---

static WONDL96_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ub17.bin",
        size: 0x40000,
        crc32: 0x41d8e03c,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ub18.bin",
        size: 0x40000,
        crc32: 0x0e4963af,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static WONDL96_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ub5.bin",
    size: 0x10000,
    crc32: 0xd99d19c4,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static WONDL96_PROTECTION: &[RomEntry] = &[RomEntry {
    name: "87c52.mcu",
    size: 0x2000,
    crc32: 0x6f4c659a,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static WONDL96_OKI: &[RomEntry] = &[RomEntry {
    name: "uc1.bin",
    size: 0x40000,
    crc32: 0x0e7913e6,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static WONDL96_TILEGFX_RAW: &[RomEntry] = &[
    RomEntry {
        name: "srom6.bin",
        size: 0x80000,
        crc32: 0x2f364e54,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "srom5.bin",
        size: 0x80000,
        crc32: 0xdb8010c3,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static WONDL96_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "uor1.bin",
        size: 0x80000,
        crc32: 0xe1e9eebb,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor2.bin",
        size: 0x80000,
        crc32: 0xddebfe83,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor3.bin",
        size: 0x80000,
        crc32: 0x7efe4d67,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor4.bin",
        size: 0x80000,
        crc32: 0x7b1596d1,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];

static WONDL96_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: WONDL96_MAINCPU },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: WONDL96_AUDIOCPU,
    },
    RomRegionDesc {
        name: "protection",
        total_size: 0x2000,
        fill_byte: 0,
        entries: WONDL96_PROTECTION,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: WONDL96_OKI },
    RomRegionDesc {
        name: "tilegfx_raw",
        total_size: 0x100000,
        fill_byte: 0,
        entries: WONDL96_TILEGFX_RAW,
    },
    RomRegionDesc { name: "sprgfx", total_size: 0x200000, fill_byte: 0, entries: WONDL96_SPRGFX },
];

static SET_WONDL96: RomSetDesc = RomSetDesc {
    shortname: "wondl96",
    parent: None,
    bios: None,
    description: "Wonder League '96 (Korea)",
    year: "1996",
    manufacturer: "SemiCom",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: WONDL96_REGIONS,
};

// --- sdfight (SD Fighters (Korea)) ---

// [odd_rom (u818), even_rom (u817)]
static SDFIGHT_MAINCPU_RAW: &[RomEntry] = &[
    RomEntry {
        name: "u818",
        size: 0x80000,
        crc32: 0xa60e5b22,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u817",
        size: 0x80000,
        crc32: 0x9f284f4d,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static SDFIGHT_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ua7",
    size: 0x10000,
    crc32: 0xc3d36da4,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static SDFIGHT_USER1: &[RomEntry] = &[RomEntry {
    name: "protdata.bin",
    size: 0x200,
    crc32: 0xefb8b822,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static SDFIGHT_OKI: &[RomEntry] = &[RomEntry {
    name: "uc1",
    size: 0x40000,
    crc32: 0x535cae2c,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

// Canonical 4-chip SemiCom tilegfx_raw: [even_ab, odd_ab, even_cd, odd_cd]
static SDFIGHT_TILEGFX_RAW: &[RomEntry] = &[
    RomEntry {
        name: "10.ug12",
        size: 0x80000,
        crc32: 0xa5a3bfa2,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.ug11",
        size: 0x80000,
        crc32: 0xbf809ccd,
        offset: 0x080000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.ui12",
        size: 0x80000,
        crc32: 0x71e6b78d,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.ui11",
        size: 0x80000,
        crc32: 0x3bc8aa6d,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];

static SDFIGHT_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "11.uk2",
        size: 0x80000,
        crc32: 0xd006fadc,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "12.uk3",
        size: 0x80000,
        crc32: 0x2a2f4153,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "5.uj2",
        size: 0x80000,
        crc32: 0xf1246cbf,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6.uj3",
        size: 0x80000,
        crc32: 0xd346878c,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "13.uk4",
        size: 0x80000,
        crc32: 0x9bc40774,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "14.uk5",
        size: 0x80000,
        crc32: 0xa1e61674,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "7.uj4",
        size: 0x80000,
        crc32: 0xdbdece8a,
        offset: 0x300000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "8.uj5",
        size: 0x80000,
        crc32: 0x60be7dd1,
        offset: 0x300001,
        flags: RomFlags::SKIP_1,
    },
];

static SDFIGHT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x100000,
        fill_byte: 0,
        entries: SDFIGHT_MAINCPU_RAW,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: SDFIGHT_AUDIOCPU,
    },
    RomRegionDesc { name: "user1", total_size: 0x200, fill_byte: 0, entries: SDFIGHT_USER1 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: SDFIGHT_OKI },
    RomRegionDesc {
        name: "tilegfx_raw",
        total_size: 0x200000,
        fill_byte: 0,
        entries: SDFIGHT_TILEGFX_RAW,
    },
    RomRegionDesc { name: "sprgfx", total_size: 0x400000, fill_byte: 0, entries: SDFIGHT_SPRGFX },
];

static SET_SDFIGHT: RomSetDesc = RomSetDesc {
    shortname: "sdfight",
    parent: None,
    bios: None,
    description: "SD Fighters (Korea)",
    year: "1996",
    manufacturer: "SemiCom / Tirano",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SDFIGHT_REGIONS,
};

// --- bcstry (B.C. Story (set 1)) ---

// [odd_rom (ic35), even_rom (ic62)]
static BCSTRY_MAINCPU_RAW: &[RomEntry] = &[
    RomEntry {
        name: "bcstry_u.35",
        size: 0x40000,
        crc32: 0xd25b80a4,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcstry_u.62",
        size: 0x40000,
        crc32: 0x7f7aa244,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];

static BCSTRY_AUDIOCPU_RAW: &[RomEntry] = &[RomEntry {
    name: "bcstry_u.21",
    size: 0x10000,
    crc32: 0x3ba072d4,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static BCSTRY_USER1: &[RomEntry] = &[RomEntry {
    name: "protdata.bin",
    size: 0x200,
    crc32: 0xe84e328c,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static BCSTRY_OKI: &[RomEntry] = &[RomEntry {
    name: "bcstry_u.64",
    size: 0x40000,
    crc32: 0x23f0e0fe,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

// Canonical 4-chip SemiCom tilegfx_raw: [even_ab, odd_ab, even_cd, odd_cd]
static BCSTRY_TILEGFX_RAW: &[RomEntry] = &[
    RomEntry {
        name: "bcstry_u.109",
        size: 0x80000,
        crc32: 0xeb04d37a,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcstry_u.113",
        size: 0x80000,
        crc32: 0x746ecdd7,
        offset: 0x080000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcstry_u.110",
        size: 0x80000,
        crc32: 0x1bfe65c3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcstry_u.111",
        size: 0x80000,
        crc32: 0xc8bf3a3c,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];

static BCSTRY_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "bcstry_u.100",
        size: 0x80000,
        crc32: 0x8c11cbed,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bcstry_u.106",
        size: 0x80000,
        crc32: 0x5219bcbf,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bcstry_u.99",
        size: 0x80000,
        crc32: 0xcdb1af87,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bcstry_u.105",
        size: 0x80000,
        crc32: 0x8166b596,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bcstry_u.104",
        size: 0x80000,
        crc32: 0x377c0c71,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bcstry_u.108",
        size: 0x80000,
        crc32: 0x442307ed,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bcstry_u.102",
        size: 0x80000,
        crc32: 0x71b40ece,
        offset: 0x300000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bcstry_u.107",
        size: 0x80000,
        crc32: 0xab3c923a,
        offset: 0x300001,
        flags: RomFlags::SKIP_1,
    },
];

static BCSTRY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x80000,
        fill_byte: 0,
        entries: BCSTRY_MAINCPU_RAW,
    },
    RomRegionDesc {
        name: "audiocpu_raw",
        total_size: 0x10000,
        fill_byte: 0,
        entries: BCSTRY_AUDIOCPU_RAW,
    },
    RomRegionDesc { name: "user1", total_size: 0x200, fill_byte: 0, entries: BCSTRY_USER1 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: BCSTRY_OKI },
    RomRegionDesc {
        name: "tilegfx_raw",
        total_size: 0x200000,
        fill_byte: 0,
        entries: BCSTRY_TILEGFX_RAW,
    },
    RomRegionDesc { name: "sprgfx", total_size: 0x400000, fill_byte: 0, entries: BCSTRY_SPRGFX },
];

static SET_BCSTRY: RomSetDesc = RomSetDesc {
    shortname: "bcstry",
    parent: None,
    bios: None,
    description: "B.C. Story (set 1)",
    year: "1997",
    manufacturer: "SemiCom / Tirano",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BCSTRY_REGIONS,
};

// --- bcstrya (B.C. Story (set 2)) ---

static BCSTRYA_MAINCPU_RAW: &[RomEntry] = &[
    RomEntry {
        name: "prg1.ic35",
        size: 0x40000,
        crc32: 0x2c55100a,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prg2.ic62",
        size: 0x40000,
        crc32: 0xf54c0a96,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];

static BCSTRYA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x80000,
        fill_byte: 0,
        entries: BCSTRYA_MAINCPU_RAW,
    },
    RomRegionDesc {
        name: "audiocpu_raw",
        total_size: 0x10000,
        fill_byte: 0,
        entries: BCSTRY_AUDIOCPU_RAW,
    },
    RomRegionDesc { name: "user1", total_size: 0x200, fill_byte: 0, entries: BCSTRY_USER1 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: BCSTRY_OKI },
    RomRegionDesc {
        name: "tilegfx_raw",
        total_size: 0x200000,
        fill_byte: 0,
        entries: BCSTRY_TILEGFX_RAW,
    },
    RomRegionDesc { name: "sprgfx", total_size: 0x400000, fill_byte: 0, entries: BCSTRY_SPRGFX },
];

static SET_BCSTRYA: RomSetDesc = RomSetDesc {
    shortname: "bcstrya",
    parent: Some("bcstry"),
    bios: None,
    description: "B.C. Story (set 2)",
    year: "1997",
    manufacturer: "SemiCom / Tirano",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BCSTRYA_REGIONS,
};

// --- semibase (MuHanSeungBu (SemiCom Baseball) (Korea)) ---

static SEMIBASE_MAINCPU_RAW: &[RomEntry] = &[
    RomEntry {
        name: "ic35.68k",
        size: 0x40000,
        crc32: 0xd2249605,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic62.68k",
        size: 0x40000,
        crc32: 0x85ea81c3,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];

static SEMIBASE_AUDIOCPU_RAW: &[RomEntry] = &[RomEntry {
    name: "ic21.z80",
    size: 0x10000,
    crc32: 0xd95c64d0,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static SEMIBASE_USER1: &[RomEntry] = &[RomEntry {
    name: "protdata.bin",
    size: 0x200,
    crc32: 0xecbf2163,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static SEMIBASE_OKI: &[RomEntry] = &[RomEntry {
    name: "ic64.snd",
    size: 0x40000,
    crc32: 0x8a60649c,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

// Canonical 4-chip SemiCom tilegfx_raw: [even_ab, odd_ab, even_cd, odd_cd]
static SEMIBASE_TILEGFX_RAW: &[RomEntry] = &[
    RomEntry {
        name: "ic109.gfx",
        size: 0x80000,
        crc32: 0x2b86e983,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic113.gfx",
        size: 0x80000,
        crc32: 0xe39b6610,
        offset: 0x080000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic110.gfx",
        size: 0x80000,
        crc32: 0xbba4a015,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic111.gfx",
        size: 0x80000,
        crc32: 0x61133b63,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];

static SEMIBASE_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "ic100.gfx",
        size: 0x80000,
        crc32: 0x01c3d12a,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic106.gfx",
        size: 0x80000,
        crc32: 0xdb282ac2,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic99.gfx",
        size: 0x80000,
        crc32: 0x349df821,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic105.gfx",
        size: 0x80000,
        crc32: 0xf7caa81c,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic104.gfx",
        size: 0x80000,
        crc32: 0x51a5d38a,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic108.gfx",
        size: 0x80000,
        crc32: 0xb253d60e,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic102.gfx",
        size: 0x80000,
        crc32: 0x3caefe97,
        offset: 0x300000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic107.gfx",
        size: 0x80000,
        crc32: 0x68109898,
        offset: 0x300001,
        flags: RomFlags::SKIP_1,
    },
];

static SEMIBASE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x80000,
        fill_byte: 0,
        entries: SEMIBASE_MAINCPU_RAW,
    },
    RomRegionDesc {
        name: "audiocpu_raw",
        total_size: 0x10000,
        fill_byte: 0,
        entries: SEMIBASE_AUDIOCPU_RAW,
    },
    RomRegionDesc { name: "user1", total_size: 0x200, fill_byte: 0, entries: SEMIBASE_USER1 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: SEMIBASE_OKI },
    RomRegionDesc {
        name: "tilegfx_raw",
        total_size: 0x200000,
        fill_byte: 0,
        entries: SEMIBASE_TILEGFX_RAW,
    },
    RomRegionDesc { name: "sprgfx", total_size: 0x400000, fill_byte: 0, entries: SEMIBASE_SPRGFX },
];

static SET_SEMIBASE: RomSetDesc = RomSetDesc {
    shortname: "semibase",
    parent: None,
    bios: None,
    description: "MuHanSeungBu (SemiCom Baseball) (Korea)",
    year: "1997",
    manufacturer: "SemiCom / DMD",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SEMIBASE_REGIONS,
};

// --- dquizgo (Date Quiz Go Go (Korea)) ---

static DQUIZGO_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ub18",
        size: 0x80000,
        crc32: 0x07f869f2,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ub17",
        size: 0x80000,
        crc32: 0x0b96ab14,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
];

static DQUIZGO_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ub5",
    size: 0x10000,
    crc32: 0xe40481da,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static DQUIZGO_PROTECTION: &[RomEntry] = &[RomEntry {
    name: "87c51rap.bin",
    size: 0x2000,
    crc32: 0x03bc1f83,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static DQUIZGO_OKI: &[RomEntry] = &[RomEntry {
    name: "uc1",
    size: 0x40000,
    crc32: 0xd0f4c4ba,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

// First 0x40000 of each 0x80000 ROM used (upper 0x40000 ignored via ROM_IGNORE)
static DQUIZGO_TILEGFX_RAW: &[RomEntry] = &[
    RomEntry {
        name: "srom5",
        size: 0x80000,
        crc32: 0xf1cdd21d,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "srom6",
        size: 0x80000,
        crc32: 0xf848939e,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static DQUIZGO_SPRGFX: &[RomEntry] = &[
    RomEntry {
        name: "uor1",
        size: 0x80000,
        crc32: 0xb4912bf6,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor2",
        size: 0x80000,
        crc32: 0xb011cf93,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor3",
        size: 0x80000,
        crc32: 0xd96c3582,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uor4",
        size: 0x80000,
        crc32: 0x77ff23eb,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];

static DQUIZGO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: DQUIZGO_MAINCPU },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0,
        entries: DQUIZGO_AUDIOCPU,
    },
    RomRegionDesc {
        name: "protection",
        total_size: 0x2000,
        fill_byte: 0,
        entries: DQUIZGO_PROTECTION,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0, entries: DQUIZGO_OKI },
    RomRegionDesc {
        name: "tilegfx_raw",
        total_size: 0x100000,
        fill_byte: 0,
        entries: DQUIZGO_TILEGFX_RAW,
    },
    RomRegionDesc { name: "sprgfx", total_size: 0x200000, fill_byte: 0, entries: DQUIZGO_SPRGFX },
];

static SET_DQUIZGO: RomSetDesc = RomSetDesc {
    shortname: "dquizgo",
    parent: None,
    bios: None,
    description: "Date Quiz Go Go (Korea)",
    year: "1998",
    manufacturer: "SemiCom / AceVer",
    driver_id: DRIVER_ID,
    screen: SCREEN_60HZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DQUIZGO_REGIONS,
};

/// All 21 static ROM set descriptors for the Data East Tumblepop Bootleg / SemiCom / Unico family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &SET_TUMBLEB,
    &SET_TUMBLEB2,
    &SET_JUMPKIDS,
    &SET_PANGPANG,
    &SET_SUPRTRIO,
    &SET_FNCYWLD,
    &SET_MAGIPUR,
    &SET_METLSAVR,
    &SET_MAGICBAL,
    &SET_CHOKCHOK,
    &SET_WLSTAR,
    &SET_HTCHCTCH,
    &SET_COOKBIB,
    &SET_COOKBIBA,
    &SET_CARKET,
    &SET_WONDL96,
    &SET_SDFIGHT,
    &SET_BCSTRY,
    &SET_BCSTRYA,
    &SET_SEMIBASE,
    &SET_DQUIZGO,
];
