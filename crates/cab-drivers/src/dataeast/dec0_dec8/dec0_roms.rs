//! Static ROM set descriptors for the Data East DEC0 / DEC1 hardware family
//! (32 sets from audited MAME `mame0289` `src/mame/dataeast/dec0.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::dec0::DRIVER_ID;

const DEC0_REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 272.0);

const SCREEN_HORIZ: ScreenSpec = ScreenSpec {
    width: 256,
    height: 240,
    refresh_hz: DEC0_REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_ROT270: ScreenSpec = ScreenSpec {
    width: 256,
    height: 240,
    refresh_hz: DEC0_REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

// --- hbarrel (Heavy Barrel (World)) ---

static HBARREL_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ec04-e.3c",
        size: 0x10000,
        crc32: 0xd01bc3db,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ec01-e.3a",
        size: 0x10000,
        crc32: 0x6756f8ae,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ec05.4c",
        size: 0x10000,
        crc32: 0x2087d570,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ec02.4a",
        size: 0x10000,
        crc32: 0x815536ae,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ec06.6c",
        size: 0x10000,
        crc32: 0x61ec20d8,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ec03.6a",
        size: 0x10000,
        crc32: 0x720c6b13,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static HBARREL_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ec07.8a",
    size: 0x8000,
    crc32: 0x16a5a1aa,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static HBARREL_MCU: &[RomEntry] = &[RomEntry {
    name: "ec31-e.9a",
    size: 0x1000,
    crc32: 0xbf93a2ec,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HBARREL_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "ec25.15h",
        size: 0x10000,
        crc32: 0x2e5732a2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec26.16h",
        size: 0x10000,
        crc32: 0x161a2c4d,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static HBARREL_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "ec18.14d",
        size: 0x10000,
        crc32: 0xef664373,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec17.12d",
        size: 0x10000,
        crc32: 0xa4f186ac,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec20.17d",
        size: 0x10000,
        crc32: 0x2fc13be0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec19.15d",
        size: 0x10000,
        crc32: 0xd6b47869,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec22.14f",
        size: 0x10000,
        crc32: 0x50d6a1ad,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec21.12f",
        size: 0x10000,
        crc32: 0xf01d75c5,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec24.17f",
        size: 0x10000,
        crc32: 0xae377361,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec23.15f",
        size: 0x10000,
        crc32: 0xbbdaf771,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static HBARREL_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "ec29.8h",
        size: 0x10000,
        crc32: 0x5514b296,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec30.9h",
        size: 0x10000,
        crc32: 0x5855e8ef,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec27.8f",
        size: 0x10000,
        crc32: 0x99db7b9c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec28.9f",
        size: 0x10000,
        crc32: 0x33ce2b1a,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static HBARREL_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "ec15.16c",
        size: 0x10000,
        crc32: 0x21816707,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec16.17c",
        size: 0x10000,
        crc32: 0xa5684574,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec11.16a",
        size: 0x10000,
        crc32: 0x5c768315,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec12.17a",
        size: 0x10000,
        crc32: 0x8b64d7a4,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec13.13c",
        size: 0x10000,
        crc32: 0x56e3ed65,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec14.14c",
        size: 0x10000,
        crc32: 0xbedfe7f3,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec09.13a",
        size: 0x10000,
        crc32: 0x26240ea0,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ec10.14a",
        size: 0x10000,
        crc32: 0x47d95447,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static HBARREL_OKI: &[RomEntry] = &[RomEntry {
    name: "ec08.2c",
    size: 0x10000,
    crc32: 0x2159a609,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HBARREL_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static HBARREL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: HBARREL_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: HBARREL_AUDIOCPU,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: HBARREL_MCU },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: HBARREL_CHAR },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: HBARREL_TILES1 },
    RomRegionDesc { name: "tiles2", total_size: 0x40000, fill_byte: 0x00, entries: HBARREL_TILES2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HBARREL_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: HBARREL_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: HBARREL_PROMS },
];

static HBARREL_DESC: RomSetDesc = RomSetDesc {
    shortname: "hbarrel",
    parent: None,
    bios: None,
    description: "Heavy Barrel (World)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: HBARREL_REGIONS,
};

// --- hbarrelu (Heavy Barrel (US, revision 3)) ---

static HBARRELU_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "heavy_barrel_04-3u.3c",
        size: 0x10000,
        crc32: 0xc8d26d56,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "heavy_barrel_01-3u.3a",
        size: 0x10000,
        crc32: 0xae05753e,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "heavy_barrel_05.4c",
        size: 0x10000,
        crc32: 0x2087d570,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "heavy_barrel_02.4a",
        size: 0x10000,
        crc32: 0x815536ae,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "heavy_barrel_06.6c",
        size: 0x10000,
        crc32: 0xda4e3fbc,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "heavy_barrel_03.6a",
        size: 0x10000,
        crc32: 0x7fed7c46,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static HBARRELU_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "heavy_barrel_07.8a",
    size: 0x8000,
    crc32: 0xa127f0f7,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static HBARRELU_MCU: &[RomEntry] = &[RomEntry {
    name: "heavy_barrel_31.9a",
    size: 0x1000,
    crc32: 0x239d726f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HBARRELU_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "heavy_barrel_25.15h",
        size: 0x10000,
        crc32: 0x8649762c,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_26.16h",
        size: 0x10000,
        crc32: 0xf8189bbd,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static HBARRELU_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "heavy_barrel_18.14d",
        size: 0x10000,
        crc32: 0xef664373,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_17.12d",
        size: 0x10000,
        crc32: 0xa4f186ac,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_20.17d",
        size: 0x10000,
        crc32: 0x2fc13be0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_19.15d",
        size: 0x10000,
        crc32: 0xd6b47869,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_22.14f",
        size: 0x10000,
        crc32: 0x50d6a1ad,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_21.12f",
        size: 0x10000,
        crc32: 0xf01d75c5,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_24.17f",
        size: 0x10000,
        crc32: 0xae377361,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_23.15f",
        size: 0x10000,
        crc32: 0xbbdaf771,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static HBARRELU_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "heavy_barrel_29.8h",
        size: 0x10000,
        crc32: 0x5514b296,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_30.9h",
        size: 0x10000,
        crc32: 0x5855e8ef,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_27.8f",
        size: 0x10000,
        crc32: 0x99db7b9c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_28.9f",
        size: 0x10000,
        crc32: 0x33ce2b1a,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static HBARRELU_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "heavy_barrel_15.16c",
        size: 0x10000,
        crc32: 0x21816707,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_16.17c",
        size: 0x10000,
        crc32: 0xa5684574,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_11.16a",
        size: 0x10000,
        crc32: 0x5c768315,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_12.17a",
        size: 0x10000,
        crc32: 0x8b64d7a4,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_13.13c",
        size: 0x10000,
        crc32: 0x56e3ed65,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_14.14c",
        size: 0x10000,
        crc32: 0xbedfe7f3,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_09.13a",
        size: 0x10000,
        crc32: 0x26240ea0,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_10.14a",
        size: 0x10000,
        crc32: 0x47d95447,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static HBARRELU_OKI: &[RomEntry] = &[RomEntry {
    name: "heavy_barrel_08.2c",
    size: 0x10000,
    crc32: 0x645c5b68,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HBARRELU_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static HBARRELU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: HBARRELU_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: HBARRELU_AUDIOCPU,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: HBARRELU_MCU },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: HBARRELU_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HBARRELU_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: HBARRELU_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HBARRELU_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: HBARRELU_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: HBARRELU_PROMS },
];

static HBARRELU_DESC: RomSetDesc = RomSetDesc {
    shortname: "hbarrelu",
    parent: Some("hbarrel"),
    bios: None,
    description: "Heavy Barrel (US, revision 3)",
    year: "1987",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: HBARRELU_REGIONS,
};

// --- hbarrelua (Heavy Barrel (US, revision 1)) ---

static HBARRELUA_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "heavy_barrel_04-1.3c",
        size: 0x10000,
        crc32: 0x4877b09e,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "heavy_barrel_01-1.3a",
        size: 0x10000,
        crc32: 0x8b41c219,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "heavy_barrel_05.4c",
        size: 0x10000,
        crc32: 0x2087d570,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "heavy_barrel_02.4a",
        size: 0x10000,
        crc32: 0x815536ae,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "heavy_barrel_06.6c",
        size: 0x10000,
        crc32: 0xda4e3fbc,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "heavy_barrel_03.6a",
        size: 0x10000,
        crc32: 0x7fed7c46,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static HBARRELUA_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "heavy_barrel_07.8a",
    size: 0x8000,
    crc32: 0xa127f0f7,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static HBARRELUA_MCU: &[RomEntry] = &[RomEntry {
    name: "heavy_barrel_31.9a",
    size: 0x1000,
    crc32: 0x239d726f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HBARRELUA_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "heavy_barrel_25.15h",
        size: 0x10000,
        crc32: 0x8649762c,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_26.16h",
        size: 0x10000,
        crc32: 0xf8189bbd,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static HBARRELUA_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "heavy_barrel_18.14d",
        size: 0x10000,
        crc32: 0xef664373,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_17.12d",
        size: 0x10000,
        crc32: 0xa4f186ac,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_20.17d",
        size: 0x10000,
        crc32: 0x2fc13be0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_19.15d",
        size: 0x10000,
        crc32: 0xd6b47869,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_22.14f",
        size: 0x10000,
        crc32: 0x50d6a1ad,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_21.12f",
        size: 0x10000,
        crc32: 0xf01d75c5,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_24.17f",
        size: 0x10000,
        crc32: 0xae377361,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_23.15f",
        size: 0x10000,
        crc32: 0xbbdaf771,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static HBARRELUA_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "heavy_barrel_29.8h",
        size: 0x10000,
        crc32: 0x5514b296,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_30.9h",
        size: 0x10000,
        crc32: 0x5855e8ef,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_27.8f",
        size: 0x10000,
        crc32: 0x99db7b9c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_28.9f",
        size: 0x10000,
        crc32: 0x33ce2b1a,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static HBARRELUA_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "heavy_barrel_15.16c",
        size: 0x10000,
        crc32: 0x21816707,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_16.17c",
        size: 0x10000,
        crc32: 0xa5684574,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_11.16a",
        size: 0x10000,
        crc32: 0x5c768315,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_12.17a",
        size: 0x10000,
        crc32: 0x8b64d7a4,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_13.13c",
        size: 0x10000,
        crc32: 0x56e3ed65,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_14.14c",
        size: 0x10000,
        crc32: 0xbedfe7f3,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_09.13a",
        size: 0x10000,
        crc32: 0x26240ea0,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "heavy_barrel_10.14a",
        size: 0x10000,
        crc32: 0x47d95447,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static HBARRELUA_OKI: &[RomEntry] = &[RomEntry {
    name: "heavy_barrel_08.2c",
    size: 0x10000,
    crc32: 0x645c5b68,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HBARRELUA_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static HBARRELUA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: HBARRELUA_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: HBARRELUA_AUDIOCPU,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: HBARRELUA_MCU },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: HBARRELUA_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HBARRELUA_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: HBARRELUA_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HBARRELUA_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: HBARRELUA_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: HBARRELUA_PROMS },
];

static HBARRELUA_DESC: RomSetDesc = RomSetDesc {
    shortname: "hbarrelua",
    parent: Some("hbarrel"),
    bios: None,
    description: "Heavy Barrel (US, revision 1)",
    year: "1987",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: HBARRELUA_REGIONS,
};

// --- baddudes (Bad Dudes vs. Dragonninja (US, revision 1)) ---

static BADDUDES_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ei04-1.3c",
        size: 0x10000,
        crc32: 0x4bf158a7,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ei01-1.3a",
        size: 0x10000,
        crc32: 0x74f5110c,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ei06.6c",
        size: 0x10000,
        crc32: 0x3ff8da57,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ei03.6a",
        size: 0x10000,
        crc32: 0xf8f2bd94,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static BADDUDES_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ei07.8a",
    size: 0x8000,
    crc32: 0x9fb1ef4b,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static BADDUDES_MCU: &[RomEntry] = &[RomEntry {
    name: "ei31.9a",
    size: 0x1000,
    crc32: 0x2a8745d2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BADDUDES_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "ei25.15h",
        size: 0x8000,
        crc32: 0xbcf59a69,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ei26.16h",
        size: 0x8000,
        crc32: 0x9aff67b8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static BADDUDES_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "ei18.14d",
        size: 0x10000,
        crc32: 0x05cfc3e5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ei20.17d",
        size: 0x10000,
        crc32: 0xe11e988f,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ei22.14f",
        size: 0x10000,
        crc32: 0xb893d880,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ei24.17f",
        size: 0x10000,
        crc32: 0x6f226dda,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static BADDUDES_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "ei30.9h",
        size: 0x10000,
        crc32: 0x982da0d1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ei28.9f",
        size: 0x10000,
        crc32: 0xf01ebb3b,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static BADDUDES_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "ei15.16c",
        size: 0x10000,
        crc32: 0xa38a7d30,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ei16.17c",
        size: 0x8000,
        crc32: 0x17e42633,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ei11.16a",
        size: 0x10000,
        crc32: 0x3a77326c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ei12.17a",
        size: 0x8000,
        crc32: 0xfea2a134,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ei13.13c",
        size: 0x10000,
        crc32: 0xe5ae2751,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ei14.14c",
        size: 0x8000,
        crc32: 0xe83c760a,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ei09.13a",
        size: 0x10000,
        crc32: 0x6901e628,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ei10.14a",
        size: 0x8000,
        crc32: 0xeeee8a1a,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static BADDUDES_OKI: &[RomEntry] = &[RomEntry {
    name: "ei08.2c",
    size: 0x10000,
    crc32: 0x3c87463e,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BADDUDES_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static BADDUDES_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: BADDUDES_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BADDUDES_AUDIOCPU,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: BADDUDES_MCU },
    RomRegionDesc { name: "char", total_size: 0x10000, fill_byte: 0x00, entries: BADDUDES_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BADDUDES_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: BADDUDES_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: BADDUDES_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: BADDUDES_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: BADDUDES_PROMS },
];

static BADDUDES_DESC: RomSetDesc = RomSetDesc {
    shortname: "baddudes",
    parent: None,
    bios: None,
    description: "Bad Dudes vs. Dragonninja (US, revision 1)",
    year: "1988",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BADDUDES_REGIONS,
};

// --- drgninja (Dragonninja (Japan, revision 1)) ---

static DRGNINJA_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "eg04-1.3c",
        size: 0x10000,
        crc32: 0x41b8b3f8,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "eg01-1.3a",
        size: 0x10000,
        crc32: 0xe08e6885,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "eg06.6c",
        size: 0x10000,
        crc32: 0x2b81faf7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "eg03.6a",
        size: 0x10000,
        crc32: 0xc52c2e9d,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static DRGNINJA_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "eg07.8a",
    size: 0x8000,
    crc32: 0x001d2f51,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static DRGNINJA_MCU: &[RomEntry] = &[RomEntry {
    name: "eg31.9a",
    size: 0x1000,
    crc32: 0x657aab2d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DRGNINJA_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "eg25.15h",
        size: 0x8000,
        crc32: 0x6791bc20,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg26.16h",
        size: 0x8000,
        crc32: 0x5d75fc8f,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static DRGNINJA_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "eg18.14d",
        size: 0x10000,
        crc32: 0x05cfc3e5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg20.17d",
        size: 0x10000,
        crc32: 0xe11e988f,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg22.14f",
        size: 0x10000,
        crc32: 0xb893d880,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg24.17f",
        size: 0x10000,
        crc32: 0x6f226dda,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static DRGNINJA_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "eg30.9h",
        size: 0x10000,
        crc32: 0x2438e67e,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg28.9f",
        size: 0x10000,
        crc32: 0x5c692ab3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static DRGNINJA_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "eg15.16c",
        size: 0x10000,
        crc32: 0x5617d67f,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg16.17c",
        size: 0x8000,
        crc32: 0x17e42633,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg11.16a",
        size: 0x10000,
        crc32: 0xba83e8d8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg12.17a",
        size: 0x8000,
        crc32: 0xfea2a134,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg13.13c",
        size: 0x10000,
        crc32: 0xfd91e08e,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg14.14c",
        size: 0x8000,
        crc32: 0xe83c760a,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg09.13a",
        size: 0x10000,
        crc32: 0x601b7b23,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg10.14a",
        size: 0x8000,
        crc32: 0xeeee8a1a,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static DRGNINJA_OKI: &[RomEntry] = &[RomEntry {
    name: "eg08.2c",
    size: 0x10000,
    crc32: 0x92f2c916,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DRGNINJA_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static DRGNINJA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: DRGNINJA_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: DRGNINJA_AUDIOCPU,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: DRGNINJA_MCU },
    RomRegionDesc { name: "char", total_size: 0x10000, fill_byte: 0x00, entries: DRGNINJA_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: DRGNINJA_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: DRGNINJA_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: DRGNINJA_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: DRGNINJA_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: DRGNINJA_PROMS },
];

static DRGNINJA_DESC: RomSetDesc = RomSetDesc {
    shortname: "drgninja",
    parent: Some("baddudes"),
    bios: None,
    description: "Dragonninja (Japan, revision 1)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DRGNINJA_REGIONS,
};

// --- birdtry (Birdie Try (Japan, revision 2, revision 1 MCU)) ---

static BIRDTRY_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ek-04-2.3c",
        size: 0x10000,
        crc32: 0x5f0f4686,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-01-2.3a",
        size: 0x10000,
        crc32: 0x47f470db,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-05-1.4c",
        size: 0x10000,
        crc32: 0xb508cffd,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-02-1.4a",
        size: 0x10000,
        crc32: 0x0195d989,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-06-1.6c",
        size: 0x10000,
        crc32: 0x301d57d8,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-03-1.6a",
        size: 0x10000,
        crc32: 0x73b0acc5,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static BIRDTRY_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ek-07.8a",
    size: 0x8000,
    crc32: 0x236549bc,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static BIRDTRY_MCU: &[RomEntry] = &[RomEntry {
    name: "ek-31-1.9a",
    size: 0x1000,
    crc32: 0x3bf41abb,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BIRDTRY_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "ek-25.15h",
        size: 0x8000,
        crc32: 0x4df134ad,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-26.16h",
        size: 0x8000,
        crc32: 0xa00d3e8e,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static BIRDTRY_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "ek-18.14d",
        size: 0x10000,
        crc32: 0x9886fb70,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-17.12d",
        size: 0x10000,
        crc32: 0xbed91bf7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-20.17d",
        size: 0x10000,
        crc32: 0x45d53965,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-19.15d",
        size: 0x10000,
        crc32: 0xc2949dd2,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-22.14f",
        size: 0x10000,
        crc32: 0x7f2cc80a,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-21.12f",
        size: 0x10000,
        crc32: 0x281bc793,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-24.17f",
        size: 0x10000,
        crc32: 0x2244cc75,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-23.15f",
        size: 0x10000,
        crc32: 0xd0ed0116,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static BIRDTRY_TILES2: &[RomEntry] = &[];

static BIRDTRY_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "ek-15.16c",
        size: 0x10000,
        crc32: 0xa6a041a3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-16.17c",
        size: 0x8000,
        crc32: 0x784f62b0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-11.16a",
        size: 0x10000,
        crc32: 0x9224a6b9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-12.17a",
        size: 0x8000,
        crc32: 0x12deecfa,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-13.13c",
        size: 0x10000,
        crc32: 0x1f023459,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-14.14c",
        size: 0x8000,
        crc32: 0x57d54943,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-09.13a",
        size: 0x10000,
        crc32: 0x6d2d488a,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-10.14a",
        size: 0x8000,
        crc32: 0x580ba206,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static BIRDTRY_OKI: &[RomEntry] = &[RomEntry {
    name: "ek-08.2c",
    size: 0x10000,
    crc32: 0xbe3db6cb,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BIRDTRY_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static BIRDTRY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: BIRDTRY_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BIRDTRY_AUDIOCPU,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: BIRDTRY_MCU },
    RomRegionDesc { name: "char", total_size: 0x10000, fill_byte: 0x00, entries: BIRDTRY_CHAR },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: BIRDTRY_TILES1 },
    RomRegionDesc { name: "tiles2", total_size: 0x10000, fill_byte: 0x00, entries: BIRDTRY_TILES2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: BIRDTRY_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: BIRDTRY_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: BIRDTRY_PROMS },
];

static BIRDTRY_DESC: RomSetDesc = RomSetDesc {
    shortname: "birdtry",
    parent: None,
    bios: None,
    description: "Birdie Try (Japan, revision 2, revision 1 MCU)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: BIRDTRY_REGIONS,
};

// --- birdtrya (Birdie Try (Japan, revision 2)) ---

static BIRDTRYA_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ek-04-2.3c",
        size: 0x10000,
        crc32: 0x5f0f4686,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-01-2.3a",
        size: 0x10000,
        crc32: 0x47f470db,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-05-1.4c",
        size: 0x10000,
        crc32: 0xb508cffd,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-02-1.4a",
        size: 0x10000,
        crc32: 0x0195d989,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-06-1.6c",
        size: 0x10000,
        crc32: 0x301d57d8,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-03-1.6a",
        size: 0x10000,
        crc32: 0x73b0acc5,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static BIRDTRYA_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ek-07.8a",
    size: 0x8000,
    crc32: 0x236549bc,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static BIRDTRYA_MCU: &[RomEntry] = &[RomEntry {
    name: "ek-31.9a",
    size: 0x1000,
    crc32: 0x68831ae9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BIRDTRYA_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "ek-25.15h",
        size: 0x8000,
        crc32: 0x4df134ad,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-26.16h",
        size: 0x8000,
        crc32: 0xa00d3e8e,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static BIRDTRYA_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "ek-18.14d",
        size: 0x10000,
        crc32: 0x9886fb70,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-17.12d",
        size: 0x10000,
        crc32: 0xbed91bf7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-20.17d",
        size: 0x10000,
        crc32: 0x45d53965,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-19.15d",
        size: 0x10000,
        crc32: 0xc2949dd2,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-22.14f",
        size: 0x10000,
        crc32: 0x7f2cc80a,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-21.12f",
        size: 0x10000,
        crc32: 0x281bc793,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-24.17f",
        size: 0x10000,
        crc32: 0x2244cc75,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-23.15f",
        size: 0x10000,
        crc32: 0xd0ed0116,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static BIRDTRYA_TILES2: &[RomEntry] = &[];

static BIRDTRYA_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "ek-15.16c",
        size: 0x10000,
        crc32: 0xa6a041a3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-16.17c",
        size: 0x8000,
        crc32: 0x784f62b0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-11.16a",
        size: 0x10000,
        crc32: 0x9224a6b9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-12.17a",
        size: 0x8000,
        crc32: 0x12deecfa,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-13.13c",
        size: 0x10000,
        crc32: 0x1f023459,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-14.14c",
        size: 0x8000,
        crc32: 0x57d54943,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-09.13a",
        size: 0x10000,
        crc32: 0x6d2d488a,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-10.14a",
        size: 0x8000,
        crc32: 0x580ba206,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static BIRDTRYA_OKI: &[RomEntry] = &[RomEntry {
    name: "ek-08.2c",
    size: 0x10000,
    crc32: 0xbe3db6cb,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BIRDTRYA_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static BIRDTRYA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: BIRDTRYA_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BIRDTRYA_AUDIOCPU,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: BIRDTRYA_MCU },
    RomRegionDesc { name: "char", total_size: 0x10000, fill_byte: 0x00, entries: BIRDTRYA_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: BIRDTRYA_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BIRDTRYA_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: BIRDTRYA_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: BIRDTRYA_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: BIRDTRYA_PROMS },
];

static BIRDTRYA_DESC: RomSetDesc = RomSetDesc {
    shortname: "birdtrya",
    parent: Some("birdtry"),
    bios: None,
    description: "Birdie Try (Japan, revision 2)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: BIRDTRYA_REGIONS,
};

// --- birdtryb (Birdie Try (Japan, sample version)) ---

static BIRDTRYB_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ek-04-s.3c",
        size: 0x10000,
        crc32: 0xbdc7c617,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-01-s.3a",
        size: 0x10000,
        crc32: 0x2d36f998,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-05-s.4c",
        size: 0x10000,
        crc32: 0x2e0226df,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-02-s.4a",
        size: 0x10000,
        crc32: 0x7a3133cc,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-06-s.6c",
        size: 0x10000,
        crc32: 0x301d57d8,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ek-03-s.6a",
        size: 0x10000,
        crc32: 0xd36189f6,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static BIRDTRYB_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ek-07-s.8a",
    size: 0x8000,
    crc32: 0x236549bc,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static BIRDTRYB_MCU: &[RomEntry] = &[RomEntry {
    name: "ek-31-s.9a",
    size: 0x1000,
    crc32: 0x68831ae9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BIRDTRYB_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "ek-25-s.15h",
        size: 0x8000,
        crc32: 0x4df134ad,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-26-s.16h",
        size: 0x8000,
        crc32: 0xa00d3e8e,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static BIRDTRYB_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "ek-18-s.14d",
        size: 0x10000,
        crc32: 0x9886fb70,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-17-s.12d",
        size: 0x10000,
        crc32: 0xbed91bf7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-20-s.17d",
        size: 0x10000,
        crc32: 0x45d53965,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-19-s.15d",
        size: 0x10000,
        crc32: 0xc2949dd2,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-22-s.14f",
        size: 0x10000,
        crc32: 0x7f2cc80a,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-21-s.12f",
        size: 0x10000,
        crc32: 0x281bc793,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-24-s.17f",
        size: 0x10000,
        crc32: 0x2244cc75,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-23-s.15f",
        size: 0x10000,
        crc32: 0xd0ed0116,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static BIRDTRYB_TILES2: &[RomEntry] = &[];

static BIRDTRYB_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "ek-15-s.16c",
        size: 0x10000,
        crc32: 0xa6a041a3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-16-s.17c",
        size: 0x8000,
        crc32: 0x784f62b0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-11-s.16a",
        size: 0x10000,
        crc32: 0x9224a6b9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-12-s.17a",
        size: 0x8000,
        crc32: 0x12deecfa,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-13-s.13c",
        size: 0x10000,
        crc32: 0x1f023459,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-14-s.14c",
        size: 0x8000,
        crc32: 0x57d54943,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-09-s.13a",
        size: 0x10000,
        crc32: 0x6d2d488a,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ek-10-s.14a",
        size: 0x8000,
        crc32: 0x580ba206,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static BIRDTRYB_OKI: &[RomEntry] = &[RomEntry {
    name: "ek-08-s.2c",
    size: 0x10000,
    crc32: 0xbe3db6cb,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BIRDTRYB_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static BIRDTRYB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: BIRDTRYB_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BIRDTRYB_AUDIOCPU,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: BIRDTRYB_MCU },
    RomRegionDesc { name: "char", total_size: 0x10000, fill_byte: 0x00, entries: BIRDTRYB_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: BIRDTRYB_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BIRDTRYB_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: BIRDTRYB_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: BIRDTRYB_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: BIRDTRYB_PROMS },
];

static BIRDTRYB_DESC: RomSetDesc = RomSetDesc {
    shortname: "birdtryb",
    parent: Some("birdtry"),
    bios: None,
    description: "Birdie Try (Japan, sample version)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: BIRDTRYB_REGIONS,
};

// --- robocop (Robocop (World, revision 4)) ---

static ROBOCOP_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ep05-4.11c",
        size: 0x10000,
        crc32: 0x29c35379,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep01-4.11b",
        size: 0x10000,
        crc32: 0x77507c69,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep04-3",
        size: 0x10000,
        crc32: 0x39181778,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep00-3",
        size: 0x10000,
        crc32: 0xe128541f,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOP_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ep03-3",
    size: 0x8000,
    crc32: 0x5b164b24,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static ROBOCOP_SUB: &[RomEntry] = &[RomEntry {
    name: "en_24_mb7124e.a2",
    size: 0x200,
    crc32: 0xb8e2ca98,
    offset: 0x1e00,
    flags: RomFlags::NONE,
}];

static ROBOCOP_CHAR: &[RomEntry] = &[
    RomEntry { name: "ep23", size: 0x10000, crc32: 0xa77e4ab1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep22",
        size: 0x10000,
        crc32: 0x9fbd6903,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP_TILES1: &[RomEntry] = &[
    RomEntry { name: "ep20", size: 0x10000, crc32: 0x1d8d38b8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep21",
        size: 0x10000,
        crc32: 0x187929b2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep18",
        size: 0x10000,
        crc32: 0xb6580b5e,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep19",
        size: 0x10000,
        crc32: 0x9bad01c7,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP_TILES2: &[RomEntry] = &[
    RomEntry { name: "ep14", size: 0x8000, crc32: 0xca56ceda, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep15",
        size: 0x8000,
        crc32: 0xa945269c,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep16",
        size: 0x8000,
        crc32: 0xe7fa4d58,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep17",
        size: 0x8000,
        crc32: 0x84aae89d,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP_SPRITES: &[RomEntry] = &[
    RomEntry { name: "ep07", size: 0x10000, crc32: 0x495d75cf, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep06",
        size: 0x8000,
        crc32: 0xa2ae32e2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep11",
        size: 0x10000,
        crc32: 0x62fa425a,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep10",
        size: 0x8000,
        crc32: 0xcce3bd95,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep09",
        size: 0x10000,
        crc32: 0x11bed656,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep08",
        size: 0x8000,
        crc32: 0xc45c7b4c,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep13",
        size: 0x10000,
        crc32: 0x8fca9f28,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep12",
        size: 0x8000,
        crc32: 0x3cd1d0c3,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP_OKI: &[RomEntry] = &[RomEntry {
    name: "ep02",
    size: 0x10000,
    crc32: 0x711ce46f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e_a-1.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e_a-2.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static ROBOCOP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: ROBOCOP_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: ROBOCOP_AUDIOCPU,
    },
    RomRegionDesc { name: "sub", total_size: 0x200000, fill_byte: 0xFF, entries: ROBOCOP_SUB },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: ROBOCOP_CHAR },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: ROBOCOP_TILES1 },
    RomRegionDesc { name: "tiles2", total_size: 0x20000, fill_byte: 0x00, entries: ROBOCOP_TILES2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROBOCOP_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: ROBOCOP_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: ROBOCOP_PROMS },
];

static ROBOCOP_DESC: RomSetDesc = RomSetDesc {
    shortname: "robocop",
    parent: None,
    bios: None,
    description: "Robocop (World, revision 4)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ROBOCOP_REGIONS,
};

// --- robocopw (Robocop (World, revision 3)) ---

static ROBOCOPW_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ep05-3",
        size: 0x10000,
        crc32: 0xba69bf84,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep01-3",
        size: 0x10000,
        crc32: 0x2a9f6e2c,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep04-3",
        size: 0x10000,
        crc32: 0x39181778,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep00-3",
        size: 0x10000,
        crc32: 0xe128541f,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOPW_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ep03-3",
    size: 0x8000,
    crc32: 0x5b164b24,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static ROBOCOPW_SUB: &[RomEntry] = &[RomEntry {
    name: "en_24.a2",
    size: 0x200,
    crc32: 0xb8e2ca98,
    offset: 0x1e00,
    flags: RomFlags::NONE,
}];

static ROBOCOPW_CHAR: &[RomEntry] = &[
    RomEntry { name: "ep23", size: 0x10000, crc32: 0xa77e4ab1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep22",
        size: 0x10000,
        crc32: 0x9fbd6903,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPW_TILES1: &[RomEntry] = &[
    RomEntry { name: "ep20", size: 0x10000, crc32: 0x1d8d38b8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep21",
        size: 0x10000,
        crc32: 0x187929b2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep18",
        size: 0x10000,
        crc32: 0xb6580b5e,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep19",
        size: 0x10000,
        crc32: 0x9bad01c7,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPW_TILES2: &[RomEntry] = &[
    RomEntry { name: "ep14", size: 0x8000, crc32: 0xca56ceda, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep15",
        size: 0x8000,
        crc32: 0xa945269c,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep16",
        size: 0x8000,
        crc32: 0xe7fa4d58,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep17",
        size: 0x8000,
        crc32: 0x84aae89d,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPW_SPRITES: &[RomEntry] = &[
    RomEntry { name: "ep07", size: 0x10000, crc32: 0x495d75cf, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep06",
        size: 0x8000,
        crc32: 0xa2ae32e2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep11",
        size: 0x10000,
        crc32: 0x62fa425a,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep10",
        size: 0x8000,
        crc32: 0xcce3bd95,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep09",
        size: 0x10000,
        crc32: 0x11bed656,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep08",
        size: 0x8000,
        crc32: 0xc45c7b4c,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep13",
        size: 0x10000,
        crc32: 0x8fca9f28,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep12",
        size: 0x8000,
        crc32: 0x3cd1d0c3,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPW_OKI: &[RomEntry] = &[RomEntry {
    name: "ep02",
    size: 0x10000,
    crc32: 0x711ce46f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOPW_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e_a-1.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e_a-2.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static ROBOCOPW_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: ROBOCOPW_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: ROBOCOPW_AUDIOCPU,
    },
    RomRegionDesc { name: "sub", total_size: 0x200000, fill_byte: 0xFF, entries: ROBOCOPW_SUB },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: ROBOCOPW_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROBOCOPW_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROBOCOPW_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROBOCOPW_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: ROBOCOPW_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: ROBOCOPW_PROMS },
];

static ROBOCOPW_DESC: RomSetDesc = RomSetDesc {
    shortname: "robocopw",
    parent: Some("robocop"),
    bios: None,
    description: "Robocop (World, revision 3)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ROBOCOPW_REGIONS,
};

// --- robocopj (Robocop (Japan)) ---

static ROBOCOPJ_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "em05-1.c11",
        size: 0x10000,
        crc32: 0x954ea8f4,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "em01-1.b12",
        size: 0x10000,
        crc32: 0x1b87b622,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep04-3",
        size: 0x10000,
        crc32: 0x39181778,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep00-3",
        size: 0x10000,
        crc32: 0xe128541f,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOPJ_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ep03-3",
    size: 0x8000,
    crc32: 0x5b164b24,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static ROBOCOPJ_SUB: &[RomEntry] = &[RomEntry {
    name: "en_24.a2",
    size: 0x200,
    crc32: 0xb8e2ca98,
    offset: 0x1e00,
    flags: RomFlags::NONE,
}];

static ROBOCOPJ_CHAR: &[RomEntry] = &[
    RomEntry { name: "ep23", size: 0x10000, crc32: 0xa77e4ab1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep22",
        size: 0x10000,
        crc32: 0x9fbd6903,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPJ_TILES1: &[RomEntry] = &[
    RomEntry { name: "ep20", size: 0x10000, crc32: 0x1d8d38b8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep21",
        size: 0x10000,
        crc32: 0x187929b2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep18",
        size: 0x10000,
        crc32: 0xb6580b5e,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep19",
        size: 0x10000,
        crc32: 0x9bad01c7,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPJ_TILES2: &[RomEntry] = &[
    RomEntry { name: "ep14", size: 0x8000, crc32: 0xca56ceda, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep15",
        size: 0x8000,
        crc32: 0xa945269c,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep16",
        size: 0x8000,
        crc32: 0xe7fa4d58,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep17",
        size: 0x8000,
        crc32: 0x84aae89d,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPJ_SPRITES: &[RomEntry] = &[
    RomEntry { name: "ep07", size: 0x10000, crc32: 0x495d75cf, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep06",
        size: 0x8000,
        crc32: 0xa2ae32e2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep11",
        size: 0x10000,
        crc32: 0x62fa425a,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep10",
        size: 0x8000,
        crc32: 0xcce3bd95,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep09",
        size: 0x10000,
        crc32: 0x11bed656,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep08",
        size: 0x8000,
        crc32: 0xc45c7b4c,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep13",
        size: 0x10000,
        crc32: 0x8fca9f28,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep12",
        size: 0x8000,
        crc32: 0x3cd1d0c3,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPJ_OKI: &[RomEntry] = &[RomEntry {
    name: "ep02",
    size: 0x10000,
    crc32: 0x711ce46f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOPJ_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e_a-1.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e_a-2.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static ROBOCOPJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: ROBOCOPJ_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: ROBOCOPJ_AUDIOCPU,
    },
    RomRegionDesc { name: "sub", total_size: 0x200000, fill_byte: 0xFF, entries: ROBOCOPJ_SUB },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: ROBOCOPJ_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROBOCOPJ_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROBOCOPJ_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROBOCOPJ_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: ROBOCOPJ_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: ROBOCOPJ_PROMS },
];

static ROBOCOPJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "robocopj",
    parent: Some("robocop"),
    bios: None,
    description: "Robocop (Japan)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ROBOCOPJ_REGIONS,
};

// --- robocopu (Robocop (US, revision 1)) ---

static ROBOCOPU_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ep05-1",
        size: 0x10000,
        crc32: 0x8de5cb3d,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep01-1",
        size: 0x10000,
        crc32: 0xb3c6bc02,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep04",
        size: 0x10000,
        crc32: 0xc38b9d18,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep00",
        size: 0x10000,
        crc32: 0x374c91aa,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOPU_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ep03",
    size: 0x8000,
    crc32: 0x1089eab8,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static ROBOCOPU_SUB: &[RomEntry] = &[RomEntry {
    name: "en_24.a2",
    size: 0x200,
    crc32: 0xb8e2ca98,
    offset: 0x1e00,
    flags: RomFlags::NONE,
}];

static ROBOCOPU_CHAR: &[RomEntry] = &[
    RomEntry { name: "ep23", size: 0x10000, crc32: 0xa77e4ab1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep22",
        size: 0x10000,
        crc32: 0x9fbd6903,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPU_TILES1: &[RomEntry] = &[
    RomEntry { name: "ep20", size: 0x10000, crc32: 0x1d8d38b8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep21",
        size: 0x10000,
        crc32: 0x187929b2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep18",
        size: 0x10000,
        crc32: 0xb6580b5e,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep19",
        size: 0x10000,
        crc32: 0x9bad01c7,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPU_TILES2: &[RomEntry] = &[
    RomEntry { name: "ep14", size: 0x8000, crc32: 0xca56ceda, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep15",
        size: 0x8000,
        crc32: 0xa945269c,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep16",
        size: 0x8000,
        crc32: 0xe7fa4d58,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep17",
        size: 0x8000,
        crc32: 0x84aae89d,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPU_SPRITES: &[RomEntry] = &[
    RomEntry { name: "ep07", size: 0x10000, crc32: 0x495d75cf, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep06",
        size: 0x8000,
        crc32: 0xa2ae32e2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep11",
        size: 0x10000,
        crc32: 0x62fa425a,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep10",
        size: 0x8000,
        crc32: 0xcce3bd95,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep09",
        size: 0x10000,
        crc32: 0x11bed656,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep08",
        size: 0x8000,
        crc32: 0xc45c7b4c,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep13",
        size: 0x10000,
        crc32: 0x8fca9f28,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep12",
        size: 0x8000,
        crc32: 0x3cd1d0c3,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPU_OKI: &[RomEntry] = &[RomEntry {
    name: "ep02",
    size: 0x10000,
    crc32: 0x711ce46f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOPU_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e_a-1.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e_a-2.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static ROBOCOPU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: ROBOCOPU_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: ROBOCOPU_AUDIOCPU,
    },
    RomRegionDesc { name: "sub", total_size: 0x200000, fill_byte: 0xFF, entries: ROBOCOPU_SUB },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: ROBOCOPU_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROBOCOPU_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROBOCOPU_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROBOCOPU_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: ROBOCOPU_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: ROBOCOPU_PROMS },
];

static ROBOCOPU_DESC: RomSetDesc = RomSetDesc {
    shortname: "robocopu",
    parent: Some("robocop"),
    bios: None,
    description: "Robocop (US, revision 1)",
    year: "1988",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ROBOCOPU_REGIONS,
};

// --- robocopu0 (Robocop (US, revision 0)) ---

static ROBOCOPU0_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ep05",
        size: 0x10000,
        crc32: 0xc465bdd8,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep01",
        size: 0x10000,
        crc32: 0x1352d36e,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep04",
        size: 0x10000,
        crc32: 0xc38b9d18,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ep00",
        size: 0x10000,
        crc32: 0x374c91aa,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOPU0_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ep03",
    size: 0x8000,
    crc32: 0x1089eab8,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static ROBOCOPU0_SUB: &[RomEntry] = &[RomEntry {
    name: "en_24.a2",
    size: 0x200,
    crc32: 0xb8e2ca98,
    offset: 0x1e00,
    flags: RomFlags::NONE,
}];

static ROBOCOPU0_CHAR: &[RomEntry] = &[
    RomEntry { name: "ep23", size: 0x10000, crc32: 0xa77e4ab1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep22",
        size: 0x10000,
        crc32: 0x9fbd6903,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPU0_TILES1: &[RomEntry] = &[
    RomEntry { name: "ep20", size: 0x10000, crc32: 0x1d8d38b8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep21",
        size: 0x10000,
        crc32: 0x187929b2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep18",
        size: 0x10000,
        crc32: 0xb6580b5e,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep19",
        size: 0x10000,
        crc32: 0x9bad01c7,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPU0_TILES2: &[RomEntry] = &[
    RomEntry { name: "ep14", size: 0x8000, crc32: 0xca56ceda, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep15",
        size: 0x8000,
        crc32: 0xa945269c,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep16",
        size: 0x8000,
        crc32: 0xe7fa4d58,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep17",
        size: 0x8000,
        crc32: 0x84aae89d,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPU0_SPRITES: &[RomEntry] = &[
    RomEntry { name: "ep07", size: 0x10000, crc32: 0x495d75cf, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep06",
        size: 0x8000,
        crc32: 0xa2ae32e2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep11",
        size: 0x10000,
        crc32: 0x62fa425a,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep10",
        size: 0x8000,
        crc32: 0xcce3bd95,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep09",
        size: 0x10000,
        crc32: 0x11bed656,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep08",
        size: 0x8000,
        crc32: 0xc45c7b4c,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep13",
        size: 0x10000,
        crc32: 0x8fca9f28,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep12",
        size: 0x8000,
        crc32: 0x3cd1d0c3,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPU0_OKI: &[RomEntry] = &[RomEntry {
    name: "ep02",
    size: 0x10000,
    crc32: 0x711ce46f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOPU0_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e_a-1.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e_a-2.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static ROBOCOPU0_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: ROBOCOPU0_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: ROBOCOPU0_AUDIOCPU,
    },
    RomRegionDesc { name: "sub", total_size: 0x200000, fill_byte: 0xFF, entries: ROBOCOPU0_SUB },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: ROBOCOPU0_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROBOCOPU0_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROBOCOPU0_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROBOCOPU0_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: ROBOCOPU0_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: ROBOCOPU0_PROMS },
];

static ROBOCOPU0_DESC: RomSetDesc = RomSetDesc {
    shortname: "robocopu0",
    parent: Some("robocop"),
    bios: None,
    description: "Robocop (US, revision 0)",
    year: "1988",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ROBOCOPU0_REGIONS,
};

// --- hippodrm (Hippodrome (US)) ---

static HIPPODRM_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ew02",
        size: 0x10000,
        crc32: 0xdf0d7dc6,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ew01",
        size: 0x10000,
        crc32: 0xd5670aa7,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ew05",
        size: 0x10000,
        crc32: 0xc76d65ec,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ew00",
        size: 0x10000,
        crc32: 0xe9b427a6,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static HIPPODRM_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ew04",
    size: 0x8000,
    crc32: 0x9871b98d,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static HIPPODRM_SUB: &[RomEntry] = &[RomEntry {
    name: "ew08",
    size: 0x10000,
    crc32: 0x53010534,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HIPPODRM_CHAR: &[RomEntry] = &[
    RomEntry { name: "ew14", size: 0x10000, crc32: 0x71ca593d, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew13",
        size: 0x10000,
        crc32: 0x86be5fa7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static HIPPODRM_TILES1: &[RomEntry] = &[
    RomEntry { name: "ew19", size: 0x8000, crc32: 0x6b80d7a3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew18",
        size: 0x8000,
        crc32: 0x78d3d764,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew20",
        size: 0x8000,
        crc32: 0xce9f5de3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew21",
        size: 0x8000,
        crc32: 0x487a7ba2,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static HIPPODRM_TILES2: &[RomEntry] = &[
    RomEntry { name: "ew24", size: 0x8000, crc32: 0x4e1bc2a4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew25",
        size: 0x8000,
        crc32: 0x9eb47dfb,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew23",
        size: 0x8000,
        crc32: 0x9ecf479e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew22",
        size: 0x8000,
        crc32: 0xe55669aa,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static HIPPODRM_SPRITES: &[RomEntry] = &[
    RomEntry { name: "ew15", size: 0x10000, crc32: 0x95423914, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew16",
        size: 0x10000,
        crc32: 0x96233177,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew10",
        size: 0x10000,
        crc32: 0x4c25dfe8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew11",
        size: 0x10000,
        crc32: 0xf2e007fc,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew06",
        size: 0x10000,
        crc32: 0xe4bb8199,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew07",
        size: 0x10000,
        crc32: 0x470b6989,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew17",
        size: 0x10000,
        crc32: 0x8c97c757,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew12",
        size: 0x10000,
        crc32: 0xa2d244bc,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static HIPPODRM_OKI: &[RomEntry] = &[RomEntry {
    name: "ew03",
    size: 0x10000,
    crc32: 0xb606924d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HIPPODRM_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e_a-1.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e_a-2.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static HIPPODRM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: HIPPODRM_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: HIPPODRM_AUDIOCPU,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: HIPPODRM_SUB },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: HIPPODRM_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: HIPPODRM_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: HIPPODRM_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HIPPODRM_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: HIPPODRM_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: HIPPODRM_PROMS },
];

static HIPPODRM_DESC: RomSetDesc = RomSetDesc {
    shortname: "hippodrm",
    parent: None,
    bios: None,
    description: "Hippodrome (US)",
    year: "1989",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HIPPODRM_REGIONS,
};

// --- ffantasy (Fighting Fantasy (Japan, revision 3)) ---

static FFANTASY_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ex02-3.4b",
        size: 0x10000,
        crc32: 0xdf0d7dc6,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ex01-3.3b",
        size: 0x10000,
        crc32: 0xc0fb4fe5,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ex05-.4c",
        size: 0x10000,
        crc32: 0xc76d65ec,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ex00-.1b",
        size: 0x10000,
        crc32: 0xe9b427a6,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static FFANTASY_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ex04-.1c",
    size: 0x8000,
    crc32: 0x9871b98d,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static FFANTASY_SUB: &[RomEntry] = &[RomEntry {
    name: "ew08",
    size: 0x10000,
    crc32: 0x53010534,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FFANTASY_CHAR: &[RomEntry] = &[
    RomEntry { name: "ev14", size: 0x10000, crc32: 0x686f72c1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ev13",
        size: 0x10000,
        crc32: 0xb787dcc9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static FFANTASY_TILES1: &[RomEntry] = &[
    RomEntry { name: "ew19", size: 0x8000, crc32: 0x6b80d7a3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew18",
        size: 0x8000,
        crc32: 0x78d3d764,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew20",
        size: 0x8000,
        crc32: 0xce9f5de3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew21",
        size: 0x8000,
        crc32: 0x487a7ba2,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FFANTASY_TILES2: &[RomEntry] = &[
    RomEntry { name: "ew24", size: 0x8000, crc32: 0x4e1bc2a4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew25",
        size: 0x8000,
        crc32: 0x9eb47dfb,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew23",
        size: 0x8000,
        crc32: 0x9ecf479e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew22",
        size: 0x8000,
        crc32: 0xe55669aa,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FFANTASY_SPRITES: &[RomEntry] = &[
    RomEntry { name: "ev15", size: 0x10000, crc32: 0x1d80f797, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew16",
        size: 0x10000,
        crc32: 0x96233177,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ev10",
        size: 0x10000,
        crc32: 0xc4e7116b,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew11",
        size: 0x10000,
        crc32: 0xf2e007fc,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ev06",
        size: 0x10000,
        crc32: 0x6c794f1a,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew07",
        size: 0x10000,
        crc32: 0x470b6989,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ev17",
        size: 0x10000,
        crc32: 0x045509d4,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew12",
        size: 0x10000,
        crc32: 0xa2d244bc,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static FFANTASY_OKI: &[RomEntry] = &[RomEntry {
    name: "ew03",
    size: 0x10000,
    crc32: 0xb606924d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FFANTASY_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e_a-1.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e_a-2.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static FFANTASY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: FFANTASY_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: FFANTASY_AUDIOCPU,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: FFANTASY_SUB },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: FFANTASY_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FFANTASY_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FFANTASY_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: FFANTASY_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: FFANTASY_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: FFANTASY_PROMS },
];

static FFANTASY_DESC: RomSetDesc = RomSetDesc {
    shortname: "ffantasy",
    parent: Some("hippodrm"),
    bios: None,
    description: "Fighting Fantasy (Japan, revision 3)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FFANTASY_REGIONS,
};

// --- ffantasyj (Fighting Fantasy (Japan, revision 2)) ---

static FFANTASYJ_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ff-02-2.bin",
        size: 0x10000,
        crc32: 0x29fc22a7,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ff-01-2.bin",
        size: 0x10000,
        crc32: 0x9f617cb4,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ew05",
        size: 0x10000,
        crc32: 0xc76d65ec,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ew00",
        size: 0x10000,
        crc32: 0xe9b427a6,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static FFANTASYJ_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ew04",
    size: 0x8000,
    crc32: 0x9871b98d,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static FFANTASYJ_SUB: &[RomEntry] = &[RomEntry {
    name: "ew08",
    size: 0x10000,
    crc32: 0x53010534,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FFANTASYJ_CHAR: &[RomEntry] = &[
    RomEntry { name: "ev14", size: 0x10000, crc32: 0x686f72c1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ev13",
        size: 0x10000,
        crc32: 0xb787dcc9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static FFANTASYJ_TILES1: &[RomEntry] = &[
    RomEntry { name: "ew19", size: 0x8000, crc32: 0x6b80d7a3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew18",
        size: 0x8000,
        crc32: 0x78d3d764,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew20",
        size: 0x8000,
        crc32: 0xce9f5de3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew21",
        size: 0x8000,
        crc32: 0x487a7ba2,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FFANTASYJ_TILES2: &[RomEntry] = &[
    RomEntry { name: "ew24", size: 0x8000, crc32: 0x4e1bc2a4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew25",
        size: 0x8000,
        crc32: 0x9eb47dfb,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew23",
        size: 0x8000,
        crc32: 0x9ecf479e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew22",
        size: 0x8000,
        crc32: 0xe55669aa,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FFANTASYJ_SPRITES: &[RomEntry] = &[
    RomEntry { name: "ev15", size: 0x10000, crc32: 0x1d80f797, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew16",
        size: 0x10000,
        crc32: 0x96233177,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ev10",
        size: 0x10000,
        crc32: 0xc4e7116b,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew11",
        size: 0x10000,
        crc32: 0xf2e007fc,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ev06",
        size: 0x10000,
        crc32: 0x6c794f1a,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew07",
        size: 0x10000,
        crc32: 0x470b6989,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ev17",
        size: 0x10000,
        crc32: 0x045509d4,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew12",
        size: 0x10000,
        crc32: 0xa2d244bc,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static FFANTASYJ_OKI: &[RomEntry] = &[RomEntry {
    name: "ew03",
    size: 0x10000,
    crc32: 0xb606924d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FFANTASYJ_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e_a-1.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e_a-2.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static FFANTASYJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: FFANTASYJ_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: FFANTASYJ_AUDIOCPU,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: FFANTASYJ_SUB },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: FFANTASYJ_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FFANTASYJ_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FFANTASYJ_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: FFANTASYJ_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: FFANTASYJ_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: FFANTASYJ_PROMS },
];

static FFANTASYJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "ffantasyj",
    parent: Some("hippodrm"),
    bios: None,
    description: "Fighting Fantasy (Japan, revision 2)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FFANTASYJ_REGIONS,
};

// --- ffantasya (Fighting Fantasy (Japan)) ---

static FFANTASYA_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ev02",
        size: 0x10000,
        crc32: 0x797a7860,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ev01",
        size: 0x10000,
        crc32: 0x0f17184d,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ew05",
        size: 0x10000,
        crc32: 0xc76d65ec,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ew00",
        size: 0x10000,
        crc32: 0xe9b427a6,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static FFANTASYA_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ew04",
    size: 0x8000,
    crc32: 0x9871b98d,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static FFANTASYA_SUB: &[RomEntry] = &[RomEntry {
    name: "ew08",
    size: 0x10000,
    crc32: 0x53010534,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FFANTASYA_CHAR: &[RomEntry] = &[
    RomEntry { name: "ev14", size: 0x10000, crc32: 0x686f72c1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ev13",
        size: 0x10000,
        crc32: 0xb787dcc9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static FFANTASYA_TILES1: &[RomEntry] = &[
    RomEntry { name: "ew19", size: 0x8000, crc32: 0x6b80d7a3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew18",
        size: 0x8000,
        crc32: 0x78d3d764,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew20",
        size: 0x8000,
        crc32: 0xce9f5de3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew21",
        size: 0x8000,
        crc32: 0x487a7ba2,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FFANTASYA_TILES2: &[RomEntry] = &[
    RomEntry { name: "ew24", size: 0x8000, crc32: 0x4e1bc2a4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew25",
        size: 0x8000,
        crc32: 0x9eb47dfb,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew23",
        size: 0x8000,
        crc32: 0x9ecf479e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew22",
        size: 0x8000,
        crc32: 0xe55669aa,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FFANTASYA_SPRITES: &[RomEntry] = &[
    RomEntry { name: "ev15", size: 0x10000, crc32: 0x1d80f797, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ew16",
        size: 0x10000,
        crc32: 0x96233177,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ev10",
        size: 0x10000,
        crc32: 0xc4e7116b,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew11",
        size: 0x10000,
        crc32: 0xf2e007fc,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ev06",
        size: 0x10000,
        crc32: 0x6c794f1a,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew07",
        size: 0x10000,
        crc32: 0x470b6989,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ev17",
        size: 0x10000,
        crc32: 0x045509d4,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ew12",
        size: 0x10000,
        crc32: 0xa2d244bc,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static FFANTASYA_OKI: &[RomEntry] = &[RomEntry {
    name: "ew03",
    size: 0x10000,
    crc32: 0xb606924d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FFANTASYA_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e_a-1.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e_a-2.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static FFANTASYA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: FFANTASYA_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: FFANTASYA_AUDIOCPU,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: FFANTASYA_SUB },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: FFANTASYA_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FFANTASYA_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FFANTASYA_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: FFANTASYA_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: FFANTASYA_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: FFANTASYA_PROMS },
];

static FFANTASYA_DESC: RomSetDesc = RomSetDesc {
    shortname: "ffantasya",
    parent: Some("hippodrm"),
    bios: None,
    description: "Fighting Fantasy (Japan)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FFANTASYA_REGIONS,
};

// --- ffantasyb (Fighting Fantasy (Japan revision ?)) ---

static FFANTASYB_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "ex02-2",
        size: 0x10000,
        crc32: 0x4c26cda6,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ex01",
        size: 0x10000,
        crc32: 0xd2c4ab91,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ex05",
        size: 0x10000,
        crc32: 0xc76d65ec,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ex00",
        size: 0x10000,
        crc32: 0xe9b427a6,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static FFANTASYB_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ex04",
    size: 0x8000,
    crc32: 0x9871b98d,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static FFANTASYB_SUB: &[RomEntry] = &[RomEntry {
    name: "ex08",
    size: 0x10000,
    crc32: 0x53010534,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FFANTASYB_CHAR: &[RomEntry] = &[
    RomEntry { name: "ex14", size: 0x10000, crc32: 0x686f72c1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ex13",
        size: 0x10000,
        crc32: 0xb787dcc9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static FFANTASYB_TILES1: &[RomEntry] = &[
    RomEntry { name: "ex19", size: 0x8000, crc32: 0x6b80d7a3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ex18",
        size: 0x8000,
        crc32: 0x78d3d764,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ex20",
        size: 0x8000,
        crc32: 0xce9f5de3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ex21",
        size: 0x8000,
        crc32: 0x487a7ba2,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FFANTASYB_TILES2: &[RomEntry] = &[
    RomEntry { name: "ex24", size: 0x8000, crc32: 0x4e1bc2a4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ex25",
        size: 0x8000,
        crc32: 0x9eb47dfb,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ex23",
        size: 0x8000,
        crc32: 0x9ecf479e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ex22",
        size: 0x8000,
        crc32: 0xe55669aa,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FFANTASYB_SPRITES: &[RomEntry] = &[
    RomEntry { name: "ex15", size: 0x10000, crc32: 0x95423914, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ex16",
        size: 0x10000,
        crc32: 0x96233177,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ex10",
        size: 0x10000,
        crc32: 0x4c25dfe8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ex11",
        size: 0x10000,
        crc32: 0xf2e007fc,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ex06",
        size: 0x10000,
        crc32: 0xe4bb8199,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ex07",
        size: 0x10000,
        crc32: 0x470b6989,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ex17",
        size: 0x10000,
        crc32: 0x8c97c757,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ex12",
        size: 0x10000,
        crc32: 0xa2d244bc,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static FFANTASYB_OKI: &[RomEntry] = &[RomEntry {
    name: "ex03",
    size: 0x10000,
    crc32: 0xb606924d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FFANTASYB_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mb7116e_a-1.12c",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7122e_a-2.17e",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
];

static FFANTASYB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: FFANTASYB_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: FFANTASYB_AUDIOCPU,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: FFANTASYB_SUB },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: FFANTASYB_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FFANTASYB_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FFANTASYB_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: FFANTASYB_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: FFANTASYB_OKI },
    RomRegionDesc { name: "proms", total_size: 0x600, fill_byte: 0x00, entries: FFANTASYB_PROMS },
];

static FFANTASYB_DESC: RomSetDesc = RomSetDesc {
    shortname: "ffantasyb",
    parent: Some("hippodrm"),
    bios: None,
    description: "Fighting Fantasy (Japan revision ?)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FFANTASYB_REGIONS,
};

// --- secretag (Secret Agent (World, revision 3)) ---

static SECRETAG_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "fb14-3.17l",
        size: 0x10000,
        crc32: 0x9be6ac90,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fb12-3.9l",
        size: 0x10000,
        crc32: 0x28904b6b,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fb15.19l",
        size: 0x10000,
        crc32: 0x106bb26c,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fb13.11l",
        size: 0x10000,
        crc32: 0x90523413,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static SECRETAG_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "fb10.5h",
    size: 0x10000,
    crc32: 0xdfd2ff25,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SECRETAG_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "fb05.11a",
        size: 0x8000,
        crc32: 0x09802924,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fb04.9a",
        size: 0x8000,
        crc32: 0xec25b895,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static SECRETAG_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fb07.17a",
        size: 0x10000,
        crc32: 0xe932268b,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fb06.15a",
        size: 0x10000,
        crc32: 0xc4dd38c0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static SECRETAG_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "fb09.22a",
        size: 0x20000,
        crc32: 0x1395e9be,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fb08.21a",
        size: 0x20000,
        crc32: 0x4d7464db,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static SECRETAG_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fb01.4a",
        size: 0x20000,
        crc32: 0x99b0cd92,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fb03.7a",
        size: 0x20000,
        crc32: 0x0e7ea74d,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fb00.2a",
        size: 0x20000,
        crc32: 0xf7df3fd7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fb02.5a",
        size: 0x20000,
        crc32: 0x84e8da9d,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static SECRETAG_OKI: &[RomEntry] = &[RomEntry {
    name: "fa11.11k",
    size: 0x20000,
    crc32: 0x4e547bad,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SECRETAG_PROMS: &[RomEntry] = &[RomEntry {
    name: "mb7114h.21k",
    size: 0x100,
    crc32: 0xad26e8d4,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];

static SECRETAG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: SECRETAG_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SECRETAG_AUDIOCPU,
    },
    RomRegionDesc { name: "char", total_size: 0x10000, fill_byte: 0x00, entries: SECRETAG_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SECRETAG_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SECRETAG_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SECRETAG_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: SECRETAG_OKI },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: SECRETAG_PROMS },
];

static SECRETAG_DESC: RomSetDesc = RomSetDesc {
    shortname: "secretag",
    parent: None,
    bios: None,
    description: "Secret Agent (World, revision 3)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SECRETAG_REGIONS,
};

// --- secretagj (Secret Agent (Japan, revision 2)) ---

static SECRETAGJ_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "fc14-2.17l",
        size: 0x10000,
        crc32: 0xe4cc767d,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fc12-2.9l",
        size: 0x10000,
        crc32: 0x8a589c90,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fc15.19l",
        size: 0x10000,
        crc32: 0x106bb26c,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fc13.11l",
        size: 0x10000,
        crc32: 0x90523413,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static SECRETAGJ_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "fc10.5h",
    size: 0x10000,
    crc32: 0xdfd2ff25,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SECRETAGJ_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "fc05.11a",
        size: 0x8000,
        crc32: 0x09802924,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fc04.9a",
        size: 0x8000,
        crc32: 0xec25b895,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static SECRETAGJ_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fc07.17a",
        size: 0x10000,
        crc32: 0xe932268b,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fc06.15a",
        size: 0x10000,
        crc32: 0xc4dd38c0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static SECRETAGJ_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "fc09.22a",
        size: 0x20000,
        crc32: 0x1395e9be,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fc08.21a",
        size: 0x20000,
        crc32: 0x4d7464db,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static SECRETAGJ_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fc01.4a",
        size: 0x20000,
        crc32: 0x99b0cd92,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fc03.7a",
        size: 0x20000,
        crc32: 0x0e7ea74d,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fc00.2a",
        size: 0x20000,
        crc32: 0xf7df3fd7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fc02.5a",
        size: 0x20000,
        crc32: 0x84e8da9d,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static SECRETAGJ_OKI: &[RomEntry] = &[RomEntry {
    name: "fc11.11k",
    size: 0x20000,
    crc32: 0x4e547bad,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SECRETAGJ_PROMS: &[RomEntry] = &[RomEntry {
    name: "mb7114h.21k",
    size: 0x100,
    crc32: 0xad26e8d4,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];

static SECRETAGJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: SECRETAGJ_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SECRETAGJ_AUDIOCPU,
    },
    RomRegionDesc { name: "char", total_size: 0x10000, fill_byte: 0x00, entries: SECRETAGJ_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SECRETAGJ_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SECRETAGJ_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SECRETAGJ_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: SECRETAGJ_OKI },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: SECRETAGJ_PROMS },
];

static SECRETAGJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "secretagj",
    parent: Some("secretag"),
    bios: None,
    description: "Secret Agent (Japan, revision 2)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SECRETAGJ_REGIONS,
};

// --- slyspy (Sly Spy (US, revision 4)) ---

static SLYSPY_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "fa14-4.17l",
        size: 0x10000,
        crc32: 0x60f16e31,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fa12-4.9l",
        size: 0x10000,
        crc32: 0xb9b9fdcf,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fa15.19l",
        size: 0x10000,
        crc32: 0x04a79266,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fa13.11l",
        size: 0x10000,
        crc32: 0x641cc4b3,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static SLYSPY_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "fa10.5h",
    size: 0x10000,
    crc32: 0xdfd2ff25,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SLYSPY_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "fa05.11a",
        size: 0x8000,
        crc32: 0x09802924,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa04.9a",
        size: 0x8000,
        crc32: 0xec25b895,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static SLYSPY_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fa07.17a",
        size: 0x10000,
        crc32: 0xe932268b,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa06.15a",
        size: 0x10000,
        crc32: 0xc4dd38c0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static SLYSPY_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "fa09.22a",
        size: 0x20000,
        crc32: 0x1395e9be,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa08.21a",
        size: 0x20000,
        crc32: 0x4d7464db,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static SLYSPY_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fa01.4a",
        size: 0x20000,
        crc32: 0x99b0cd92,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa03.7a",
        size: 0x20000,
        crc32: 0x0e7ea74d,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa00.2a",
        size: 0x20000,
        crc32: 0xf7df3fd7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa02.5a",
        size: 0x20000,
        crc32: 0x84e8da9d,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static SLYSPY_OKI: &[RomEntry] = &[RomEntry {
    name: "fa11.11k",
    size: 0x20000,
    crc32: 0x4e547bad,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SLYSPY_PROMS: &[RomEntry] = &[RomEntry {
    name: "mb7114h.21k",
    size: 0x100,
    crc32: 0xad26e8d4,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];

static SLYSPY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: SLYSPY_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SLYSPY_AUDIOCPU,
    },
    RomRegionDesc { name: "char", total_size: 0x10000, fill_byte: 0x00, entries: SLYSPY_CHAR },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: SLYSPY_TILES1 },
    RomRegionDesc { name: "tiles2", total_size: 0x40000, fill_byte: 0x00, entries: SLYSPY_TILES2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SLYSPY_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: SLYSPY_OKI },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: SLYSPY_PROMS },
];

static SLYSPY_DESC: RomSetDesc = RomSetDesc {
    shortname: "slyspy",
    parent: Some("secretag"),
    bios: None,
    description: "Sly Spy (US, revision 4)",
    year: "1989",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SLYSPY_REGIONS,
};

// --- slyspy3 (Sly Spy (US, revision 3)) ---

static SLYSPY3_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "fa14-3.17l",
        size: 0x10000,
        crc32: 0x54353a84,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fa12-2.9l",
        size: 0x10000,
        crc32: 0x1b534294,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fa15.19l",
        size: 0x10000,
        crc32: 0x04a79266,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fa13.11l",
        size: 0x10000,
        crc32: 0x641cc4b3,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static SLYSPY3_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "fa10.5h",
    size: 0x10000,
    crc32: 0xdfd2ff25,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SLYSPY3_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "fa05.11a",
        size: 0x8000,
        crc32: 0x09802924,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa04.9a",
        size: 0x8000,
        crc32: 0xec25b895,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static SLYSPY3_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fa07.17a",
        size: 0x10000,
        crc32: 0xe932268b,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa06.15a",
        size: 0x10000,
        crc32: 0xc4dd38c0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static SLYSPY3_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "fa09.22a",
        size: 0x20000,
        crc32: 0x1395e9be,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa08.21a",
        size: 0x20000,
        crc32: 0x4d7464db,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static SLYSPY3_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fa01.4a",
        size: 0x20000,
        crc32: 0x99b0cd92,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa03.7a",
        size: 0x20000,
        crc32: 0x0e7ea74d,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa00.2a",
        size: 0x20000,
        crc32: 0xf7df3fd7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa02.5a",
        size: 0x20000,
        crc32: 0x84e8da9d,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static SLYSPY3_OKI: &[RomEntry] = &[RomEntry {
    name: "fa11.11k",
    size: 0x20000,
    crc32: 0x4e547bad,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SLYSPY3_PROMS: &[RomEntry] = &[RomEntry {
    name: "mb7114h.21k",
    size: 0x100,
    crc32: 0xad26e8d4,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];

static SLYSPY3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: SLYSPY3_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SLYSPY3_AUDIOCPU,
    },
    RomRegionDesc { name: "char", total_size: 0x10000, fill_byte: 0x00, entries: SLYSPY3_CHAR },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: SLYSPY3_TILES1 },
    RomRegionDesc { name: "tiles2", total_size: 0x40000, fill_byte: 0x00, entries: SLYSPY3_TILES2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SLYSPY3_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: SLYSPY3_OKI },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: SLYSPY3_PROMS },
];

static SLYSPY3_DESC: RomSetDesc = RomSetDesc {
    shortname: "slyspy3",
    parent: Some("secretag"),
    bios: None,
    description: "Sly Spy (US, revision 3)",
    year: "1989",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SLYSPY3_REGIONS,
};

// --- slyspy2 (Sly Spy (US, revision 2)) ---

static SLYSPY2_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "fa14-2.17l",
        size: 0x10000,
        crc32: 0x0e431e39,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fa12-2.9l",
        size: 0x10000,
        crc32: 0x1b534294,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fa15.19l",
        size: 0x10000,
        crc32: 0x04a79266,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fa13.11l",
        size: 0x10000,
        crc32: 0x641cc4b3,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static SLYSPY2_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "fa10.5h",
    size: 0x10000,
    crc32: 0xdfd2ff25,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SLYSPY2_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "fa05.11a",
        size: 0x8000,
        crc32: 0x09802924,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa04.9a",
        size: 0x8000,
        crc32: 0xec25b895,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static SLYSPY2_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fa07.17a",
        size: 0x10000,
        crc32: 0xe932268b,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa06.15a",
        size: 0x10000,
        crc32: 0xc4dd38c0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static SLYSPY2_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "fa09.22a",
        size: 0x20000,
        crc32: 0x1395e9be,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa08.21a",
        size: 0x20000,
        crc32: 0x4d7464db,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static SLYSPY2_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fa01.4a",
        size: 0x20000,
        crc32: 0x99b0cd92,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa03.7a",
        size: 0x20000,
        crc32: 0x0e7ea74d,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa00.2a",
        size: 0x20000,
        crc32: 0xf7df3fd7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fa02.5a",
        size: 0x20000,
        crc32: 0x84e8da9d,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static SLYSPY2_OKI: &[RomEntry] = &[RomEntry {
    name: "fa11.11k",
    size: 0x20000,
    crc32: 0x4e547bad,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SLYSPY2_PROMS: &[RomEntry] = &[RomEntry {
    name: "mb7114h.21k",
    size: 0x100,
    crc32: 0xad26e8d4,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];

static SLYSPY2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: SLYSPY2_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SLYSPY2_AUDIOCPU,
    },
    RomRegionDesc { name: "char", total_size: 0x10000, fill_byte: 0x00, entries: SLYSPY2_CHAR },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: SLYSPY2_TILES1 },
    RomRegionDesc { name: "tiles2", total_size: 0x40000, fill_byte: 0x00, entries: SLYSPY2_TILES2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SLYSPY2_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: SLYSPY2_OKI },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: SLYSPY2_PROMS },
];

static SLYSPY2_DESC: RomSetDesc = RomSetDesc {
    shortname: "slyspy2",
    parent: Some("secretag"),
    bios: None,
    description: "Sly Spy (US, revision 2)",
    year: "1989",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SLYSPY2_REGIONS,
};

// --- midres (Midnight Resistance (World, set 1)) ---

static MIDRES_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "fk14.17k",
        size: 0x20000,
        crc32: 0xde7522df,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fk12.13k",
        size: 0x20000,
        crc32: 0x3494b8c9,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl15.18k",
        size: 0x20000,
        crc32: 0x1328354e,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl13.15k",
        size: 0x20000,
        crc32: 0xe3b3955e,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static MIDRES_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "fl16.5f",
    size: 0x10000,
    crc32: 0x66360bdf,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIDRES_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "fk05.11a",
        size: 0x10000,
        crc32: 0x3cdb7453,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fk04.10a",
        size: 0x10000,
        crc32: 0x325ba20c,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static MIDRES_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fl-09.18a",
        size: 0x20000,
        crc32: 0x907d5910,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-08.16a",
        size: 0x20000,
        crc32: 0xa936c03c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-07.15a",
        size: 0x20000,
        crc32: 0x2068c45c,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-06.13a",
        size: 0x20000,
        crc32: 0xb7241ab9,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static MIDRES_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "fl-11.21a",
        size: 0x20000,
        crc32: 0xb86b73b4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-10.20a",
        size: 0x20000,
        crc32: 0x92245b29,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static MIDRES_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fl-01.4a",
        size: 0x20000,
        crc32: 0x2c8b35a7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-03.8a",
        size: 0x20000,
        crc32: 0x1eefed3c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-00.2a",
        size: 0x20000,
        crc32: 0x756fb801,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-02.6a",
        size: 0x20000,
        crc32: 0x54d2c120,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static MIDRES_OKI: &[RomEntry] = &[RomEntry {
    name: "fl17.1h",
    size: 0x20000,
    crc32: 0x9029965d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIDRES_PROMS: &[RomEntry] = &[RomEntry {
    name: "tb-7.22f",
    size: 0x100,
    crc32: 0xeb539ffb,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];

static MIDRES_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: MIDRES_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MIDRES_AUDIOCPU,
    },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: MIDRES_CHAR },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: MIDRES_TILES1 },
    RomRegionDesc { name: "tiles2", total_size: 0x40000, fill_byte: 0x00, entries: MIDRES_TILES2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MIDRES_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: MIDRES_OKI },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: MIDRES_PROMS },
];

static MIDRES_DESC: RomSetDesc = RomSetDesc {
    shortname: "midres",
    parent: None,
    bios: None,
    description: "Midnight Resistance (World, set 1)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: MIDRES_REGIONS,
};

// --- midres2 (Midnight Resistance (World, set 2)) ---

static MIDRES2_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "mr14.17k",
        size: 0x20000,
        crc32: 0xad4617a9,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mr12.13k",
        size: 0x20000,
        crc32: 0xc9ed677b,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl15.18k",
        size: 0x20000,
        crc32: 0x1328354e,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl13.15k",
        size: 0x20000,
        crc32: 0xe3b3955e,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static MIDRES2_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "fl16.5f",
    size: 0x10000,
    crc32: 0x66360bdf,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIDRES2_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "fl05.11a",
        size: 0x10000,
        crc32: 0xd75aba06,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl04.10a",
        size: 0x10000,
        crc32: 0x8f5bbb79,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static MIDRES2_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fl-09.18a",
        size: 0x20000,
        crc32: 0x907d5910,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-08.16a",
        size: 0x20000,
        crc32: 0xa936c03c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-07.15a",
        size: 0x20000,
        crc32: 0x2068c45c,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-06.13a",
        size: 0x20000,
        crc32: 0xb7241ab9,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static MIDRES2_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "fl-11.21a",
        size: 0x20000,
        crc32: 0xb86b73b4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-10.20a",
        size: 0x20000,
        crc32: 0x92245b29,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static MIDRES2_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fl-01.4a",
        size: 0x20000,
        crc32: 0x2c8b35a7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-03.8a",
        size: 0x20000,
        crc32: 0x1eefed3c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-00.2a",
        size: 0x20000,
        crc32: 0x756fb801,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-02.6a",
        size: 0x20000,
        crc32: 0x54d2c120,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static MIDRES2_OKI: &[RomEntry] = &[RomEntry {
    name: "fl17.1h",
    size: 0x20000,
    crc32: 0x9029965d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIDRES2_PROMS: &[RomEntry] = &[RomEntry {
    name: "tb-7.22f",
    size: 0x100,
    crc32: 0xeb539ffb,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];

static MIDRES2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: MIDRES2_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MIDRES2_AUDIOCPU,
    },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: MIDRES2_CHAR },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: MIDRES2_TILES1 },
    RomRegionDesc { name: "tiles2", total_size: 0x40000, fill_byte: 0x00, entries: MIDRES2_TILES2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MIDRES2_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: MIDRES2_OKI },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: MIDRES2_PROMS },
];

static MIDRES2_DESC: RomSetDesc = RomSetDesc {
    shortname: "midres2",
    parent: Some("midres"),
    bios: None,
    description: "Midnight Resistance (World, set 2)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: true,
    regions: MIDRES2_REGIONS,
};

// --- midresu (Midnight Resistance (US)) ---

static MIDRESU_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "fl14.17k",
        size: 0x20000,
        crc32: 0x2f9507a2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl12.13k",
        size: 0x20000,
        crc32: 0x3815ad9f,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl15.18k",
        size: 0x20000,
        crc32: 0x1328354e,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl13.15k",
        size: 0x20000,
        crc32: 0xe3b3955e,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static MIDRESU_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "fl16.5f",
    size: 0x10000,
    crc32: 0x66360bdf,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIDRESU_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "fl05.11a",
        size: 0x10000,
        crc32: 0xd75aba06,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl04.10a",
        size: 0x10000,
        crc32: 0x8f5bbb79,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static MIDRESU_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fl-09.18a",
        size: 0x20000,
        crc32: 0x907d5910,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-08.16a",
        size: 0x20000,
        crc32: 0xa936c03c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-07.15a",
        size: 0x20000,
        crc32: 0x2068c45c,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-06.13a",
        size: 0x20000,
        crc32: 0xb7241ab9,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static MIDRESU_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "fl-11.21a",
        size: 0x20000,
        crc32: 0xb86b73b4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-10.20a",
        size: 0x20000,
        crc32: 0x92245b29,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static MIDRESU_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fl-01.4a",
        size: 0x20000,
        crc32: 0x2c8b35a7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-03.8a",
        size: 0x20000,
        crc32: 0x1eefed3c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-00.2a",
        size: 0x20000,
        crc32: 0x756fb801,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-02.6a",
        size: 0x20000,
        crc32: 0x54d2c120,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static MIDRESU_OKI: &[RomEntry] = &[RomEntry {
    name: "fl17.1h",
    size: 0x20000,
    crc32: 0x9029965d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIDRESU_PROMS: &[RomEntry] = &[RomEntry {
    name: "tb-7.22f",
    size: 0x100,
    crc32: 0xeb539ffb,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];

static MIDRESU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: MIDRESU_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MIDRESU_AUDIOCPU,
    },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: MIDRESU_CHAR },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: MIDRESU_TILES1 },
    RomRegionDesc { name: "tiles2", total_size: 0x40000, fill_byte: 0x00, entries: MIDRESU_TILES2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MIDRESU_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: MIDRESU_OKI },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: MIDRESU_PROMS },
];

static MIDRESU_DESC: RomSetDesc = RomSetDesc {
    shortname: "midresu",
    parent: Some("midres"),
    bios: None,
    description: "Midnight Resistance (US)",
    year: "1989",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: MIDRESU_REGIONS,
};

// --- midresj (Midnight Resistance (Japan)) ---

static MIDRESJ_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "fh14.17k",
        size: 0x20000,
        crc32: 0x6d632a51,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fh12.13k",
        size: 0x20000,
        crc32: 0x45143384,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl15.18k",
        size: 0x20000,
        crc32: 0x1328354e,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl13.15k",
        size: 0x20000,
        crc32: 0xe3b3955e,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static MIDRESJ_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "fh16.5f",
    size: 0x10000,
    crc32: 0x00736f32,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIDRESJ_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "fl05.11a",
        size: 0x10000,
        crc32: 0xd75aba06,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl04.10a",
        size: 0x10000,
        crc32: 0x8f5bbb79,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static MIDRESJ_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fl-09.18a",
        size: 0x20000,
        crc32: 0x907d5910,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-08.16a",
        size: 0x20000,
        crc32: 0xa936c03c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-07.15a",
        size: 0x20000,
        crc32: 0x2068c45c,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-06.13a",
        size: 0x20000,
        crc32: 0xb7241ab9,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static MIDRESJ_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "fl-11.21a",
        size: 0x20000,
        crc32: 0xb86b73b4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-10.20a",
        size: 0x20000,
        crc32: 0x92245b29,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static MIDRESJ_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fl-01.4a",
        size: 0x20000,
        crc32: 0x2c8b35a7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-03.8a",
        size: 0x20000,
        crc32: 0x1eefed3c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-00.2a",
        size: 0x20000,
        crc32: 0x756fb801,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fl-02.6a",
        size: 0x20000,
        crc32: 0x54d2c120,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static MIDRESJ_OKI: &[RomEntry] = &[RomEntry {
    name: "fh17.1h",
    size: 0x20000,
    crc32: 0xc7b0a24e,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIDRESJ_PROMS: &[RomEntry] = &[RomEntry {
    name: "tb-7.22f",
    size: 0x100,
    crc32: 0xeb539ffb,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];

static MIDRESJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: MIDRESJ_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MIDRESJ_AUDIOCPU,
    },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: MIDRESJ_CHAR },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: MIDRESJ_TILES1 },
    RomRegionDesc { name: "tiles2", total_size: 0x40000, fill_byte: 0x00, entries: MIDRESJ_TILES2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MIDRESJ_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: MIDRESJ_OKI },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: MIDRESJ_PROMS },
];

static MIDRESJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "midresj",
    parent: Some("midres"),
    bios: None,
    description: "Midnight Resistance (Japan)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: MIDRESJ_REGIONS,
};

// --- bouldash (Boulder Dash / Boulder Dash Part 2 (World)) ---

static BOULDASH_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "fw-15-2.17l",
        size: 0x10000,
        crc32: 0xca19a967,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fw-12-2.9l",
        size: 0x10000,
        crc32: 0x242bdc2a,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fw-16-2.19l",
        size: 0x10000,
        crc32: 0xb7217265,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fw-13-2.11l",
        size: 0x10000,
        crc32: 0x19209ef4,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fw-17-2.20l",
        size: 0x10000,
        crc32: 0x78a632a1,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fw-14-2.13l",
        size: 0x10000,
        crc32: 0x69b6112d,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static BOULDASH_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "fn-10",
    size: 0x10000,
    crc32: 0xc74106e7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BOULDASH_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "fn-04",
        size: 0x10000,
        crc32: 0x40f5a760,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fn-05",
        size: 0x10000,
        crc32: 0x824f2168,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static BOULDASH_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fn-07",
        size: 0x10000,
        crc32: 0xeac6a3b3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fn-06",
        size: 0x10000,
        crc32: 0x3feee292,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static BOULDASH_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "fn-09",
        size: 0x20000,
        crc32: 0xc2b27bd2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fn-08",
        size: 0x20000,
        crc32: 0x5ac97178,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static BOULDASH_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fn-01",
        size: 0x10000,
        crc32: 0x9333121b,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fn-03",
        size: 0x10000,
        crc32: 0x254ba60f,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fn-00",
        size: 0x10000,
        crc32: 0xec18d098,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fn-02",
        size: 0x10000,
        crc32: 0x4f060cba,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static BOULDASH_OKI: &[RomEntry] = &[RomEntry {
    name: "fn-11",
    size: 0x10000,
    crc32: 0x990fd8d9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BOULDASH_PROMS: &[RomEntry] = &[RomEntry {
    name: "ta-16.21k",
    size: 0x100,
    crc32: 0xad26e8d4,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];

static BOULDASH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: BOULDASH_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BOULDASH_AUDIOCPU,
    },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: BOULDASH_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: BOULDASH_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BOULDASH_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BOULDASH_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: BOULDASH_OKI },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: BOULDASH_PROMS },
];

static BOULDASH_DESC: RomSetDesc = RomSetDesc {
    shortname: "bouldash",
    parent: None,
    bios: None,
    description: "Boulder Dash / Boulder Dash Part 2 (World)",
    year: "1990",
    manufacturer: "Data East Corporation (licensed from First Star)",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BOULDASH_REGIONS,
};

// --- bouldashj (Boulder Dash / Boulder Dash Part 2 (Japan)) ---

static BOULDASHJ_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "fn-15-1.17l",
        size: 0x10000,
        crc32: 0xd3ef20f8,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fn-12-1.9l",
        size: 0x10000,
        crc32: 0xf4a10b45,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fn-16-.19l",
        size: 0x10000,
        crc32: 0xfd1806a5,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fn-13-.11l",
        size: 0x10000,
        crc32: 0xd24d3681,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fn-17-.20l",
        size: 0x10000,
        crc32: 0x28d48a37,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fn-14-.13l",
        size: 0x10000,
        crc32: 0x8c61c682,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static BOULDASHJ_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "fn-10",
    size: 0x10000,
    crc32: 0xc74106e7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BOULDASHJ_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "fn-04",
        size: 0x10000,
        crc32: 0x40f5a760,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fn-05",
        size: 0x10000,
        crc32: 0x824f2168,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static BOULDASHJ_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fn-07",
        size: 0x10000,
        crc32: 0xeac6a3b3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fn-06",
        size: 0x10000,
        crc32: 0x3feee292,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static BOULDASHJ_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "fn-09",
        size: 0x20000,
        crc32: 0xc2b27bd2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fn-08",
        size: 0x20000,
        crc32: 0x5ac97178,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static BOULDASHJ_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fn-01",
        size: 0x10000,
        crc32: 0x9333121b,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fn-03",
        size: 0x10000,
        crc32: 0x254ba60f,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fn-00",
        size: 0x10000,
        crc32: 0xec18d098,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fn-02",
        size: 0x10000,
        crc32: 0x4f060cba,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static BOULDASHJ_OKI: &[RomEntry] = &[RomEntry {
    name: "fn-11",
    size: 0x10000,
    crc32: 0x990fd8d9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BOULDASHJ_PROMS: &[RomEntry] = &[RomEntry {
    name: "ta-16.21k",
    size: 0x100,
    crc32: 0xad26e8d4,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];

static BOULDASHJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: BOULDASHJ_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BOULDASHJ_AUDIOCPU,
    },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: BOULDASHJ_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: BOULDASHJ_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BOULDASHJ_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BOULDASHJ_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: BOULDASHJ_OKI },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: BOULDASHJ_PROMS },
];

static BOULDASHJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "bouldashj",
    parent: Some("bouldash"),
    bios: None,
    description: "Boulder Dash / Boulder Dash Part 2 (Japan)",
    year: "1990",
    manufacturer: "Data East Corporation (licensed from First Star)",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BOULDASHJ_REGIONS,
};

// --- robocopb (Robocop (World bootleg)) ---

static ROBOCOPB_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "robop_05.rom",
        size: 0x10000,
        crc32: 0xbcef3e9b,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "robop_01.rom",
        size: 0x10000,
        crc32: 0xc9803685,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "robop_04.rom",
        size: 0x10000,
        crc32: 0x9d7b79e0,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "robop_00.rom",
        size: 0x10000,
        crc32: 0x80ba64ab,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOPB_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "ep03-3",
    size: 0x8000,
    crc32: 0x5b164b24,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static ROBOCOPB_CHAR: &[RomEntry] = &[
    RomEntry { name: "ep23", size: 0x10000, crc32: 0xa77e4ab1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep22",
        size: 0x10000,
        crc32: 0x9fbd6903,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPB_TILES1: &[RomEntry] = &[
    RomEntry { name: "ep20", size: 0x10000, crc32: 0x1d8d38b8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep21",
        size: 0x10000,
        crc32: 0x187929b2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep18",
        size: 0x10000,
        crc32: 0xb6580b5e,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep19",
        size: 0x10000,
        crc32: 0x9bad01c7,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPB_TILES2: &[RomEntry] = &[
    RomEntry { name: "ep14", size: 0x8000, crc32: 0xca56ceda, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep15",
        size: 0x8000,
        crc32: 0xa945269c,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep16",
        size: 0x8000,
        crc32: 0xe7fa4d58,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep17",
        size: 0x8000,
        crc32: 0x84aae89d,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPB_SPRITES: &[RomEntry] = &[
    RomEntry { name: "ep07", size: 0x10000, crc32: 0x495d75cf, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ep06",
        size: 0x8000,
        crc32: 0xa2ae32e2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep11",
        size: 0x10000,
        crc32: 0x62fa425a,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep10",
        size: 0x8000,
        crc32: 0xcce3bd95,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep09",
        size: 0x10000,
        crc32: 0x11bed656,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep08",
        size: 0x8000,
        crc32: 0xc45c7b4c,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep13",
        size: 0x10000,
        crc32: 0x8fca9f28,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ep12",
        size: 0x8000,
        crc32: 0x3cd1d0c3,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOPB_OKI: &[RomEntry] = &[RomEntry {
    name: "ep02",
    size: 0x10000,
    crc32: 0x711ce46f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOPB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: ROBOCOPB_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: ROBOCOPB_AUDIOCPU,
    },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: ROBOCOPB_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROBOCOPB_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROBOCOPB_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROBOCOPB_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: ROBOCOPB_OKI },
];

static ROBOCOPB_DESC: RomSetDesc = RomSetDesc {
    shortname: "robocopb",
    parent: Some("robocop"),
    bios: None,
    description: "Robocop (World bootleg)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ROBOCOPB_REGIONS,
};

// --- drgninjab (Dragonninja (bootleg)) ---

static DRGNINJAB_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "n-12.d2",
        size: 0x10000,
        crc32: 0x5a70eb52,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "n-11.a2",
        size: 0x10000,
        crc32: 0x3887eb92,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "eg06.6c",
        size: 0x10000,
        crc32: 0x2b81faf7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "eg03.6a",
        size: 0x10000,
        crc32: 0xc52c2e9d,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static DRGNINJAB_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "eg07.8a",
    size: 0x8000,
    crc32: 0x001d2f51,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static DRGNINJAB_MCU: &[RomEntry] = &[RomEntry {
    name: "i8751",
    size: 0x1000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];

static DRGNINJAB_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "eg25.bin",
        size: 0x8000,
        crc32: 0xdd557b19,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg26.16h",
        size: 0x8000,
        crc32: 0x5d75fc8f,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static DRGNINJAB_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "eg18.14d",
        size: 0x10000,
        crc32: 0x05cfc3e5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg20.17d",
        size: 0x10000,
        crc32: 0xe11e988f,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg22.14f",
        size: 0x10000,
        crc32: 0xb893d880,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg24.17f",
        size: 0x10000,
        crc32: 0x6f226dda,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static DRGNINJAB_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "eg30.9h",
        size: 0x10000,
        crc32: 0x2438e67e,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg28.9f",
        size: 0x10000,
        crc32: 0x5c692ab3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static DRGNINJAB_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "eg15.16c",
        size: 0x10000,
        crc32: 0x5617d67f,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg16.17c",
        size: 0x8000,
        crc32: 0x17e42633,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg11.16a",
        size: 0x10000,
        crc32: 0xba83e8d8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg12.17a",
        size: 0x8000,
        crc32: 0xfea2a134,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg13.13c",
        size: 0x10000,
        crc32: 0xfd91e08e,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg14.14c",
        size: 0x8000,
        crc32: 0xe83c760a,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg09.13a",
        size: 0x10000,
        crc32: 0x601b7b23,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg10.14a",
        size: 0x8000,
        crc32: 0xeeee8a1a,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static DRGNINJAB_OKI: &[RomEntry] = &[RomEntry {
    name: "eg08.2c",
    size: 0x10000,
    crc32: 0x92f2c916,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DRGNINJAB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: DRGNINJAB_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: DRGNINJAB_AUDIOCPU,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: DRGNINJAB_MCU },
    RomRegionDesc { name: "char", total_size: 0x10000, fill_byte: 0x00, entries: DRGNINJAB_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: DRGNINJAB_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: DRGNINJAB_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: DRGNINJAB_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: DRGNINJAB_OKI },
];

static DRGNINJAB_DESC: RomSetDesc = RomSetDesc {
    shortname: "drgninjab",
    parent: Some("baddudes"),
    bios: None,
    description: "Dragonninja (bootleg)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DRGNINJAB_REGIONS,
};

// --- drgninjab2 (Dragonninja (bootleg with 68705)) ---

static DRGNINJAB2_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "a14.3e",
        size: 0x10000,
        crc32: 0xc4b9f4e7,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a11.3b",
        size: 0x10000,
        crc32: 0xe4cc7c60,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a12.2e",
        size: 0x10000,
        crc32: 0x2b81faf7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a9.2b",
        size: 0x10000,
        crc32: 0xc52c2e9d,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static DRGNINJAB2_AUDIOCPU: &[RomEntry] = &[RomEntry {
    name: "a15.7b",
    size: 0x8000,
    crc32: 0x82007af2,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static DRGNINJAB2_MCU: &[RomEntry] = &[RomEntry {
    name: "68705r3.0m",
    size: 0x1000,
    crc32: 0x34bc5e7f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DRGNINJAB2_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "a22.9m",
        size: 0x8000,
        crc32: 0x6791bc20,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a23.9n",
        size: 0x8000,
        crc32: 0x5d75fc8f,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static DRGNINJAB2_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "a25.10f",
        size: 0x10000,
        crc32: 0x05cfc3e5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a27.10h",
        size: 0x10000,
        crc32: 0xe11e988f,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a24.10e",
        size: 0x10000,
        crc32: 0xb893d880,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a26.10g",
        size: 0x10000,
        crc32: 0x6f226dda,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static DRGNINJAB2_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "a29.10k",
        size: 0x8000,
        crc32: 0x4bf80966,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a21.9k",
        size: 0x8000,
        crc32: 0xb2e989fc,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a28.10j",
        size: 0x8000,
        crc32: 0x2d38032d,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a20.9j",
        size: 0x8000,
        crc32: 0xe71c0793,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static DRGNINJAB2_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "a6.4g",
        size: 0x10000,
        crc32: 0x5617d67f,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2.4c",
        size: 0x8000,
        crc32: 0x17e42633,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a8.5g",
        size: 0x10000,
        crc32: 0xba83e8d8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a4.5c",
        size: 0x8000,
        crc32: 0xfea2a134,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a5.3g",
        size: 0x10000,
        crc32: 0xfd91e08e,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a1.3c",
        size: 0x8000,
        crc32: 0xe83c760a,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a7.4-5g",
        size: 0x10000,
        crc32: 0x601b7b23,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a3.4-5c",
        size: 0x8000,
        crc32: 0xeeee8a1a,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static DRGNINJAB2_OKI: &[RomEntry] = &[RomEntry {
    name: "a30.10b",
    size: 0x10000,
    crc32: 0xf6806826,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DRGNINJAB2_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "n82s129an.12c",
        size: 0x100,
        crc32: 0x78994fdb,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "n82s129an.2q",
        size: 0x100,
        crc32: 0xaf46d1ee,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "n82s129an.3p",
        size: 0x100,
        crc32: 0x9f6aa3e5,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "n82s131n.5q",
        size: 0x200,
        crc32: 0x86e775f8,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "n82s137n.8u",
        size: 0x400,
        crc32: 0xa5cda23e,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
];

static DRGNINJAB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: DRGNINJAB2_MAINCPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: DRGNINJAB2_AUDIOCPU,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: DRGNINJAB2_MCU },
    RomRegionDesc { name: "char", total_size: 0x10000, fill_byte: 0x00, entries: DRGNINJAB2_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: DRGNINJAB2_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: DRGNINJAB2_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: DRGNINJAB2_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: DRGNINJAB2_OKI },
    RomRegionDesc {
        name: "proms",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: DRGNINJAB2_PROMS,
    },
];

static DRGNINJAB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "drgninjab2",
    parent: Some("baddudes"),
    bios: None,
    description: "Dragonninja (bootleg with 68705)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_HORIZ,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DRGNINJAB2_REGIONS,
};

/// All 32 DEC0 / DEC1 ROM set descriptors.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &HBARREL_DESC,
    &HBARRELU_DESC,
    &HBARRELUA_DESC,
    &BADDUDES_DESC,
    &DRGNINJA_DESC,
    &BIRDTRY_DESC,
    &BIRDTRYA_DESC,
    &BIRDTRYB_DESC,
    &ROBOCOP_DESC,
    &ROBOCOPW_DESC,
    &ROBOCOPJ_DESC,
    &ROBOCOPU_DESC,
    &ROBOCOPU0_DESC,
    &HIPPODRM_DESC,
    &FFANTASY_DESC,
    &FFANTASYJ_DESC,
    &FFANTASYA_DESC,
    &FFANTASYB_DESC,
    &SECRETAG_DESC,
    &SECRETAGJ_DESC,
    &SLYSPY_DESC,
    &SLYSPY3_DESC,
    &SLYSPY2_DESC,
    &MIDRES_DESC,
    &MIDRES2_DESC,
    &MIDRESU_DESC,
    &MIDRESJ_DESC,
    &BOULDASH_DESC,
    &BOULDASHJ_DESC,
    &ROBOCOPB_DESC,
    &DRGNINJAB_DESC,
    &DRGNINJAB2_DESC,
];
