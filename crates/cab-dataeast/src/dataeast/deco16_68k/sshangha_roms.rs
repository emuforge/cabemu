//! Static ROM manifests for the Hot-B / Data East `sshangha` board family
//! (`sshangha`, `sshanghaj`, `sshanghak`, `sshanghab`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `sshangha.cpp`.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::sshangha::DRIVER_ID;

const SSHANGHA_SCREEN: ScreenSpec =
    ScreenSpec { width: 320, height: 240, refresh_hz: 60.0, orientation: Orientation::Horizontal };

static SSHANGHA_TILES: &[RomEntry] = &[
    RomEntry {
        name: "ss001.u8",
        size: 0x100000,
        crc32: 0xEBECA5B7,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ss002.u7",
        size: 0x100000,
        crc32: 0x67659F29,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static SSHANGHA_SPRITES1: &[RomEntry] = &[
    RomEntry {
        name: "ss003.u39",
        size: 0x100000,
        crc32: 0xFBECDE72,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ss004.u37",
        size: 0x100000,
        crc32: 0x98B82C5E,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static SSHANGHA_SPRITES2: &[RomEntry] = &[
    RomEntry {
        name: "ss003.u47",
        size: 0x100000,
        crc32: 0xFBECDE72,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ss004.u46",
        size: 0x100000,
        crc32: 0x98B82C5E,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static SSHANGHA_OKI: &[RomEntry] = &[RomEntry {
    name: "ss005.u86",
    size: 0x40000,
    crc32: 0xC53A82AD,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static SSHANGHA_AUDIO_ALT: &[RomEntry] = &[RomEntry {
    name: "ss008.u82",
    size: 0x10000,
    crc32: 0x04DC3647,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static SSHANGHA_DESC: RomSetDesc = RomSetDesc {
    shortname: "sshangha",
    parent: None,
    bios: None,
    description: "Super Shanghai Dragon's Eye (World)",
    year: "1992",
    manufacturer: "Hot-B",
    driver_id: DRIVER_ID,
    screen: SSHANGHA_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x40000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "ss007e.u28",
                    size: 0x20000,
                    crc32: 0x5F275F6E,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "ss006e.u27",
                    size: 0x20000,
                    crc32: 0x111327FE,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "ss008-1.u82",
                size: 0x10000,
                crc32: 0xFF128B54,
                offset: 0x00000,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: SSHANGHA_TILES,
        },
        RomRegionDesc {
            name: "sprites1",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: SSHANGHA_SPRITES1,
        },
        RomRegionDesc {
            name: "sprites2",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: SSHANGHA_SPRITES2,
        },
        RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: SSHANGHA_OKI },
    ],
};

static SSHANGHAJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "sshanghaj",
    parent: Some("sshangha"),
    bios: None,
    description: "Super Shanghai Dragon's Eye (Japan)",
    year: "1992",
    manufacturer: "Hot-B",
    driver_id: DRIVER_ID,
    screen: SSHANGHA_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x40000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "ss007-1.u28",
                    size: 0x20000,
                    crc32: 0xBC466EDF,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "ss006-1.u27",
                    size: 0x20000,
                    crc32: 0x872A2A2D,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: SSHANGHA_AUDIO_ALT,
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: SSHANGHA_TILES,
        },
        RomRegionDesc {
            name: "sprites1",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: SSHANGHA_SPRITES1,
        },
        RomRegionDesc {
            name: "sprites2",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: SSHANGHA_SPRITES2,
        },
        RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: SSHANGHA_OKI },
    ],
};

static SSHANGHAK_DESC: RomSetDesc = RomSetDesc {
    shortname: "sshanghak",
    parent: Some("sshangha"),
    bios: None,
    description: "Super Shanghai Dragon's Eye (Korea)",
    year: "1992",
    manufacturer: "Hot-B (Taito license)",
    driver_id: DRIVER_ID,
    screen: SSHANGHA_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x40000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "ss007k.u28",
                    size: 0x20000,
                    crc32: 0x90DBF11C,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "ss006k.u27",
                    size: 0x20000,
                    crc32: 0x07D94579,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: SSHANGHA_AUDIO_ALT,
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: SSHANGHA_TILES,
        },
        RomRegionDesc {
            name: "sprites1",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: SSHANGHA_SPRITES1,
        },
        RomRegionDesc {
            name: "sprites2",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: SSHANGHA_SPRITES2,
        },
        RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: SSHANGHA_OKI },
    ],
};

static SSHANGHAB_DESC: RomSetDesc = RomSetDesc {
    shortname: "sshanghab",
    parent: Some("sshangha"),
    bios: None,
    description: "Super Shanghai Dragon's Eye (World, bootleg)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SSHANGHA_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x40000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "sshanb_2.010",
                    size: 0x20000,
                    crc32: 0xBC7ED254,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "sshanb_1.010",
                    size: 0x20000,
                    crc32: 0x7B049F49,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: SSHANGHA_AUDIO_ALT,
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: SSHANGHA_TILES,
        },
        RomRegionDesc {
            name: "sprites1",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: SSHANGHA_SPRITES1,
        },
        RomRegionDesc {
            name: "sprites2",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: SSHANGHA_SPRITES2,
        },
        RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: SSHANGHA_OKI },
    ],
};

/// All ROM sets supported by the `deco_sshangha` driver.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&SSHANGHA_DESC, &SSHANGHAJ_DESC, &SSHANGHAK_DESC, &SSHANGHAB_DESC];
