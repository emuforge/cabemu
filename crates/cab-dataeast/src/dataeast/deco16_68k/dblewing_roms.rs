//! Static ROM manifests for the Data East / Mitchell `dblewing` board family
//! (`dblewing`, `dblewinga`, `dblewingb`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `dblewing.cpp`.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::dblewing::DRIVER_ID;

const DBLEWING_SCREEN: ScreenSpec =
    ScreenSpec { width: 320, height: 240, refresh_hz: 58.443, orientation: Orientation::Rotate90 };

static DBLEWING_AUDIO: &[RomEntry] = &[RomEntry {
    name: "kp_02-.10h",
    size: 0x10000,
    crc32: 0xDEF035FA,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static DBLEWING_TILES: &[RomEntry] = &[RomEntry {
    name: "mbe-02.8h",
    size: 0x100000,
    crc32: 0x5A6D3AC5,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static DBLEWING_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "mbe-00.14a",
        size: 0x100000,
        crc32: 0xE33F5C93,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mbe-01.16a",
        size: 0x100000,
        crc32: 0xEF452AD7,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static DBLEWING_OKI: &[RomEntry] = &[RomEntry {
    name: "kp_03-.16h",
    size: 0x20000,
    crc32: 0x5D7F930D,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static DBLEWING_DESC: RomSetDesc = RomSetDesc {
    shortname: "dblewing",
    parent: None,
    bios: None,
    description: "Double Wings (set 1)",
    year: "1993",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: DBLEWING_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "kp_00-.3d",
                    size: 0x40000,
                    crc32: 0x547DC83E,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "kp_01-.5d",
                    size: 0x40000,
                    crc32: 0x7A210C33,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: DBLEWING_AUDIO,
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: DBLEWING_TILES,
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: DBLEWING_SPRITES,
        },
        RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: DBLEWING_OKI },
    ],
};

static DBLEWINGA_DESC: RomSetDesc = RomSetDesc {
    shortname: "dblewinga",
    parent: Some("dblewing"),
    bios: None,
    description: "Double Wings (set 2)",
    year: "1993",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: DBLEWING_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "2.3d",
                    size: 0x40000,
                    crc32: 0x1E6B0653,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "1.5d",
                    size: 0x40000,
                    crc32: 0x4D537DC9,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: DBLEWING_AUDIO,
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: DBLEWING_TILES,
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: DBLEWING_SPRITES,
        },
        RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: DBLEWING_OKI },
    ],
};

static DBLEWINGB_DESC: RomSetDesc = RomSetDesc {
    shortname: "dblewingb",
    parent: Some("dblewing"),
    bios: None,
    description: "Double Wings (Asia)",
    year: "1994",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: DBLEWING_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "17.3d",
                    size: 0x40000,
                    crc32: 0x3A7BA822,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "18.5d",
                    size: 0x40000,
                    crc32: 0xE5F5F004,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: DBLEWING_AUDIO,
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: DBLEWING_TILES,
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: DBLEWING_SPRITES,
        },
        RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: DBLEWING_OKI },
    ],
};

/// All ROM sets supported by the `deco_dblewing` driver.
pub static ROM_SETS: &[&RomSetDesc] = &[&DBLEWING_DESC, &DBLEWINGA_DESC, &DBLEWINGB_DESC];
