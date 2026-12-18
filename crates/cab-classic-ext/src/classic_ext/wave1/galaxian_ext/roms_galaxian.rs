//! Static ROM set manifests for extended Galaxian-family sets (from audited MAME BSD-3-Clause `galaxian/galaxian.cpp`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::meta::{GameMeta, RomPatchOp};

static SUPERGS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7f.bin",
        size: 0x1000,
        crc32: 0x4335B1DE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "superg.w",
        size: 0x800,
        crc32: 0xDDEABDAE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "superg.y",
        size: 0x800,
        crc32: 0x9463F753,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "supergs.z",
        size: 0x800,
        crc32: 0x95E9005C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static SUPERGS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galmidw.1j",
        size: 0x800,
        crc32: 0x84DECF98,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galmidw.1k",
        size: 0x800,
        crc32: 0xC31ADA9E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SUPERGS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SUPERGS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SUPERGS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SUPERGS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SUPERGS_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `supergs`.
pub static SUPERGS_DESC: RomSetDesc = RomSetDesc {
    shortname: "supergs",
    parent: Some("galaxian"),
    bios: None,
    description: "Super Galaxians (Silver Systems)",
    year: "1979",
    manufacturer: "hack",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SUPERGS_REGIONS,
};

static FNTSPCIAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "fs-3_7d.bin",
        size: 0x800,
        crc32: 0xE8F3AA67,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fs-4_7e.bin",
        size: 0x800,
        crc32: 0xF58283E3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fs-5_7j.bin",
        size: 0x800,
        crc32: 0xDDEABDAE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fs-6_7n.bin",
        size: 0x800,
        crc32: 0x9463F753,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fs-7_7p.bin",
        size: 0x800,
        crc32: 0x6A8715FD,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static FNTSPCIAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "fs-1_1k.bin",
        size: 0x800,
        crc32: 0x977E37CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fs-2_1h.bin",
        size: 0x800,
        crc32: 0xD0BA22C9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FNTSPCIAN_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FNTSPCIAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: FNTSPCIAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FNTSPCIAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FNTSPCIAN_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `fntspcian`.
pub static FNTSPCIAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "fntspcian",
    parent: Some("galaxian"),
    bios: None,
    description: "Fantastic Spacians (hack of 'Super Galaxians')",
    year: "1979",
    manufacturer: "hack (Hoei)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FNTSPCIAN_REGIONS,
};

static GALAXIAMV_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1-2708.bin",
        size: 0x400,
        crc32: 0x7FA16C70,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2-2708.bin",
        size: 0x400,
        crc32: 0xAFEC8ADB,
        offset: 0x400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3-2708.bin",
        size: 0x400,
        crc32: 0x770988B5,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4-2708.bin",
        size: 0x400,
        crc32: 0xDE7E7770,
        offset: 0xc00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5-2708.bin",
        size: 0x400,
        crc32: 0xA916C919,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6-2708.bin",
        size: 0x400,
        crc32: 0x9175882B,
        offset: 0x1400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7-2708.bin",
        size: 0x400,
        crc32: 0x6A57F9E8,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8-2708.bin",
        size: 0x400,
        crc32: 0x8EEB4C6F,
        offset: 0x1c00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9-2708.bin",
        size: 0x400,
        crc32: 0xDE598114,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10-2708.bin",
        size: 0x400,
        crc32: 0x9EC63321,
        offset: 0x2400,
        flags: RomFlags::NONE,
    },
];

static GALAXIAMV_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "11-tms2516.bin",
        size: 0x800,
        crc32: 0x977E37CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12-tms2516.bin",
        size: 0x800,
        crc32: 0xD0BA22C9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXIAMV_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.bin",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXIAMV_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIAMV_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIAMV_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIAMV_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxiamv`.
pub static GALAXIAMV_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxiamv",
    parent: Some("galaxian"),
    bios: None,
    description: "Diviertate Galaxia (Multivideo, Spanish bootleg of Galaxian)",
    year: "1979",
    manufacturer: "bootleg (Multivideo)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIAMV_REGIONS,
};

static GALAXIANOLY_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "20.bin", size: 0x400, crc32: 0x164B5C73, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "21.bin",
        size: 0x400,
        crc32: 0xCAD1E702,
        offset: 0x400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.bin",
        size: 0x400,
        crc32: 0x30E28016,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "23.bin",
        size: 0x400,
        crc32: 0xDE7E7770,
        offset: 0xc00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "24.bin",
        size: 0x400,
        crc32: 0xA916C919,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "25.bin",
        size: 0x400,
        crc32: 0x9175882B,
        offset: 0x1400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "26.bin",
        size: 0x400,
        crc32: 0x5AF35F13,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27.bin",
        size: 0x400,
        crc32: 0x47F0D18A,
        offset: 0x1c00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "28.bin",
        size: 0x400,
        crc32: 0x44B93D2E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "29.bin",
        size: 0x400,
        crc32: 0xAD127C30,
        offset: 0x2400,
        flags: RomFlags::NONE,
    },
];

static GALAXIANOLY_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1h.bin", size: 0x800, crc32: 0x724A2044, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "1k.bin",
        size: 0x800,
        crc32: 0x656000A7,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXIANOLY_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static GALAXIANOLY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIANOLY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIANOLY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIANOLY_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxianoly`.
pub static GALAXIANOLY_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxianoly",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (Olympia bootleg)",
    year: "1979",
    manufacturer: "bootleg (Olympia)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIANOLY_REGIONS,
};

static MCWARS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.7f", size: 0x800, crc32: 0xD493CFD1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2.7h", size: 0x800, crc32: 0xF58283E3, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "3.7k",
        size: 0x800,
        crc32: 0x4C7031C0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.7m",
        size: 0x800,
        crc32: 0x04329E33,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.8f",
        size: 0x800,
        crc32: 0xB71FC917,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static MCWARS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6.1h", size: 0x800, crc32: 0x39FB43A4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "7.1k", size: 0x800, crc32: 0x7E3F56A2, offset: 0x800, flags: RomFlags::NONE },
];

static MCWARS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6l",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MCWARS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MCWARS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MCWARS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MCWARS_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mcwars`.
pub static MCWARS_DESC: RomSetDesc = RomSetDesc {
    shortname: "mcwars",
    parent: Some("galaxian"),
    bios: None,
    description: "Macro-Cosm Wars (bootleg of Galaxian)",
    year: "1979",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MCWARS_REGIONS,
};

static GALARTIC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "piii.1", size: 0x800, crc32: 0x78DD272D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "piii.2",
        size: 0x800,
        crc32: 0x465A9B45,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "piii.3",
        size: 0x800,
        crc32: 0x03E36737,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "piii.4",
        size: 0x800,
        crc32: 0xCE012B3F,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "piii.5",
        size: 0x800,
        crc32: 0x9ACE06CF,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALARTIC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "piii.6", size: 0x800, crc32: 0x977E37CF, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "piii.7",
        size: 0x800,
        crc32: 0xD0BA22C9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALARTIC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALARTIC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALARTIC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALARTIC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALARTIC_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galartic`.
pub static GALARTIC_DESC: RomSetDesc = RomSetDesc {
    shortname: "galartic",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (Artic System bootleg)",
    year: "1979",
    manufacturer: "bootleg (Artic System)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GALARTIC_REGIONS,
};

static SGALWARS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2716.5", size: 0x800, crc32: 0xE8F3AA67, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2716.4",
        size: 0x800,
        crc32: 0xF58283E3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716.3",
        size: 0x800,
        crc32: 0xDDEABDAE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716.2",
        size: 0x800,
        crc32: 0x9463F753,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716.1",
        size: 0x800,
        crc32: 0xDFC20E57,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static SGALWARS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2716.1jh",
        size: 0x800,
        crc32: 0x84DECF98,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716.1lk",
        size: 0x800,
        crc32: 0xC31ADA9E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SGALWARS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SGALWARS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SGALWARS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SGALWARS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SGALWARS_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `sgalwars`.
pub static SGALWARS_DESC: RomSetDesc = RomSetDesc {
    shortname: "sgalwars",
    parent: Some("galaxian"),
    bios: None,
    description: "Super Galactic Wars (bootleg of Galaxian)",
    year: "1979",
    manufacturer: "bootleg (Competitive Video)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SGALWARS_REGIONS,
};

static KAMIKAZP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kk1pmc.bin",
        size: 0x800,
        crc32: 0x4A29BBE4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk2pmc.bin",
        size: 0x800,
        crc32: 0x65C57131,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk3pmc.bin",
        size: 0x800,
        crc32: 0x24CF6DA0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk4pmc.bin",
        size: 0x800,
        crc32: 0x5E5EBCA8,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk5pmc.bin",
        size: 0x800,
        crc32: 0x6D325B14,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk6pmc.bin",
        size: 0x800,
        crc32: 0x05883C29,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static KAMIKAZP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kk8pmc.bin",
        size: 0x800,
        crc32: 0x96B268B1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk7pmc.bin",
        size: 0x800,
        crc32: 0x58673A07,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static KAMIKAZP_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static KAMIKAZP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: KAMIKAZP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: KAMIKAZP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: KAMIKAZP_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `kamikazp`.
pub static KAMIKAZP_DESC: RomSetDesc = RomSetDesc {
    shortname: "kamikazp",
    parent: Some("galaxian"),
    bios: None,
    description: "Kamikaze (Potomac Games, bootleg of Galaxian)",
    year: "1979",
    manufacturer: "bootleg (Potomac Games)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KAMIKAZP_REGIONS,
};

static BLKHOLE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "bh1", size: 0x800, crc32: 0x64998819, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "bh2", size: 0x800, crc32: 0x26F26CE4, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "bh3", size: 0x800, crc32: 0x3418BC45, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "bh4", size: 0x800, crc32: 0x735FF481, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "bh5", size: 0x800, crc32: 0x3F657BE9, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "bh6", size: 0x800, crc32: 0xA057AB35, offset: 0x2800, flags: RomFlags::NONE },
];

static BLKHOLE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "bh7", size: 0x800, crc32: 0x975BA821, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "bh8", size: 0x800, crc32: 0x03D11020, offset: 0x800, flags: RomFlags::NONE },
];

static BLKHOLE_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BLKHOLE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BLKHOLE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: BLKHOLE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BLKHOLE_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `blkhole`.
pub static BLKHOLE_DESC: RomSetDesc = RomSetDesc {
    shortname: "blkhole",
    parent: None,
    bios: None,
    description: "Black Hole",
    year: "1981",
    manufacturer: "TDS & MINTS",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BLKHOLE_REGIONS,
};

static ORBITRON_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "orbitron.5",
    size: 0x800,
    crc32: 0x20CD8BB8,
    offset: 0x2000,
    flags: RomFlags::NONE,
}];

static ORBITRON_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "orbitron.6",
        size: 0x800,
        crc32: 0x2C91B83F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "orbitron.7",
        size: 0x800,
        crc32: 0x46F4CCA4,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ORBITRON_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ORBITRON_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "orbitron.3",
        size: 0x800,
        crc32: 0x419F9C9B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "orbitron.4",
        size: 0x800,
        crc32: 0x44AD56AC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "orbitron.1",
        size: 0x800,
        crc32: 0xDA3F5168,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "orbitron.2",
        size: 0x800,
        crc32: 0xA3B813FC,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static ORBITRON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ORBITRON_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ORBITRON_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ORBITRON_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ORBITRON_REG_3_ENTRIES,
    },
];

static ORBITRON_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x600,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x200,
        dst_region: "maincpu",
        dst_offset: 0x400,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x400,
        dst_region: "maincpu",
        dst_offset: 0x200,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x600,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0xa00,
        dst_region: "maincpu",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0xc00,
        dst_region: "maincpu",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0xe00,
        dst_region: "maincpu",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x1600,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1200,
        dst_region: "maincpu",
        dst_offset: 0x1400,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1400,
        dst_region: "maincpu",
        dst_offset: 0x1200,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1600,
        dst_region: "maincpu",
        dst_offset: 0x1000,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1800,
        dst_region: "maincpu",
        dst_offset: 0x1e00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1a00,
        dst_region: "maincpu",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1c00,
        dst_region: "maincpu",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1e00,
        dst_region: "maincpu",
        dst_offset: 0x1800,
        len: 0x200,
    },
];

/// ROM set descriptor for `orbitron`.
pub static ORBITRON_DESC: RomSetDesc = RomSetDesc {
    shortname: "orbitron",
    parent: None,
    bios: None,
    description: "Orbitron",
    year: "1982",
    manufacturer: "Comsoft (Signatron USA license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ORBITRON_REGIONS,
};

static LUCTODAY_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ltprog1.bin",
        size: 0x800,
        crc32: 0x59C389B9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ltprog2.bin",
        size: 0x800,
        crc32: 0xAC3893B1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static LUCTODAY_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ltchar2.bin",
        size: 0x800,
        crc32: 0x8CD73BDC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ltchar1.bin",
        size: 0x800,
        crc32: 0xB5BA9946,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static LUCTODAY_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "74s288.ch",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static LUCTODAY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LUCTODAY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: LUCTODAY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: LUCTODAY_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `luctoday`.
pub static LUCTODAY_DESC: RomSetDesc = RomSetDesc {
    shortname: "luctoday",
    parent: None,
    bios: None,
    description: "Lucky Today",
    year: "1980",
    manufacturer: "Sigma",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LUCTODAY_REGIONS,
};

static CHEWING_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x1000, crc32: 0x7470B347, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "7l.bin",
        size: 0x800,
        crc32: 0x78EBED36,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static CHEWING_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2.bin", size: 0x800, crc32: 0x88C605F3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "3.bin",
        size: 0x800,
        crc32: 0x77AC016A,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static CHEWING_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "74s288.ch",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CHEWING_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CHEWING_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: CHEWING_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CHEWING_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `chewing`.
pub static CHEWING_DESC: RomSetDesc = RomSetDesc {
    shortname: "chewing",
    parent: Some("luctoday"),
    bios: None,
    description: "Chewing Gum",
    year: "19??",
    manufacturer: "<unknown>",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CHEWING_REGIONS,
};

static CATACOMB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "catacomb.u",
        size: 0x800,
        crc32: 0x35CC28D2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "catacomb.v",
        size: 0x800,
        crc32: 0x1D1CE133,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "catacomb.w",
        size: 0x800,
        crc32: 0x479BBDE7,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "catacomb.y",
        size: 0x800,
        crc32: 0x5E3DA534,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static CATACOMB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cat-gfx1",
        size: 0x800,
        crc32: 0xE871E65C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cat-gfx2",
        size: 0x800,
        crc32: 0xB14DAFAA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static CATACOMB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "74s288.bin",
    size: 0x20,
    crc32: 0x7E0B79CB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CATACOMB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CATACOMB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: CATACOMB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CATACOMB_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `catacomb`.
pub static CATACOMB_DESC: RomSetDesc = RomSetDesc {
    shortname: "catacomb",
    parent: None,
    bios: None,
    description: "Catacomb",
    year: "1982",
    manufacturer: "MTM Games",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CATACOMB_REGIONS,
};

static OMEGAB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "omega1.bin",
        size: 0x800,
        crc32: 0xFC2A096B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omega2.bin",
        size: 0x800,
        crc32: 0xAD100357,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omega3.bin",
        size: 0x800,
        crc32: 0xD7E3BE79,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omega4.bin",
        size: 0x800,
        crc32: 0x42068171,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omega5.bin",
        size: 0x800,
        crc32: 0xD8A93383,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omega6.bin",
        size: 0x800,
        crc32: 0x32A42F44,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static OMEGAB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "omega1h.bin",
        size: 0x800,
        crc32: 0x527FD384,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omega1k.bin",
        size: 0x800,
        crc32: 0x36DE42C6,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static OMEGAB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331-1j.86",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static OMEGAB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: OMEGAB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: OMEGAB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: OMEGAB_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `omegab`.
pub static OMEGAB_DESC: RomSetDesc = RomSetDesc {
    shortname: "omegab",
    parent: Some("theend"),
    bios: None,
    description: "Omega (bootleg?)",
    year: "19??",
    manufacturer: "bootleg?",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: OMEGAB_REGIONS,
};

static HIGHROLL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "epr66", size: 0x1000, crc32: 0x508ACE44, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "epr63",
        size: 0x1000,
        crc32: 0xB0D2EC11,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr64",
        size: 0x1000,
        crc32: 0xF70DED8F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr65",
        size: 0x1000,
        crc32: 0x727129C3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static HIGHROLL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "epra", size: 0x1000, crc32: 0x7033C767, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "eprb",
        size: 0x1000,
        crc32: 0x82CF2863,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static HIGHROLL_REG_2_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "pr50", size: 0x20, crc32: 0xC3AC9467, offset: 0x0, flags: RomFlags::NONE }];

static HIGHROLL_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "nvram",
    size: 0x400,
    crc32: 0x51FD843A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HIGHROLL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: HIGHROLL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: HIGHROLL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HIGHROLL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "nvram",
        total_size: 0x400,
        fill_byte: 0x00,
        entries: HIGHROLL_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `highroll`.
pub static HIGHROLL_DESC: RomSetDesc = RomSetDesc {
    shortname: "highroll",
    parent: None,
    bios: None,
    description: "High Roller",
    year: "1982",
    manufacturer: "bootleg?",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HIGHROLL_REGIONS,
};

static GUTTANGT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gg1-2716.rom",
        size: 0x800,
        crc32: 0x7F338D91,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg2-2758.rom",
        size: 0x800,
        crc32: 0xECDBB62B,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg3-2716.rom",
        size: 0x800,
        crc32: 0x38D71DF3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg4-2716.rom",
        size: 0x800,
        crc32: 0x7623125A,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg6-2716.rom",
        size: 0x800,
        crc32: 0x60606CD5,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg7-2516.rom",
        size: 0x800,
        crc32: 0xCE0D0A93,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg8-2716.rom",
        size: 0x800,
        crc32: 0xB8716081,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static GUTTANGT_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gg9-2732.rom",
        size: 0x1000,
        crc32: 0xBE6BF522,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "gg10-2732.rom",
        size: 0x1000,
        crc32: 0xB04C34C5,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
];

static GUTTANGT_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static GUTTANGT_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg5-2732.rom",
    size: 0x1000,
    crc32: 0x1FE33F92,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GUTTANGT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GUTTANGT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GUTTANGT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GUTTANGT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GUTTANGT_REG_3_ENTRIES,
    },
];

static GUTTANGT_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x4000,
        len: 0x800,
    },
];

/// ROM set descriptor for `guttangt`.
pub static GUTTANGT_DESC: RomSetDesc = RomSetDesc {
    shortname: "guttangt",
    parent: Some("locomotn"),
    bios: None,
    description: "Guttang Gottong (bootleg on Galaxian hardware)",
    year: "1982",
    manufacturer: "bootleg (Recreativos Franco?)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GUTTANGT_REGIONS,
};

static GUTTANGTS3_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "7h-2716.bin",
    size: 0x800,
    crc32: 0xD18B8E78,
    offset: 0x4000,
    flags: RomFlags::NONE,
}];

static GUTTANGTS3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "9a-tr1-2732.bin",
        size: 0x1000,
        crc32: 0x2003B2B2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7a-2732.bin",
        size: 0x1000,
        crc32: 0x790E09D3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static GUTTANGTS3_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "7f-6331-1.bin",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GUTTANGTS3_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "9g-tbp28l22.bin",
    size: 0x100,
    crc32: 0x1093293A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GUTTANGTS3_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pal16l8cn.11j",
    size: 0x117,
    crc32: 0xC75E94DB,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static GUTTANGTS3_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "3g-2716.bin",
        size: 0x800,
        crc32: 0x0BF9DEA8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3h-trg6-2716.bin",
        size: 0x800,
        crc32: 0x6B649460,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5h-2516.bin",
        size: 0x800,
        crc32: 0x716FE0E8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6h-trg8-2716.bin",
        size: 0x800,
        crc32: 0xF65EDAD1,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8g-trg9-2716.bin",
        size: 0x800,
        crc32: 0x1EE689B8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7g-2716.bin",
        size: 0x800,
        crc32: 0xAA62BA8C,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6g-2516.bin",
        size: 0x800,
        crc32: 0x6F053E71,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5g-2516.bin",
        size: 0x800,
        crc32: 0x1F9DD8FB,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static GUTTANGTS3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GUTTANGTS3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GUTTANGTS3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GUTTANGTS3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "extra_prom",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: GUTTANGTS3_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x117,
        fill_byte: 0x00,
        entries: GUTTANGTS3_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GUTTANGTS3_REG_5_ENTRIES,
    },
];

static GUTTANGTS3_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x200,
        dst_region: "maincpu",
        dst_offset: 0x2200,
        len: 0x600,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0xa00,
        dst_region: "maincpu",
        dst_offset: 0x2a00,
        len: 0x600,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x1000,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1200,
        dst_region: "maincpu",
        dst_offset: 0x3200,
        len: 0x600,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1800,
        dst_region: "maincpu",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1a00,
        dst_region: "maincpu",
        dst_offset: 0x3a00,
        len: 0x600,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2200,
        dst_region: "maincpu",
        dst_offset: 0x200,
        len: 0x600,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2800,
        dst_region: "maincpu",
        dst_offset: 0x2800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2a00,
        dst_region: "maincpu",
        dst_offset: 0xa00,
        len: 0x600,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3000,
        dst_region: "maincpu",
        dst_offset: 0x3000,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3200,
        dst_region: "maincpu",
        dst_offset: 0x1200,
        len: 0x600,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3800,
        dst_region: "maincpu",
        dst_offset: 0x3800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3a00,
        dst_region: "maincpu",
        dst_offset: 0x1a00,
        len: 0x600,
    },
];

/// ROM set descriptor for `guttangts3`.
pub static GUTTANGTS3_DESC: RomSetDesc = RomSetDesc {
    shortname: "guttangts3",
    parent: Some("locomotn"),
    bios: None,
    description: "Guttang Gottong (Sede 3 bootleg on Galaxian hardware)",
    year: "1982",
    manufacturer: "bootleg (Sede 3)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GUTTANGTS3_REGIONS,
};

static BMXSTUNTS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b-mx.1",
        size: 0x800,
        crc32: 0xCF3061F1,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "b-mx.2",
        size: 0x800,
        crc32: 0xF145E09D,
        offset: 0x800,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "b-mx.3",
        size: 0x800,
        crc32: 0xEA415C49,
        offset: 0x1000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "b-mx.4",
        size: 0x800,
        crc32: 0x62BDD971,
        offset: 0x1800,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "b-mx.5",
        size: 0x800,
        crc32: 0x9FA3D4E3,
        offset: 0x2000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "b-mx.6",
        size: 0x800,
        crc32: 0xBA9B1A69,
        offset: 0x2800,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "b-mx.7",
        size: 0x800,
        crc32: 0xFA34441A,
        offset: 0x3000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "b-mx.8",
        size: 0x800,
        crc32: 0x8BC26D4D,
        offset: 0x3800,
        flags: RomFlags::SWAP_16,
    },
];

static BMXSTUNTS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bmxh.1h",
        size: 0x1000,
        crc32: 0xB6D28B39,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bmxl.1l",
        size: 0x1000,
        crc32: 0xD221F0AA,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
];

static BMXSTUNTS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bmx6331.6l",
    size: 0x20,
    crc32: 0xCE3E9306,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BMXSTUNTS_REG_3_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "6331", size: 0x20, crc32: 0x13A9BC62, offset: 0x0, flags: RomFlags::NONE }];

static BMXSTUNTS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: BMXSTUNTS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BMXSTUNTS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BMXSTUNTS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "epoxy_block_prom",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BMXSTUNTS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `bmxstunts`.
pub static BMXSTUNTS_DESC: RomSetDesc = RomSetDesc {
    shortname: "bmxstunts",
    parent: None,
    bios: None,
    description: "BMX Stunts",
    year: "1985",
    manufacturer: "Jetsoft",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BMXSTUNTS_REGIONS,
};

static VICTORYC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.1", size: 0x800, crc32: 0x8A590687, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2.2", size: 0x800, crc32: 0x575AC583, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "3.3", size: 0x800, crc32: 0xCBE67CFB, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "4.4", size: 0x800, crc32: 0x025B6626, offset: 0x1800, flags: RomFlags::NONE },
];

static VICTORYC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "df.1k", size: 0x800, crc32: 0x15E98C93, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "a4.1h",
        size: 0x800,
        crc32: 0xCD35A7E2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static VICTORYC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.6l",
    size: 0x20,
    crc32: 0x25329E5A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static VICTORYC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0xFF,
        entries: VICTORYC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: VICTORYC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: VICTORYC_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `victoryc`.
pub static VICTORYC_DESC: RomSetDesc = RomSetDesc {
    shortname: "victoryc",
    parent: None,
    bios: None,
    description: "Victory (Comsoft)",
    year: "1982",
    manufacturer: "Comsoft",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VICTORYC_REGIONS,
};

static VICTORYCB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "v1.bin", size: 0x800, crc32: 0xDE985696, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "v2.bin",
        size: 0x800,
        crc32: 0x59042C1E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "v3.bin",
        size: 0x800,
        crc32: 0xCA3A6965,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "v4.bin",
        size: 0x800,
        crc32: 0x16B47FAD,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "v5.bin",
        size: 0x800,
        crc32: 0xF60BE3BE,
        offset: 0x2000,
        flags: RomFlags::BAD_DUMP,
    },
];

static VICTORYCB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "v6.bin", size: 0x800, crc32: 0x15E98C93, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "v7.bin",
        size: 0x800,
        crc32: 0xCD35A7E2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static VICTORYCB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.6l",
    size: 0x20,
    crc32: 0x25329E5A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static VICTORYCB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0xFF,
        entries: VICTORYCB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: VICTORYCB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: VICTORYCB_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `victorycb`.
pub static VICTORYCB_DESC: RomSetDesc = RomSetDesc {
    shortname: "victorycb",
    parent: Some("victoryc"),
    bios: None,
    description: "Victory (Comsoft) (bootleg)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VICTORYCB_REGIONS,
};

static WAROFBUG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "warofbug.u",
        size: 0x800,
        crc32: 0xB8DFB7E3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "warofbug.v",
        size: 0x800,
        crc32: 0xFD8854E0,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "warofbug.w",
        size: 0x800,
        crc32: 0x4495AA14,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "warofbug.y",
        size: 0x800,
        crc32: 0xC14A541F,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "warofbug.z",
        size: 0x800,
        crc32: 0xC167FE55,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static WAROFBUG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "warofbug.1k",
        size: 0x800,
        crc32: 0x8100FA85,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "warofbug.1j",
        size: 0x800,
        crc32: 0xD1220AE9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static WAROFBUG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "warofbug.clr",
    size: 0x20,
    crc32: 0x8688E64B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WAROFBUG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: WAROFBUG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: WAROFBUG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: WAROFBUG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `warofbug`.
pub static WAROFBUG_DESC: RomSetDesc = RomSetDesc {
    shortname: "warofbug",
    parent: None,
    bios: None,
    description: "War of the Bugs or Monsterous Manouvers in a Mushroom Maze",
    year: "1981",
    manufacturer: "Armenia / Food and Fun Corp",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WAROFBUG_REGIONS,
};

static WAROFBUGG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "wotbg-u-1.bin",
        size: 0x800,
        crc32: 0xF43FF0A8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wotbg-v-2.bin",
        size: 0x800,
        crc32: 0xEB7A028B,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wotbg-w-3.bin",
        size: 0x800,
        crc32: 0x693E0E50,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wotbg-y-4.bin",
        size: 0x800,
        crc32: 0x885D4982,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wotbg-z-5.bin",
        size: 0x800,
        crc32: 0x60041EF2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static WAROFBUGG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "warofbug.1k",
        size: 0x800,
        crc32: 0x8100FA85,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "warofbug.1j",
        size: 0x800,
        crc32: 0xD1220AE9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static WAROFBUGG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "warofbug.clr",
    size: 0x20,
    crc32: 0x8688E64B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WAROFBUGG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: WAROFBUGG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: WAROFBUGG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: WAROFBUGG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `warofbugg`.
pub static WAROFBUGG_DESC: RomSetDesc = RomSetDesc {
    shortname: "warofbugg",
    parent: Some("warofbug"),
    bios: None,
    description: "War of the Bugs or Monsterous Manouvers in a Mushroom Maze (German)",
    year: "1981",
    manufacturer: "Armenia",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WAROFBUGG_REGIONS,
};

static WAROFBUGU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "wb-prog-1.7d",
        size: 0x800,
        crc32: 0xB8DFB7E3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wb-prog-2.7e",
        size: 0x800,
        crc32: 0xFD8854E0,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wb-prog-3.7j",
        size: 0x800,
        crc32: 0x4495AA14,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wb-prog-4.7n",
        size: 0x800,
        crc32: 0xE4BD257C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wb-prog-5.7p",
        size: 0x800,
        crc32: 0x71257BB4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static WAROFBUGU_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "warofbug.1k",
        size: 0x800,
        crc32: 0x8100FA85,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "warofbug.1j",
        size: 0x800,
        crc32: 0xD1220AE9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static WAROFBUGU_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "warofbug.clr",
    size: 0x20,
    crc32: 0x8688E64B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WAROFBUGU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: WAROFBUGU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: WAROFBUGU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: WAROFBUGU_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `warofbugu`.
pub static WAROFBUGU_DESC: RomSetDesc = RomSetDesc {
    shortname: "warofbugu",
    parent: Some("warofbug"),
    bios: None,
    description: "War of the Bugs or Monsterous Manouvers in a Mushroom Maze (US)",
    year: "1981",
    manufacturer: "Armenia / Super Video Games",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WAROFBUGU_REGIONS,
};

static SPACTRAI_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1cen.bin",
        size: 0x1000,
        crc32: 0xFABC7FD8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2cen.bin",
        size: 0x1000,
        crc32: 0x44DDACFA,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3cen.bin",
        size: 0x1000,
        crc32: 0x822749CB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4cen.bin",
        size: 0x1000,
        crc32: 0xF9DDA0ED,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5cen.bin",
        size: 0x1000,
        crc32: 0xB8C76675,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static SPACTRAI_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6cen.bin",
        size: 0x800,
        crc32: 0xA59A9F3F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7cen.bin",
        size: 0x800,
        crc32: 0x9B75B40A,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SPACTRAI_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "stk.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SPACTRAI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SPACTRAI_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SPACTRAI_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SPACTRAI_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `spactrai`.
pub static SPACTRAI_DESC: RomSetDesc = RomSetDesc {
    shortname: "spactrai",
    parent: Some("warofbug"),
    bios: None,
    description: "Space Train",
    year: "1981",
    manufacturer: "Celv",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPACTRAI_REGIONS,
};

static ROCKTCNVY_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "center_1.bin",
        size: 0x1000,
        crc32: 0xFBEFAE0A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "center_2.bin",
        size: 0x1000,
        crc32: 0x311A47CB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "center_3.bin",
        size: 0x1000,
        crc32: 0x822749CB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "center_4.bin",
        size: 0x1000,
        crc32: 0xF9DDA0ED,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "center_5.bin",
        size: 0x1000,
        crc32: 0xC986FF34,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static ROCKTCNVY_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "center_c1.9a",
        size: 0x800,
        crc32: 0xA59A9F3F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "center_c2.7a",
        size: 0x800,
        crc32: 0x9B75B40A,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ROCKTCNVY_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.7f",
    size: 0x20,
    crc32: 0x25C79518,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROCKTCNVY_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tbp28l22n.1",
        size: 0x100,
        crc32: 0x25E282FB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tbp28l22n.2",
        size: 0x100,
        crc32: 0xC4923F41,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
];

static ROCKTCNVY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROCKTCNVY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ROCKTCNVY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ROCKTCNVY_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms2",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: ROCKTCNVY_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `rocktcnvy`.
pub static ROCKTCNVY_DESC: RomSetDesc = RomSetDesc {
    shortname: "rocktcnvy",
    parent: Some("warofbug"),
    bios: None,
    description: "Rocket Convoy",
    year: "1981",
    manufacturer: "Radar",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ROCKTCNVY_REGIONS,
};

static REDUFO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "redufo.1",
        size: 0x800,
        crc32: 0x6A3B873C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redufo.2",
        size: 0x800,
        crc32: 0x202EDA3B,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redufo.3",
        size: 0x800,
        crc32: 0xBF7030E8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redufo.4",
        size: 0x800,
        crc32: 0x8C1C2EF9,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redufo.5",
        size: 0x800,
        crc32: 0xEF965B24,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redufo.6",
        size: 0x800,
        crc32: 0x58B3E39B,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redufo.7",
        size: 0x800,
        crc32: 0xFD07D811,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static REDUFO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "redufo.8",
        size: 0x800,
        crc32: 0xB34C7CB4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redufo.9",
        size: 0x800,
        crc32: 0x50A2D447,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static REDUFO_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "tbp18s030n.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static REDUFO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: REDUFO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: REDUFO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: REDUFO_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `redufo`.
pub static REDUFO_DESC: RomSetDesc = RomSetDesc {
    shortname: "redufo",
    parent: None,
    bios: None,
    description: "Defend the Terra Attack on the Red UFO",
    year: "1981",
    manufacturer: "Artic",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REDUFO_REGIONS,
};

static REDUFOB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ru1a", size: 0x800, crc32: 0x5A8E4F37, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "ru2a", size: 0x800, crc32: 0xC624F52D, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "ru3a",
        size: 0x800,
        crc32: 0xE1030D1C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ru4a",
        size: 0x800,
        crc32: 0x7692069E,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ru5a",
        size: 0x800,
        crc32: 0xCB648FF3,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ru6a",
        size: 0x800,
        crc32: 0xE1A9F58E,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static REDUFOB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ruhja", size: 0x800, crc32: 0x8A422B0D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "rukla",
        size: 0x800,
        crc32: 0x1EB84CB1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static REDUFOB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static REDUFOB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: REDUFOB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: REDUFOB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: REDUFOB_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `redufob`.
pub static REDUFOB_DESC: RomSetDesc = RomSetDesc {
    shortname: "redufob",
    parent: Some("redufo"),
    bios: None,
    description: "Defend the Terra Attack on the Red UFO (bootleg, set 1)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REDUFOB_REGIONS,
};

static REDUFOB2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5049.7f",
        size: 0x800,
        crc32: 0xAD9930D3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5049.7h",
        size: 0x800,
        crc32: 0x9AD86F24,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5049.7k",
        size: 0x800,
        crc32: 0xE1030D1C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5049.7m",
        size: 0x800,
        crc32: 0x75DB0AEA,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5049.5",
        size: 0x800,
        crc32: 0xF1E46275,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5049.6",
        size: 0x800,
        crc32: 0xE1A9F58E,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static REDUFOB2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5049.1h",
        size: 0x800,
        crc32: 0x8A422B0D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5049.1k",
        size: 0x800,
        crc32: 0x1EB84CB1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static REDUFOB2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "5049.6l",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static REDUFOB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: REDUFOB2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: REDUFOB2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: REDUFOB2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `redufob2`.
pub static REDUFOB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "redufob2",
    parent: Some("redufo"),
    bios: None,
    description: "Defend the Terra Attack on the Red UFO (bootleg, set 2)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REDUFOB2_REGIONS,
};

static REDUFOB3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.rom1", size: 0x800, crc32: 0xAD9930D3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.rom2",
        size: 0x800,
        crc32: 0x65D1792D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.rom3",
        size: 0x800,
        crc32: 0xE1030D1C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.rom4",
        size: 0x800,
        crc32: 0xD801B80D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.rom5",
        size: 0x800,
        crc32: 0xF1E46275,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.rom6",
        size: 0x800,
        crc32: 0x98513F8A,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.rom7",
        size: 0x800,
        crc32: 0xFD07D811,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static REDUFOB3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "gfx.1h", size: 0x800, crc32: 0x8A422B0D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "gfx.1k",
        size: 0x800,
        crc32: 0x1EB84CB1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static REDUFOB3_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6l",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static REDUFOB3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: REDUFOB3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: REDUFOB3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: REDUFOB3_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `redufob3`.
pub static REDUFOB3_DESC: RomSetDesc = RomSetDesc {
    shortname: "redufob3",
    parent: Some("redufo"),
    bios: None,
    description: "Defend the Terra Attack on the Red UFO (bootleg, set 3)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REDUFOB3_REGIONS,
};

static EXODUS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "exodus1.bin",
        size: 0x800,
        crc32: 0x5DFE65E1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "exodus2.bin",
        size: 0x800,
        crc32: 0x6559222F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "exodus3.bin",
        size: 0x800,
        crc32: 0xBF7030E8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "exodus4.bin",
        size: 0x800,
        crc32: 0x3607909E,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "exodus9.bin",
        size: 0x800,
        crc32: 0x994A90C4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "exodus10.bin",
        size: 0x800,
        crc32: 0xFBD11187,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "exodus11.bin",
        size: 0x800,
        crc32: 0xFD07D811,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static EXODUS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "exodus5.bin",
        size: 0x800,
        crc32: 0xB34C7CB4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "exodus6.bin",
        size: 0x800,
        crc32: 0x50A2D447,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static EXODUS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EXODUS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: EXODUS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: EXODUS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: EXODUS_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `exodus`.
pub static EXODUS_DESC: RomSetDesc = RomSetDesc {
    shortname: "exodus",
    parent: Some("redufo"),
    bios: None,
    description: "Exodus (bootleg?)",
    year: "19??",
    manufacturer: "bootleg? (Subelectro)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EXODUS_REGIONS,
};

static TDPGAL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x800, crc32: 0x7BE819FE, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x800,
        crc32: 0x70C83A5E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x800,
        crc32: 0x475EB5A0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x800,
        crc32: 0x20A71943,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x800,
        crc32: 0x72C4F2DC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x800,
        crc32: 0xFA4E2BE4,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static TDPGAL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "8.bin", size: 0x800, crc32: 0xD701B1D4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "7.bin",
        size: 0x800,
        crc32: 0x3113BCFD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static TDPGAL_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bprom.bin",
    size: 0x20,
    crc32: 0x2B4CF53F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TDPGAL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TDPGAL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TDPGAL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TDPGAL_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `tdpgal`.
pub static TDPGAL_DESC: RomSetDesc = RomSetDesc {
    shortname: "tdpgal",
    parent: None,
    bios: None,
    description: "Triple Draw Poker (Design Labs / Thomas Automatics)",
    year: "1983",
    manufacturer: "Design Labs / Thomas Automatics",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TDPGAL_REGIONS,
};

static TDPGALA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "g8", size: 0x800, crc32: 0x7BE819FE, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "f8", size: 0x800, crc32: 0xD6641A10, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "e8", size: 0x800, crc32: 0xE6C85DCA, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "d8", size: 0x800, crc32: 0xA7DFCFE7, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "c8", size: 0x1000, crc32: 0x01484C16, offset: 0x2000, flags: RomFlags::NONE },
];

static TDPGALA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "j1", size: 0x800, crc32: 0x39EEC13F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "k1", size: 0x800, crc32: 0x3113BCFD, offset: 0x800, flags: RomFlags::NONE },
];

static TDPGALA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "74s472.gg",
    size: 0x20,
    crc32: 0x2B4CF53F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TDPGALA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TDPGALA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TDPGALA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TDPGALA_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `tdpgala`.
pub static TDPGALA_DESC: RomSetDesc = RomSetDesc {
    shortname: "tdpgala",
    parent: Some("tdpgal"),
    bios: None,
    description: "Triple Draw Poker (Video Village)",
    year: "1984",
    manufacturer: "Video Village",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TDPGALA_REGIONS,
};

static SPACIAN2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "an1.7k", size: 0x800, crc32: 0xE8F3AA67, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "an2.7j",
        size: 0x800,
        crc32: 0xF58283E3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "an3.7h",
        size: 0x800,
        crc32: 0xDDEABDAE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "an4.7f",
        size: 0x800,
        crc32: 0x232DD045,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "an5.7l",
        size: 0x800,
        crc32: 0xE80FEC29,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static SPACIAN2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "an-2g.1k",
        size: 0x800,
        crc32: 0xB4784FAC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "an-1g.1h",
        size: 0x800,
        crc32: 0xA32B7270,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SPACIAN2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SPACIAN2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SPACIAN2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SPACIAN2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SPACIAN2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `spacian2`.
pub static SPACIAN2_DESC: RomSetDesc = RomSetDesc {
    shortname: "spacian2",
    parent: Some("galaxian"),
    bios: None,
    description: "T.T Spacian Part-2",
    year: "1979",
    manufacturer: "Namco / Taito",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPACIAN2_REGIONS,
};

static AZURIAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "pgm.1", size: 0x1000, crc32: 0x17A0FCA7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "pgm.2",
        size: 0x1000,
        crc32: 0x14659848,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm.3",
        size: 0x1000,
        crc32: 0x8F60FB97,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static AZURIAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "gfx.1", size: 0x800, crc32: 0xF5AFB803, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "gfx.2",
        size: 0x800,
        crc32: 0xAE96E5D1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static AZURIAN_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AZURIAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AZURIAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: AZURIAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AZURIAN_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `azurian`.
pub static AZURIAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "azurian",
    parent: None,
    bios: None,
    description: "Azurian Attack",
    year: "1982",
    manufacturer: "Rait Electronics Ltd",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AZURIAN_REGIONS,
};

static PISCES_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p1.bin", size: 0x800, crc32: 0x40C5B0E4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p2.bin",
        size: 0x800,
        crc32: 0x055F9762,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p3.bin",
        size: 0x800,
        crc32: 0x3073DD04,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p4.bin",
        size: 0x800,
        crc32: 0x44AAF525,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p5.bin",
        size: 0x800,
        crc32: 0xFADE512B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p6.bin",
        size: 0x800,
        crc32: 0x5AB2822F,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static PISCES_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g09.bin",
        size: 0x800,
        crc32: 0x9503A23A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g11.bin",
        size: 0x800,
        crc32: 0x0ADFC3FE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g10.bin",
        size: 0x800,
        crc32: 0x3E61F849,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g12.bin",
        size: 0x800,
        crc32: 0x7130E9EB,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PISCES_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colour.bin",
    size: 0x20,
    crc32: 0x57A45057,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PISCES_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PISCES_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PISCES_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PISCES_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `pisces`.
pub static PISCES_DESC: RomSetDesc = RomSetDesc {
    shortname: "pisces",
    parent: None,
    bios: None,
    description: "Pisces",
    year: "19??",
    manufacturer: "Subelectro",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PISCES_REGIONS,
};

static PISCESB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pisces.a1",
        size: 0x800,
        crc32: 0x856B8E1F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p2.bin",
        size: 0x800,
        crc32: 0x055F9762,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pisces.b2",
        size: 0x800,
        crc32: 0x5540F2E4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p4.bin",
        size: 0x800,
        crc32: 0x44AAF525,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p5.bin",
        size: 0x800,
        crc32: 0xFADE512B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p6.bin",
        size: 0x800,
        crc32: 0x5AB2822F,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static PISCESB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g09.bin",
        size: 0x800,
        crc32: 0x9503A23A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g11.bin",
        size: 0x800,
        crc32: 0x0ADFC3FE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g10.bin",
        size: 0x800,
        crc32: 0x3E61F849,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g12.bin",
        size: 0x800,
        crc32: 0x7130E9EB,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PISCESB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colour.bin",
    size: 0x20,
    crc32: 0x57A45057,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PISCESB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PISCESB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PISCESB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PISCESB_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `piscesb`.
pub static PISCESB_DESC: RomSetDesc = RomSetDesc {
    shortname: "piscesb",
    parent: Some("pisces"),
    bios: None,
    description: "Pisces (bootleg)",
    year: "19??",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PISCESB_REGIONS,
};

static OMNI_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "omni1.7f",
        size: 0x1000,
        crc32: 0xA9B7ACC6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omni2.7j",
        size: 0x1000,
        crc32: 0x6ADE29B7,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omni3.7f",
        size: 0x1000,
        crc32: 0x9E37BB24,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static OMNI_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "omni5b.l1",
        size: 0x800,
        crc32: 0x9503A23A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omni6c.j22",
        size: 0x800,
        crc32: 0x0ADFC3FE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omni4a.j1",
        size: 0x800,
        crc32: 0x3E61F849,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omni7d.l2",
        size: 0x800,
        crc32: 0x7130E9EB,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static OMNI_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colour.bin",
    size: 0x20,
    crc32: 0x57A45057,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static OMNI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: OMNI_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: OMNI_REG_1_ENTRIES,
    },
    RomRegionDesc { name: "proms", total_size: 0x20, fill_byte: 0x00, entries: OMNI_REG_2_ENTRIES },
];

/// ROM set descriptor for `omni`.
pub static OMNI_DESC: RomSetDesc = RomSetDesc {
    shortname: "omni",
    parent: Some("pisces"),
    bios: None,
    description: "Omni",
    year: "19??",
    manufacturer: "bootleg (Videa System)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: OMNI_REGIONS,
};

static SUPERSHP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ss_1.bin",
        size: 0x1000,
        crc32: 0x55BD4E46,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ss_2.bin",
        size: 0x1000,
        crc32: 0x1E08CBA8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ss_3.bin",
        size: 0x1000,
        crc32: 0xBAB514FA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static SUPERSHP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ss_j.j1",
        size: 0x1000,
        crc32: 0x2DBA9E0E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ss_k.k1",
        size: 0x1000,
        crc32: 0xCDC5AA26,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SUPERSHP_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colour.bin",
    size: 0x20,
    crc32: 0x57A45057,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static SUPERSHP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SUPERSHP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SUPERSHP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SUPERSHP_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `supershp`.
pub static SUPERSHP_DESC: RomSetDesc = RomSetDesc {
    shortname: "supershp",
    parent: Some("pisces"),
    bios: None,
    description: "Super Ship",
    year: "19??",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SUPERSHP_REGIONS,
};

static UNIWARS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "f07_1a.bin",
        size: 0x800,
        crc32: 0xD975AF10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h07_2a.bin",
        size: 0x800,
        crc32: 0xB2ED14C3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k07_3a.bin",
        size: 0x800,
        crc32: 0x945F4160,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m07_4a.bin",
        size: 0x800,
        crc32: 0xDDC80BC5,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d08p_5a.bin",
        size: 0x800,
        crc32: 0x62354351,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "gg6", size: 0x800, crc32: 0x270A3F4D, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry {
        name: "m08p_7a.bin",
        size: 0x800,
        crc32: 0xC9245346,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n08p_8a.bin",
        size: 0x800,
        crc32: 0x797D45C7,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static UNIWARS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "egg10", size: 0x800, crc32: 0x012941E0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "h01_2.bin",
        size: 0x800,
        crc32: 0xC26132AF,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "egg9",
        size: 0x800,
        crc32: 0xFC8B58FD,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k01_2.bin",
        size: 0x800,
        crc32: 0xDCC2B33B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static UNIWARS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "uniwars.clr",
    size: 0x20,
    crc32: 0x25C79518,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static UNIWARS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: UNIWARS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: UNIWARS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: UNIWARS_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `uniwars`.
pub static UNIWARS_DESC: RomSetDesc = RomSetDesc {
    shortname: "uniwars",
    parent: None,
    bios: None,
    description: "UniWar S",
    year: "1980",
    manufacturer: "Irem",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: UNIWARS_REGIONS,
};

static UNIWARSA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "u1", size: 0x800, crc32: 0xD975AF10, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "u2", size: 0x800, crc32: 0xB2ED14C3, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "u3", size: 0x800, crc32: 0x945F4160, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "u4", size: 0x800, crc32: 0xDDC80BC5, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "u5", size: 0x800, crc32: 0xA0847FE4, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "u6", size: 0x800, crc32: 0x270A3F4D, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "u7", size: 0x800, crc32: 0xC9245346, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "u8", size: 0x800, crc32: 0x5760B65C, offset: 0x3800, flags: RomFlags::NONE },
];

static UNIWARSA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "u10", size: 0x800, crc32: 0x012941E0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "u12", size: 0x800, crc32: 0xC26132AF, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "u9", size: 0x800, crc32: 0xFC8B58FD, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "u11", size: 0x800, crc32: 0xDCC2B33B, offset: 0x1800, flags: RomFlags::NONE },
];

static UNIWARSA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "kareteco.clr",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static UNIWARSA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: UNIWARSA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: UNIWARSA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: UNIWARSA_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `uniwarsa`.
pub static UNIWARSA_DESC: RomSetDesc = RomSetDesc {
    shortname: "uniwarsa",
    parent: Some("uniwars"),
    bios: None,
    description: "UniWar S (bootleg)",
    year: "1980",
    manufacturer: "bootleg (Karateco)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: UNIWARSA_REGIONS,
};

static MLTIWARS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "g1.bin", size: 0x800, crc32: 0xD975AF10, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "g2.bin",
        size: 0x800,
        crc32: 0xB2ED14C3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g3.bin",
        size: 0x800,
        crc32: 0x945F4160,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g4.bin",
        size: 0x800,
        crc32: 0xEF28EC00,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g5.bin",
        size: 0x800,
        crc32: 0x855AB0DD,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g6.bin",
        size: 0x800,
        crc32: 0xD915A389,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g7.bin",
        size: 0x800,
        crc32: 0xC9245346,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g8.bin",
        size: 0x800,
        crc32: 0x797D45C7,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MLTIWARS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g14.bin",
        size: 0x1000,
        crc32: 0x227F9E8E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g15.bin",
        size: 0x1000,
        crc32: 0x3F8B6A24,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MLTIWARS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MLTIWARS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MLTIWARS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MLTIWARS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MLTIWARS_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mltiwars`.
pub static MLTIWARS_DESC: RomSetDesc = RomSetDesc {
    shortname: "mltiwars",
    parent: Some("uniwars"),
    bios: None,
    description: "Multi Wars (bootleg of UniWar S)",
    year: "1980",
    manufacturer: "bootleg (Gayton Games)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MLTIWARS_REGIONS,
};

static GTEIKOKU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "f07_1a.bin",
        size: 0x800,
        crc32: 0xD975AF10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h07_2a.bin",
        size: 0x800,
        crc32: 0xB2ED14C3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k07_3a.bin",
        size: 0x800,
        crc32: 0x945F4160,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m07_4a.bin",
        size: 0x800,
        crc32: 0xDDC80BC5,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d08p_5a.bin",
        size: 0x800,
        crc32: 0x62354351,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e08p_6a.bin",
        size: 0x800,
        crc32: 0xD915A389,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m08p_7a.bin",
        size: 0x800,
        crc32: 0xC9245346,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n08p_8a.bin",
        size: 0x800,
        crc32: 0x797D45C7,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static GTEIKOKU_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "h01_1.bin",
        size: 0x800,
        crc32: 0x8313C959,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h01_2.bin",
        size: 0x800,
        crc32: 0xC26132AF,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k01_1.bin",
        size: 0x800,
        crc32: 0xC9D4537E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k01_2.bin",
        size: 0x800,
        crc32: 0xDCC2B33B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static GTEIKOKU_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GTEIKOKU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GTEIKOKU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GTEIKOKU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GTEIKOKU_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `gteikoku`.
pub static GTEIKOKU_DESC: RomSetDesc = RomSetDesc {
    shortname: "gteikoku",
    parent: Some("uniwars"),
    bios: None,
    description: "Gingateikoku no Gyakushu",
    year: "1980",
    manufacturer: "Irem",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GTEIKOKU_REGIONS,
};

static GTEIKOKUB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x800, crc32: 0xBF00252F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x800,
        crc32: 0xF712B7D5,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k07_3a.bin",
        size: 0x800,
        crc32: 0x945F4160,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x800,
        crc32: 0x808A39A8,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x800,
        crc32: 0x36FE6E67,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x800,
        crc32: 0xC5EA67E8,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m08p_7a.bin",
        size: 0x800,
        crc32: 0xC9245346,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x800,
        crc32: 0x28DF3229,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static GTEIKOKUB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "h01_1.bin",
        size: 0x800,
        crc32: 0x8313C959,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h01_2.bin",
        size: 0x800,
        crc32: 0xC26132AF,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k01_1.bin",
        size: 0x800,
        crc32: 0xC9D4537E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k01_2.bin",
        size: 0x800,
        crc32: 0xDCC2B33B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static GTEIKOKUB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GTEIKOKUB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GTEIKOKUB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GTEIKOKUB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GTEIKOKUB_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `gteikokub`.
pub static GTEIKOKUB_DESC: RomSetDesc = RomSetDesc {
    shortname: "gteikokub",
    parent: Some("uniwars"),
    bios: None,
    description: "Gingateikoku no Gyakushu (bootleg set 1)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GTEIKOKUB_REGIONS,
};

static GTEIKOKUB2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "94gnog.bin",
        size: 0x800,
        crc32: 0x67EC3235,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "92gnog.bin",
        size: 0x800,
        crc32: 0x813C41F2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k07_3a.bin",
        size: 0x800,
        crc32: 0x945F4160,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1gnog.bin",
        size: 0x800,
        crc32: 0x49FF9658,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x800,
        crc32: 0x36FE6E67,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e08p_6a.bin",
        size: 0x800,
        crc32: 0xD915A389,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m08p_7a.bin",
        size: 0x800,
        crc32: 0xC9245346,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "98gnog.bin",
        size: 0x800,
        crc32: 0xE9D4AD3C,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static GTEIKOKUB2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "h01_1.bin",
        size: 0x800,
        crc32: 0x8313C959,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h01_2.bin",
        size: 0x800,
        crc32: 0xC26132AF,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k01_1.bin",
        size: 0x800,
        crc32: 0xC9D4537E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k01_2.bin",
        size: 0x800,
        crc32: 0xDCC2B33B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static GTEIKOKUB2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GTEIKOKUB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GTEIKOKUB2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GTEIKOKUB2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GTEIKOKUB2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `gteikokub2`.
pub static GTEIKOKUB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "gteikokub2",
    parent: Some("uniwars"),
    bios: None,
    description: "Gingateikoku no Gyakushu (bootleg set 2)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GTEIKOKUB2_REGIONS,
};

static GTEIKOKUB3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "g1.a3", size: 0x800, crc32: 0xD975AF10, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "g0.a2",
        size: 0x800,
        crc32: 0x378ABA50,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "xx.a1",
        size: 0x800,
        crc32: 0x945F4160,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g2.a4",
        size: 0x800,
        crc32: 0xDDC80BC5,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g5.b1",
        size: 0x800,
        crc32: 0x62354351,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g6.b2",
        size: 0x800,
        crc32: 0xD915A389,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g7.b3",
        size: 0x800,
        crc32: 0xC9245346,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "xx.b4",
        size: 0x800,
        crc32: 0x797D45C7,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static GTEIKOKUB3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "g10.2", size: 0x800, crc32: 0x8313C959, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "g12.4",
        size: 0x800,
        crc32: 0xC26132AF,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g9.1",
        size: 0x800,
        crc32: 0xC9D4537E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g11.3",
        size: 0x800,
        crc32: 0xDCC2B33B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static GTEIKOKUB3_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colprom.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GTEIKOKUB3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GTEIKOKUB3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GTEIKOKUB3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GTEIKOKUB3_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `gteikokub3`.
pub static GTEIKOKUB3_DESC: RomSetDesc = RomSetDesc {
    shortname: "gteikokub3",
    parent: Some("uniwars"),
    bios: None,
    description: "Gingateikoku no Gyakushu (bootleg set 3)",
    year: "1980",
    manufacturer: "bootleg (Honly)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GTEIKOKUB3_REGIONS,
};

static SPACBATT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "sb1", size: 0x800, crc32: 0xD975AF10, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "sb2", size: 0x800, crc32: 0xB2ED14C3, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "sb3", size: 0x800, crc32: 0x945F4160, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "sb4", size: 0x800, crc32: 0x8229835C, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "sb5", size: 0x800, crc32: 0xF51EF930, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "sb6", size: 0x800, crc32: 0xD915A389, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "sb7", size: 0x800, crc32: 0xC9245346, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "sb8", size: 0x800, crc32: 0xE59FF1AE, offset: 0x3800, flags: RomFlags::NONE },
];

static SPACBATT_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "sb12", size: 0x800, crc32: 0x8313C959, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "sb14", size: 0x800, crc32: 0xC26132AF, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "sb11",
        size: 0x800,
        crc32: 0xC9D4537E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sb13",
        size: 0x800,
        crc32: 0x92454380,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static SPACBATT_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SPACBATT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SPACBATT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SPACBATT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SPACBATT_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `spacbatt`.
pub static SPACBATT_DESC: RomSetDesc = RomSetDesc {
    shortname: "spacbatt",
    parent: Some("uniwars"),
    bios: None,
    description: "Space Battle (bootleg set 1)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPACBATT_REGIONS,
};

static SPACBAT2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "sb1", size: 0x800, crc32: 0xD975AF10, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "sb2", size: 0x800, crc32: 0xB2ED14C3, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "sb.3",
        size: 0x800,
        crc32: 0xC25CE4C1,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "sb4", size: 0x800, crc32: 0x8229835C, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "sb5", size: 0x800, crc32: 0xF51EF930, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "sb6", size: 0x800, crc32: 0xD915A389, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "sb7", size: 0x800, crc32: 0xC9245346, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "sb8", size: 0x800, crc32: 0xE59FF1AE, offset: 0x3800, flags: RomFlags::NONE },
];

static SPACBAT2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "sb12", size: 0x800, crc32: 0x8313C959, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "sb14", size: 0x800, crc32: 0xC26132AF, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "sb11",
        size: 0x800,
        crc32: 0xC9D4537E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k01_2.bin",
        size: 0x800,
        crc32: 0xDCC2B33B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static SPACBAT2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SPACBAT2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SPACBAT2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SPACBAT2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SPACBAT2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `spacbat2`.
pub static SPACBAT2_DESC: RomSetDesc = RomSetDesc {
    shortname: "spacbat2",
    parent: Some("uniwars"),
    bios: None,
    description: "Space Battle (bootleg set 2)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPACBAT2_REGIONS,
};

static SPACEMPR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "uw01", size: 0x800, crc32: 0x7C64FB92, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "uw02", size: 0x800, crc32: 0xB2ED14C3, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "uw03",
        size: 0x800,
        crc32: 0x945F4160,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uw04",
        size: 0x800,
        crc32: 0x84885060,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uw05",
        size: 0x800,
        crc32: 0xE342371D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uw06",
        size: 0x800,
        crc32: 0xD915A389,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uw07",
        size: 0x800,
        crc32: 0xC9245346,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uw08",
        size: 0x800,
        crc32: 0xA237C394,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SPACEMPR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "uw10", size: 0x800, crc32: 0xAF069CBA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "uw12", size: 0x800, crc32: 0xC26132AF, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "uw09",
        size: 0x800,
        crc32: 0xFF2C20D5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uw11",
        size: 0x800,
        crc32: 0xDCC2B33B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static SPACEMPR_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SPACEMPR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SPACEMPR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SPACEMPR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SPACEMPR_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `spacempr`.
pub static SPACEMPR_DESC: RomSetDesc = RomSetDesc {
    shortname: "spacempr",
    parent: Some("uniwars"),
    bios: None,
    description: "Space Empire (bootleg)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPACEMPR_REGIONS,
};

static SKYRAIDR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "f07_1a.bin",
        size: 0x800,
        crc32: 0xD975AF10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h07_2a.bin",
        size: 0x800,
        crc32: 0xB2ED14C3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k07_3a.bin",
        size: 0x800,
        crc32: 0x945F4160,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sr.04",
        size: 0x800,
        crc32: 0x9F61D1F8,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sr.05",
        size: 0x800,
        crc32: 0x4352AF0A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sr.06",
        size: 0x800,
        crc32: 0xD915A389,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m08p_7a.bin",
        size: 0x800,
        crc32: 0xC9245346,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n08p_8a.bin",
        size: 0x800,
        crc32: 0x797D45C7,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SKYRAIDR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "sr.10", size: 0x800, crc32: 0xAF069CBA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "h01_2.bin",
        size: 0x800,
        crc32: 0xC26132AF,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sr.09",
        size: 0x800,
        crc32: 0xFF2C20D5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k01_2.bin",
        size: 0x800,
        crc32: 0xDCC2B33B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static SKYRAIDR_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "uniwars.clr",
    size: 0x20,
    crc32: 0x25C79518,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SKYRAIDR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SKYRAIDR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SKYRAIDR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SKYRAIDR_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `skyraidr`.
pub static SKYRAIDR_DESC: RomSetDesc = RomSetDesc {
    shortname: "skyraidr",
    parent: Some("uniwars"),
    bios: None,
    description: "Sky Raider (bootleg of UniWar S)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SKYRAIDR_REGIONS,
};

static GALEMP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1", size: 0x800, crc32: 0xD975AF10, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2", size: 0x800, crc32: 0xB2ED14C3, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "3", size: 0x800, crc32: 0x945F4160, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "4", size: 0x800, crc32: 0xDF7A13EA, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "5", size: 0x800, crc32: 0xFF6128A2, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "6", size: 0x800, crc32: 0xD915A389, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "7", size: 0x800, crc32: 0xC9245346, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "8", size: 0x800, crc32: 0x797D45C7, offset: 0x3800, flags: RomFlags::NONE },
];

static GALEMP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "10", size: 0x800, crc32: 0x30177B93, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "12", size: 0x800, crc32: 0xC26132AF, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "9", size: 0x800, crc32: 0x7E8DCC13, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "11", size: 0x800, crc32: 0xDCC2B33B, offset: 0x1800, flags: RomFlags::NONE },
];

static GALEMP_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALEMP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALEMP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GALEMP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALEMP_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galemp`.
pub static GALEMP_DESC: RomSetDesc = RomSetDesc {
    shortname: "galemp",
    parent: Some("uniwars"),
    bios: None,
    description: "Galaxy Empire (bootleg?)",
    year: "1980",
    manufacturer: "bootleg (Taito do Brasil)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GALEMP_REGIONS,
};

static ASIDERAL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1401.7f",
        size: 0x800,
        crc32: 0x82A9DA91,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1302.7h",
        size: 0x800,
        crc32: 0xCC59B49C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1203.7k",
        size: 0x800,
        crc32: 0x3BC5A165,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1104.7m",
        size: 0x800,
        crc32: 0xC50149D0,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.8f",
        size: 0x800,
        crc32: 0x17720C9E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.8f",
        size: 0x800,
        crc32: 0xF157A8DB,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.8f",
        size: 0x800,
        crc32: 0x75085CB6,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.8f",
        size: 0x800,
        crc32: 0x797D45C7,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static ASIDERAL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "u10.j2", size: 0x800, crc32: 0x012941E0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "u12.j2",
        size: 0x800,
        crc32: 0xC26132AF,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u9.l2",
        size: 0x800,
        crc32: 0xFC8B58FD,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u11.l2",
        size: 0x800,
        crc32: 0xDCC2B33B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static ASIDERAL_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "uniwars.clr",
    size: 0x20,
    crc32: 0x25C79518,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ASIDERAL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ASIDERAL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ASIDERAL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ASIDERAL_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `asideral`.
pub static ASIDERAL_DESC: RomSetDesc = RomSetDesc {
    shortname: "asideral",
    parent: Some("uniwars"),
    bios: None,
    description: "Ataque Sideral (Spanish bootleg of UniWar S)",
    year: "1980",
    manufacturer: "bootleg (Electrogame S.A.)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ASIDERAL_REGIONS,
};

static PAJAROES_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pea.rom",
        size: 0x800,
        crc32: 0x82A9DA91,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "peb.rom",
        size: 0x800,
        crc32: 0xCC59B49C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pec.rom",
        size: 0x800,
        crc32: 0x3BC5A165,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ped.rom",
        size: 0x800,
        crc32: 0xC50149D0,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe05.rom",
        size: 0x800,
        crc32: 0xCB461871,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe04.rom",
        size: 0x800,
        crc32: 0xF157A8DB,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe03.rom",
        size: 0x800,
        crc32: 0x75085CB6,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe02.rom",
        size: 0x800,
        crc32: 0x797D45C7,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PAJAROES_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pe07.rom",
        size: 0x800,
        crc32: 0x012941E0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe09.rom",
        size: 0x800,
        crc32: 0xC26132AF,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe06.rom",
        size: 0x800,
        crc32: 0xFC8B58FD,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe08.rom",
        size: 0x800,
        crc32: 0xDCC2B33B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PAJAROES_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "uniwars.clr",
    size: 0x20,
    crc32: 0x25C79518,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PAJAROES_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PAJAROES_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PAJAROES_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PAJAROES_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `pajaroes`.
pub static PAJAROES_DESC: RomSetDesc = RomSetDesc {
    shortname: "pajaroes",
    parent: Some("uniwars"),
    bios: None,
    description: "Pajaro del Espacio (Spanish bootleg of UniWar S)",
    year: "1980",
    manufacturer: "bootleg (PSV S.A.)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PAJAROES_REGIONS,
};

static VUELOESP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "01.bin", size: 0x800, crc32: 0x3EDC642C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "02.bin",
        size: 0x800,
        crc32: 0xCC59B49C,
        offset: 0x800,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "03.bin",
        size: 0x800,
        crc32: 0x3BC5A165,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "04.bin",
        size: 0x800,
        crc32: 0xC50149D0,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "05.bin",
        size: 0x800,
        crc32: 0x55963EE8,
        offset: 0x2000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "06.bin",
        size: 0x800,
        crc32: 0xF157A8DB,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "07.bin",
        size: 0x800,
        crc32: 0x75085CB6,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08.bin",
        size: 0x800,
        crc32: 0x797D45C7,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static VUELOESP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "4f.bin", size: 0x800, crc32: 0x8313C959, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2f.bin",
        size: 0x800,
        crc32: 0x9C9C405A,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3f.bin",
        size: 0x800,
        crc32: 0xC9D4537E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1f.bin",
        size: 0x800,
        crc32: 0xDCC2B33B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static VUELOESP_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.clr",
    size: 0x20,
    crc32: 0x25C79518,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static VUELOESP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: VUELOESP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: VUELOESP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: VUELOESP_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `vueloesp`.
pub static VUELOESP_DESC: RomSetDesc = RomSetDesc {
    shortname: "vueloesp",
    parent: Some("uniwars"),
    bios: None,
    description: "Vuelo Espacial (Spanish bootleg of UniWar S)",
    year: "1980",
    manufacturer: "bootleg (Centromatic)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VUELOESP_REGIONS,
};

static STREAKNG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "sk1", size: 0x1000, crc32: 0xC8866CCB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "sk2",
        size: 0x1000,
        crc32: 0x7CAEA29B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sk3",
        size: 0x1000,
        crc32: 0x7B4BFA76,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sk4",
        size: 0x1000,
        crc32: 0x056FC921,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static STREAKNG_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sk5",
    size: 0x1000,
    crc32: 0xD27F1E0C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STREAKNG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sk6",
    size: 0x1000,
    crc32: 0xA7089588,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STREAKNG_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sk.bpr",
    size: 0x20,
    crc32: 0xBCE79607,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STREAKNG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: STREAKNG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: STREAKNG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: STREAKNG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STREAKNG_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `streakng`.
pub static STREAKNG_DESC: RomSetDesc = RomSetDesc {
    shortname: "streakng",
    parent: None,
    bios: None,
    description: "Streaking (set 1)",
    year: "1980",
    manufacturer: "Shoei",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STREAKNG_REGIONS,
};

static STREAKNGA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "st1.bin",
        size: 0x800,
        crc32: 0xC827E124,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "st2.bin",
        size: 0x800,
        crc32: 0xB01D4F8F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "st3.bin",
        size: 0x800,
        crc32: 0xC7A9C493,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "st4.bin",
        size: 0x800,
        crc32: 0x12487C75,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5st.bin",
        size: 0x800,
        crc32: 0xF9F9E2BE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6st.bin",
        size: 0x800,
        crc32: 0xC22FE6C2,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7st.bin",
        size: 0x800,
        crc32: 0x9CD7869A,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8st.bin",
        size: 0x800,
        crc32: 0x5E750AD3,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static STREAKNGA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "11.bin", size: 0x800, crc32: 0xCDDD8924, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "12.bin",
        size: 0x800,
        crc32: 0x10CDA095,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static STREAKNGA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9.bin", size: 0x800, crc32: 0x6A2A8A0F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "10.bin",
        size: 0x800,
        crc32: 0x3563DFBE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static STREAKNGA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sk.bpr",
    size: 0x20,
    crc32: 0xBCE79607,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static STREAKNGA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: STREAKNGA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: STREAKNGA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: STREAKNGA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STREAKNGA_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `streaknga`.
pub static STREAKNGA_DESC: RomSetDesc = RomSetDesc {
    shortname: "streaknga",
    parent: Some("streakng"),
    bios: None,
    description: "Streaking (set 2)",
    year: "1980",
    manufacturer: "Shoei",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STREAKNGA_REGIONS,
};

static PACMANBL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1", size: 0x800, crc32: 0x6718DF42, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2", size: 0x800, crc32: 0x33BE3648, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "3", size: 0x800, crc32: 0xF98C0CEB, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "4", size: 0x800, crc32: 0xA9CD0082, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "5", size: 0x800, crc32: 0x6D475AFC, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "6", size: 0x800, crc32: 0xCBE863D3, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "7", size: 0x800, crc32: 0x7DAEF758, offset: 0x3000, flags: RomFlags::NONE },
];

static PACMANBL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "12", size: 0x800, crc32: 0xB2ED320B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "11", size: 0x800, crc32: 0xAB88B2C4, offset: 0x800, flags: RomFlags::NONE },
];

static PACMANBL_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "10", size: 0x800, crc32: 0x44A45B72, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "9", size: 0x800, crc32: 0xFA84659F, offset: 0x800, flags: RomFlags::NONE },
];

static PACMANBL_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sn74s288n.6l",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PACMANBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANBL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PACMANBL_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmanbl`.
pub static PACMANBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanbl",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (bootleg on Galaxian hardware, set 1)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANBL_REGIONS,
};

static PACMANBLA_REG_0_ENTRIES: &[RomEntry] = &[];

static PACMANBLA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom5.bin",
        size: 0x1000,
        crc32: 0xF2D8C01E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom6.bin",
        size: 0x1000,
        crc32: 0x346A1720,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static PACMANBLA_REG_2_ENTRIES: &[RomEntry] = &[];

static PACMANBLA_REG_3_ENTRIES: &[RomEntry] = &[];

static PACMANBLA_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sn74s288n.6l",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PACMANBLA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom1.bin",
        size: 0x1000,
        crc32: 0x75E4F967,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom2.bin",
        size: 0x1000,
        crc32: 0x5B2E4293,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom3.bin",
        size: 0x1000,
        crc32: 0xC06E30A4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom4.bin",
        size: 0x1000,
        crc32: 0x592B4BA8,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PACMANBLA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANBLA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "tempgfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANBLA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PACMANBLA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PACMANBLA_REG_5_ENTRIES,
    },
];

static PACMANBLA_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1800,
        dst_region: "maincpu",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x1000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2800,
        dst_region: "maincpu",
        dst_offset: 0x3000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3000,
        dst_region: "maincpu",
        dst_offset: 0x1800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3800,
        dst_region: "maincpu",
        dst_offset: 0x3800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x0,
        dst_region: "gfx2",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x1000,
        dst_region: "gfx2",
        dst_offset: 0x800,
        len: 0x800,
    },
];

/// ROM set descriptor for `pacmanbla`.
pub static PACMANBLA_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanbla",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (bootleg on Galaxian hardware, set 2)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANBLA_REGIONS,
};

static PACMANBLB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "moon2", size: 0x800, crc32: 0x06B60BCA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "moon4",
        size: 0x800,
        crc32: 0x88ECA6FB,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon5",
        size: 0x800,
        crc32: 0xCF25A673,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon6",
        size: 0x800,
        crc32: 0x86230500,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon7",
        size: 0x800,
        crc32: 0x287FCBE0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon1",
        size: 0x800,
        crc32: 0xD1542234,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon3",
        size: 0x800,
        crc32: 0x93D22CEE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PACMANBLB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "moon_4l.bin",
        size: 0x1000,
        crc32: 0xF2D8C01E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon_h5.bin",
        size: 0x1000,
        crc32: 0x346A1720,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static PACMANBLB_REG_2_ENTRIES: &[RomEntry] = &[];

static PACMANBLB_REG_3_ENTRIES: &[RomEntry] = &[];

static PACMANBLB_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mb7051.6l",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PACMANBLB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANBLB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "tempgfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANBLB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PACMANBLB_REG_4_ENTRIES,
    },
];

static PACMANBLB_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x0,
        dst_region: "gfx2",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x1000,
        dst_region: "gfx2",
        dst_offset: 0x800,
        len: 0x800,
    },
];

/// ROM set descriptor for `pacmanblb`.
pub static PACMANBLB_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanblb",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (bootleg on Moon Alien 'AL-10A1' hardware)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANBLB_REGIONS,
};

static PACMANBLC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr_1.bin",
        size: 0x800,
        crc32: 0x032DC67E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr_2.bin",
        size: 0x800,
        crc32: 0x3954E41C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr_3.bin",
        size: 0x800,
        crc32: 0xF98C0CEB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr_4.bin",
        size: 0x800,
        crc32: 0xA9CD0082,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr_5.bin",
        size: 0x800,
        crc32: 0x6D475AFC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr_6.bin",
        size: 0x800,
        crc32: 0xCBE863D3,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr_7.bin",
        size: 0x800,
        crc32: 0x2BBED46E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PACMANBLC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p_13.bin",
        size: 0x800,
        crc32: 0xB2ED320B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p_14.bin",
        size: 0x800,
        crc32: 0xAB88B2C4,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static PACMANBLC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p_11.bin",
        size: 0x800,
        crc32: 0x44A45B72,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p_12.bin",
        size: 0x800,
        crc32: 0x03BA0EAE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static PACMANBLC_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "im5610.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PACMANBLC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANBLC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PACMANBLC_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmanblc`.
pub static PACMANBLC_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanblc",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (Calfesa, Spanish bootleg on Galaxian hardware)",
    year: "1981",
    manufacturer: "bootleg (Calfesa)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANBLC_REGIONS,
};

static PACMANBLCI_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-cc-tms2532.bin",
        size: 0x1000,
        crc32: 0x9F4BB149,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-cc-tms2532.bin",
        size: 0x1000,
        crc32: 0xB3D4B7D9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c-cc-tms2532.bin",
        size: 0x1000,
        crc32: 0xBE402132,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f-cc-tms2532.bin",
        size: 0x1000,
        crc32: 0x664CD028,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PACMANBLCI_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "i-cc-tms2532.bin",
        size: 0x1000,
        crc32: 0xF567B3A1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h-cc-tms2532.bin",
        size: 0x1000,
        crc32: 0x0BD4B686,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static PACMANBLCI_REG_2_ENTRIES: &[RomEntry] = &[];

static PACMANBLCI_REG_3_ENTRIES: &[RomEntry] = &[];

static PACMANBLCI_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sn74s288n.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PACMANBLCI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANBLCI_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "tempgfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANBLCI_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLCI_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLCI_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PACMANBLCI_REG_4_ENTRIES,
    },
];

static PACMANBLCI_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x0,
        dst_region: "gfx2",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x1000,
        dst_region: "gfx2",
        dst_offset: 0x800,
        len: 0x800,
    },
];

/// ROM set descriptor for `pacmanblci`.
pub static PACMANBLCI_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanblci",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (Cirsa, Spanish bootleg on Galaxian hardware)",
    year: "1981",
    manufacturer: "bootleg (Cirsa)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANBLCI_REGIONS,
};

static PACMANBLCO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "co01.bin",
        size: 0x800,
        crc32: 0x6718DF42,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "co02.bin",
        size: 0x800,
        crc32: 0x3954E41C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "co03.bin",
        size: 0x800,
        crc32: 0xF98C0CEB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "co04.bin",
        size: 0x800,
        crc32: 0xA9CD0082,
        offset: 0x1800,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "co05.bin",
        size: 0x800,
        crc32: 0x6D475AFC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "co06.bin",
        size: 0x800,
        crc32: 0xCBE863D3,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "co07.bin",
        size: 0x800,
        crc32: 0x9B6EE47A,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PACMANBLCO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "co10.bin",
        size: 0x800,
        crc32: 0xB2ED320B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "co09.bin",
        size: 0x800,
        crc32: 0xAB88B2C4,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static PACMANBLCO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "co11.bin",
        size: 0x800,
        crc32: 0x44A45B72,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "co12.bin",
        size: 0x800,
        crc32: 0xFA84659F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static PACMANBLCO_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cocamatic_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PACMANBLCO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANBLCO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLCO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLCO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PACMANBLCO_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmanblco`.
pub static PACMANBLCO_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanblco",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (Cocamatic, Spanish bootleg on Galaxian hardware)",
    year: "1981",
    manufacturer: "bootleg (Cocamatic)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANBLCO_REGIONS,
};

static KOMEMOKOS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-cc-tms2532.bin",
        size: 0x1000,
        crc32: 0x9F4BB149,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-cc-tms2532.bin",
        size: 0x1000,
        crc32: 0xB3D4B7D9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c-cc-tms2532.bin",
        size: 0x1000,
        crc32: 0xBE402132,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f-cc-tms2532.bin",
        size: 0x1000,
        crc32: 0x664CD028,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "am2716.bin",
        size: 0x800,
        crc32: 0xCE153274,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static KOMEMOKOS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "i-cc-tms2532.bin",
        size: 0x1000,
        crc32: 0xF567B3A1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h-cc-tms2532.bin",
        size: 0x1000,
        crc32: 0x0BD4B686,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static KOMEMOKOS_REG_2_ENTRIES: &[RomEntry] = &[];

static KOMEMOKOS_REG_3_ENTRIES: &[RomEntry] = &[];

static KOMEMOKOS_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "nmi6331.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static KOMEMOKOS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: KOMEMOKOS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "tempgfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: KOMEMOKOS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: KOMEMOKOS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: KOMEMOKOS_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: KOMEMOKOS_REG_4_ENTRIES,
    },
];

static KOMEMOKOS_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x0,
        dst_region: "gfx2",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x1000,
        dst_region: "gfx2",
        dst_offset: 0x800,
        len: 0x800,
    },
];

/// ROM set descriptor for `komemokos`.
pub static KOMEMOKOS_DESC: RomSetDesc = RomSetDesc {
    shortname: "komemokos",
    parent: Some("puckman"),
    bios: None,
    description: "Komemokos (hack of 'Pac-Man (Cirsa, Spanish bootleg)')",
    year: "199?",
    manufacturer: "hack",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KOMEMOKOS_REGIONS,
};

static PACMANBLV_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacvideodens-1-2516.bin",
        size: 0x800,
        crc32: 0x590DE3F3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacvideodens-2-2516.bin",
        size: 0x800,
        crc32: 0x3954E41C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacvideodens-3-2516.bin",
        size: 0x800,
        crc32: 0xF98C0CEB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacvideodens-4-2516.bin",
        size: 0x800,
        crc32: 0xA9CD0082,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacvideodens-9-2516.bin",
        size: 0x800,
        crc32: 0x42F08538,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacvideodens-10-2516.bin",
        size: 0x800,
        crc32: 0x7AA90D69,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacvideodens-11-2716.bin",
        size: 0x800,
        crc32: 0x2BBED46E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PACMANBLV_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacvideodens-15-2716.bin",
        size: 0x800,
        crc32: 0xB2ED320B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacvideodens-14-2716.bin",
        size: 0x800,
        crc32: 0xAB88B2C4,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static PACMANBLV_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacvideodens-17-2716.bin",
        size: 0x800,
        crc32: 0x44A45B72,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacvideodens-16-2716.bin",
        size: 0x800,
        crc32: 0xFA84659F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static PACMANBLV_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pacvideodens-im5610cpe.6l",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PACMANBLV_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANBLV_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLV_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLV_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PACMANBLV_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmanblv`.
pub static PACMANBLV_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanblv",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (Video Dens, Spanish bootleg on Galaxian hardware, set 1)",
    year: "1981",
    manufacturer: "bootleg (Video Dens)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANBLV_REGIONS,
};

static PACMANBLVA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pac-1-2716.bin",
        size: 0x800,
        crc32: 0x590DE3F3,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pac-2-2716.bin",
        size: 0x800,
        crc32: 0x3954E41C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pac-3-2716.bin",
        size: 0x800,
        crc32: 0xF98C0CEB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pac-4-2716.bin",
        size: 0x800,
        crc32: 0xA9CD0082,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pac-5-2716.bin",
        size: 0x800,
        crc32: 0x42F08538,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pac-6-2716.bin",
        size: 0x800,
        crc32: 0x7AA90D69,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pac-7-2716.bin",
        size: 0x800,
        crc32: 0x2BBED46E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PACMANBLVA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1-2732.hj",
        size: 0x1000,
        crc32: 0xF2D8C01E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2732.kl",
        size: 0x1000,
        crc32: 0x346A1720,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static PACMANBLVA_REG_2_ENTRIES: &[RomEntry] = &[];

static PACMANBLVA_REG_3_ENTRIES: &[RomEntry] = &[];

static PACMANBLVA_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PACMANBLVA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PACMANBLVA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "tempgfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANBLVA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLVA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: PACMANBLVA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PACMANBLVA_REG_4_ENTRIES,
    },
];

static PACMANBLVA_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x0,
        dst_region: "gfx2",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "tempgfx",
        src_offset: 0x1000,
        dst_region: "gfx2",
        dst_offset: 0x800,
        len: 0x800,
    },
];

/// ROM set descriptor for `pacmanblva`.
pub static PACMANBLVA_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanblva",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (Video Dens, Spanish bootleg on Galaxian hardware, set 2)",
    year: "1981",
    manufacturer: "bootleg (Video Dens)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANBLVA_REGIONS,
};

static CRAZYM_REG_0_ENTRIES: &[RomEntry] = &[];

static CRAZYM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "cm.1h", size: 0x1000, crc32: 0x5B347525, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "cm.1k",
        size: 0x1000,
        crc32: 0x30203318,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static CRAZYM_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cm.6l",
    size: 0x20,
    crc32: 0xFBB00A71,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CRAZYM_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "cm.7f", size: 0x1000, crc32: 0xD1F2E906, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "cm.7h",
        size: 0x1000,
        crc32: 0x27AEFF15,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cm.7k",
        size: 0x1000,
        crc32: 0x0AE404F3,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cm.7m",
        size: 0x1000,
        crc32: 0xF553ECA3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static CRAZYM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: CRAZYM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CRAZYM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CRAZYM_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: CRAZYM_REG_3_ENTRIES,
    },
];

static CRAZYM_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1800,
        dst_region: "maincpu",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x1000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2800,
        dst_region: "maincpu",
        dst_offset: 0x3000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3000,
        dst_region: "maincpu",
        dst_offset: 0x1800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3800,
        dst_region: "maincpu",
        dst_offset: 0x3800,
        len: 0x800,
    },
];

/// ROM set descriptor for `crazym`.
pub static CRAZYM_DESC: RomSetDesc = RomSetDesc {
    shortname: "crazym",
    parent: Some("puckman"),
    bios: None,
    description: "Crazy Mazey",
    year: "1982",
    manufacturer: "bootleg (Game-A-Tron)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CRAZYM_REGIONS,
};

static GHOSTMUN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pac1.bin",
        size: 0x1000,
        crc32: 0x19338C70,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pac2.bin",
        size: 0x1000,
        crc32: 0x18DB074D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pac3.bin",
        size: 0x1000,
        crc32: 0xABB98B1D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pac4.bin",
        size: 0x1000,
        crc32: 0x2403C78E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static GHOSTMUN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "blpac12b",
        size: 0x800,
        crc32: 0xB2ED320B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "blpac11b",
        size: 0x800,
        crc32: 0xAB88B2C4,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GHOSTMUN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "blpac10b",
        size: 0x800,
        crc32: 0x44A45B72,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "blpac9b",
        size: 0x800,
        crc32: 0xFA84659F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GHOSTMUN_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ghostmun.clr",
    size: 0x20,
    crc32: 0x759647E3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GHOSTMUN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GHOSTMUN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GHOSTMUN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GHOSTMUN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GHOSTMUN_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `ghostmun`.
pub static GHOSTMUN_DESC: RomSetDesc = RomSetDesc {
    shortname: "ghostmun",
    parent: Some("puckman"),
    bios: None,
    description: "Ghost Muncher",
    year: "1981",
    manufacturer: "bootleg (Leisure and Allied)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GHOSTMUN_REGIONS,
};

static PHOENXP2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1", size: 0x800, crc32: 0xF6DCFD51, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2", size: 0x800, crc32: 0xDE951936, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "3", size: 0x800, crc32: 0x7A3AF2DA, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "4", size: 0x800, crc32: 0xC820AD32, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "5", size: 0x800, crc32: 0x08E83233, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "6", size: 0x800, crc32: 0xF31FB9D6, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "7", size: 0x800, crc32: 0xD3A480C1, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "8", size: 0x800, crc32: 0xEDF9779E, offset: 0x3800, flags: RomFlags::NONE },
];

static PHOENXP2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "09", size: 0x800, crc32: 0x1A657B1F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "11", size: 0x800, crc32: 0x7A2B48E5, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "10", size: 0x800, crc32: 0x9B570016, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "12", size: 0x800, crc32: 0x73956244, offset: 0x1800, flags: RomFlags::NONE },
];

static PHOENXP2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sn74s288n.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PHOENXP2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PHOENXP2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PHOENXP2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PHOENXP2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `phoenxp2`.
pub static PHOENXP2_DESC: RomSetDesc = RomSetDesc {
    shortname: "phoenxp2",
    parent: Some("phoenix"),
    bios: None,
    description: "Phoenix Part 2",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PHOENXP2_REGIONS,
};

static BATMAN2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "01.bin", size: 0x800, crc32: 0x150FBCA5, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "02.bin",
        size: 0x800,
        crc32: 0xB1624FD0,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "03.bin",
        size: 0x800,
        crc32: 0x93774188,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "04.bin",
        size: 0x800,
        crc32: 0x8A94EC6C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "05.bin",
        size: 0x800,
        crc32: 0xA3669461,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "06.bin",
        size: 0x800,
        crc32: 0xFA1EFBFE,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "07.bin",
        size: 0x800,
        crc32: 0x9B77DEBD,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08.bin",
        size: 0x800,
        crc32: 0x6466177E,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static BATMAN2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "09.bin", size: 0x800, crc32: 0x1A657B1F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "11.bin",
        size: 0x800,
        crc32: 0x7A2B48E5,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x800,
        crc32: 0x9B570016,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x800,
        crc32: 0x73956244,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static BATMAN2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BATMAN2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: BATMAN2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BATMAN2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BATMAN2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `batman2`.
pub static BATMAN2_DESC: RomSetDesc = RomSetDesc {
    shortname: "batman2",
    parent: Some("phoenix"),
    bios: None,
    description: "Batman Part 2",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BATMAN2_REGIONS,
};

static LADYBUGG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "lbuggx.1",
        size: 0x800,
        crc32: 0xE67E241D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lbuggx.2",
        size: 0x800,
        crc32: 0x3CB1FB9A,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lbuggx.3",
        size: 0x800,
        crc32: 0x0937009E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lbuggx.4",
        size: 0x800,
        crc32: 0x3E773F62,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lbuggx.5",
        size: 0x800,
        crc32: 0x2B0D42E5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lbuggx.6",
        size: 0x800,
        crc32: 0x159F9433,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lbuggx.7",
        size: 0x800,
        crc32: 0xF2BE06D5,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lbuggx.8",
        size: 0x800,
        crc32: 0x646FE79F,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static LADYBUGG_REG_1_ENTRIES: &[RomEntry] = &[];

static LADYBUGG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lbuggx.clr",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static LADYBUGG_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "lbuggx.a",
        size: 0x1000,
        crc32: 0x7EFB9DC5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lbuggx.b",
        size: 0x1000,
        crc32: 0x351D4DDC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static LADYBUGG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LADYBUGG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: LADYBUGG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: LADYBUGG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: LADYBUGG_REG_3_ENTRIES,
    },
];

static LADYBUGG_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1000,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x1000,
        len: 0x800,
    },
];

/// ROM set descriptor for `ladybugg`.
pub static LADYBUGG_DESC: RomSetDesc = RomSetDesc {
    shortname: "ladybugg",
    parent: Some("ladybug"),
    bios: None,
    description: "Lady Bug (bootleg on Galaxian hardware, unencrypted)",
    year: "1983",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LADYBUGG_REGIONS,
};

static LADYBUGG2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5", size: 0x1000, crc32: 0x78264EAB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2", size: 0x1000, crc32: 0xEB359D27, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "3", size: 0x1000, crc32: 0x72EEF4F2, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "4", size: 0x1000, crc32: 0x887C95DD, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "1", size: 0x1000, crc32: 0xE5B777CA, offset: 0x4000, flags: RomFlags::NONE },
];

static LADYBUGG2_REG_1_ENTRIES: &[RomEntry] = &[];

static LADYBUGG2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.bin",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static LADYBUGG2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pal16l8.bin",
    size: 0x117,
    crc32: 0x13CA9897,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static LADYBUGG2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "lbuggx.a",
        size: 0x1000,
        crc32: 0x7EFB9DC5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lbuggx.b",
        size: 0x1000,
        crc32: 0x351D4DDC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static LADYBUGG2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LADYBUGG2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: LADYBUGG2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: LADYBUGG2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "pld",
        total_size: 0x117,
        fill_byte: 0x00,
        entries: LADYBUGG2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: LADYBUGG2_REG_4_ENTRIES,
    },
];

static LADYBUGG2_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1000,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x1000,
        len: 0x800,
    },
];

/// ROM set descriptor for `ladybugg2`.
pub static LADYBUGG2_DESC: RomSetDesc = RomSetDesc {
    shortname: "ladybugg2",
    parent: Some("ladybugg"),
    bios: None,
    description: "Lady Bug (bootleg on Galaxian hardware, encrypted)",
    year: "1983",
    manufacturer: "bootleg (TAI / DLI)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LADYBUGG2_REGIONS,
};

static ATLANTISB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1", size: 0x800, crc32: 0x2B612351, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2", size: 0x800, crc32: 0xB1C970E9, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "3", size: 0x800, crc32: 0x63C3783E, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "4", size: 0x800, crc32: 0x45F7CF34, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "5", size: 0x800, crc32: 0xF335B96B, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "6", size: 0x800, crc32: 0xA50BF8D5, offset: 0x3000, flags: RomFlags::NONE },
];

static ATLANTISB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "8", size: 0x800, crc32: 0x55CD5ACD, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "7", size: 0x800, crc32: 0x72E773B8, offset: 0x800, flags: RomFlags::NONE },
];

static ATLANTISB_REG_2_ENTRIES: &[RomEntry] = &[];

static ATLANTISB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sn74s288n.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ATLANTISB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ATLANTISB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ATLANTISB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0xFF,
        entries: ATLANTISB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ATLANTISB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `atlantisb`.
pub static ATLANTISB_DESC: RomSetDesc = RomSetDesc {
    shortname: "atlantisb",
    parent: Some("atlantis"),
    bios: None,
    description: "Battle of Atlantis (bootleg)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ATLANTISB_REGIONS,
};

static TENSPOT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "svt1-a.a1",
        size: 0x1000,
        crc32: 0x5806D0E6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "svt2-a.a2",
        size: 0x1000,
        crc32: 0x847C16D0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "svt3-a.a3",
        size: 0x1000,
        crc32: 0x63A6990B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "syt5-a.a5",
        size: 0x1000,
        crc32: 0x7F804605,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "svt5-a.a6",
        size: 0x1000,
        crc32: 0xFFF07C86,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "clr3.a7",
    size: 0x20,
    crc32: 0xAEFCF6B1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TENSPOT_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mct1-a.b1",
        size: 0x1000,
        crc32: 0x90A74A0B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mct2-a.b2",
        size: 0x1000,
        crc32: 0x9BB1E8E8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mct3-a.b3",
        size: 0x1000,
        crc32: 0x6D19C439,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mct4-a.b4",
        size: 0x1000,
        crc32: 0xDD029A6E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mct5-a.b5",
        size: 0x1000,
        crc32: 0xAC1A6A62,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mct6-a.b6",
        size: 0x1000,
        crc32: 0xDC19EC73,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "clr2.b7",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TENSPOT_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sct1-a.c1",
        size: 0x1000,
        crc32: 0x5068E89C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sct2-a.c2",
        size: 0x1000,
        crc32: 0x96013308,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sct3-a.c3",
        size: 0x1000,
        crc32: 0x3C6EF851,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sct5-a.c5",
        size: 0x1000,
        crc32: 0x272A0037,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sct6-a.c6",
        size: 0x1000,
        crc32: 0xD6B35F01,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "clr1.c7",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TENSPOT_REG_9_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mrt1-a.d1",
        size: 0x1000,
        crc32: 0xEB63C4E0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mrt2-a.d2",
        size: 0x1000,
        crc32: 0xE4BA463A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mrt3-a.d3",
        size: 0x1000,
        crc32: 0x62D7B1CE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_10_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mrt5-a.d5",
        size: 0x1000,
        crc32: 0xCC6BB4BC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mrt6-a.d6",
        size: 0x1000,
        crc32: 0x4B4E6C62,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_11_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "clr1.d7",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TENSPOT_REG_12_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "uwt1-a.e1",
        size: 0x1000,
        crc32: 0x1379BE84,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uwt2-a.e2",
        size: 0x1000,
        crc32: 0xED8E5260,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uwt3-a.e3",
        size: 0x1000,
        crc32: 0x9ABD1570,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uwt4-b.e4",
        size: 0x1000,
        crc32: 0xDAEA5232,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_13_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "uwt5-a.e5",
        size: 0x1000,
        crc32: 0x49A1C892,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uwt6-a.e6",
        size: 0x1000,
        crc32: 0x9D27E53D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_14_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "clr1.e7",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TENSPOT_REG_15_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bmt1-a.f1",
        size: 0x1000,
        crc32: 0x2AECAAA0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bmt2-a.f2",
        size: 0x1000,
        crc32: 0x1972FF4C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bmt3-a.f3",
        size: 0x1000,
        crc32: 0x34C0728D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bmt4-a.f4",
        size: 0x1000,
        crc32: 0xFC2E8DE1,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_16_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bmt5-a.f5",
        size: 0x1000,
        crc32: 0xEE71A2DE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bmt6-a.f6",
        size: 0x1000,
        crc32: 0xEA538AB9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_17_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "clr1.f7",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TENSPOT_REG_18_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rut1-a.h1",
        size: 0x1000,
        crc32: 0x364B0689,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rut2-a.h2",
        size: 0x1000,
        crc32: 0xED448821,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rut3-a.h3",
        size: 0x1000,
        crc32: 0x312D5D37,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rut4-a.h4",
        size: 0x1000,
        crc32: 0x2281B279,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_19_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rut5-a.h5",
        size: 0x1000,
        crc32: 0x6FB16866,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rut6-a.h6",
        size: 0x1000,
        crc32: 0x5AE0DC50,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_20_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "clr1.h7",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TENSPOT_REG_21_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kbt1-a.j1",
        size: 0x1000,
        crc32: 0x6BCDFAEF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kbt2-a.j2",
        size: 0x1000,
        crc32: 0x3652C64B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kbt3-a.j3",
        size: 0x1000,
        crc32: 0x946447C6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_22_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kbt5-a.j5",
        size: 0x1000,
        crc32: 0xEA36F825,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kbt6-a.j6",
        size: 0x1000,
        crc32: 0x2B8B46BC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_23_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "clr1.j7",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TENSPOT_REG_24_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "omt1-a.k1",
        size: 0x1000,
        crc32: 0x8FC41A53,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omt2-a.k2",
        size: 0x1000,
        crc32: 0xA3073430,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omt3-a.k3",
        size: 0x1000,
        crc32: 0xB0DE1FA2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_25_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "omt5-a.k5",
        size: 0x1000,
        crc32: 0x5AB402C8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omt6-a.k6",
        size: 0x1000,
        crc32: 0x2552E470,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_26_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "clr1.k7",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TENSPOT_REG_27_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bat1-a.l1",
        size: 0x1000,
        crc32: 0x5849DD36,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bat2-a.l2",
        size: 0x1000,
        crc32: 0xADC2CE4B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bat3-a.l3",
        size: 0x1000,
        crc32: 0x81270ACE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bat4-a.l4",
        size: 0x1000,
        crc32: 0xBD751BA9,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_28_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bat5-a.l5",
        size: 0x1000,
        crc32: 0xB9701513,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bat6-a.l6",
        size: 0x1000,
        crc32: 0x54B423B7,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TENSPOT_REG_29_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "clr1.l7",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TENSPOT_REG_30_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "tenu2-d.u2",
    size: 0x800,
    crc32: 0x58C7FE3B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TENSPOT_REG_31_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u1.u1",
    size: 0x100,
    crc32: 0xF18006F7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TENSPOT_REG_32_ENTRIES: &[RomEntry] = &[];

static TENSPOT_REG_33_ENTRIES: &[RomEntry] = &[];

static TENSPOT_REG_34_ENTRIES: &[RomEntry] = &[];

static TENSPOT_REG_35_ENTRIES: &[RomEntry] = &[];

static TENSPOT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "game_0_cpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "game_0_temp",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "game_0_prom",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TENSPOT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "game_1_cpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "game_1_temp",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "game_1_prom",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TENSPOT_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "game_2_cpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "game_2_temp",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "game_2_prom",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TENSPOT_REG_8_ENTRIES,
    },
    RomRegionDesc {
        name: "game_3_cpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_9_ENTRIES,
    },
    RomRegionDesc {
        name: "game_3_temp",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_10_ENTRIES,
    },
    RomRegionDesc {
        name: "game_3_prom",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TENSPOT_REG_11_ENTRIES,
    },
    RomRegionDesc {
        name: "game_4_cpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_12_ENTRIES,
    },
    RomRegionDesc {
        name: "game_4_temp",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_13_ENTRIES,
    },
    RomRegionDesc {
        name: "game_4_prom",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TENSPOT_REG_14_ENTRIES,
    },
    RomRegionDesc {
        name: "game_5_cpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_15_ENTRIES,
    },
    RomRegionDesc {
        name: "game_5_temp",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_16_ENTRIES,
    },
    RomRegionDesc {
        name: "game_5_prom",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TENSPOT_REG_17_ENTRIES,
    },
    RomRegionDesc {
        name: "game_6_cpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_18_ENTRIES,
    },
    RomRegionDesc {
        name: "game_6_temp",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_19_ENTRIES,
    },
    RomRegionDesc {
        name: "game_6_prom",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TENSPOT_REG_20_ENTRIES,
    },
    RomRegionDesc {
        name: "game_7_cpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_21_ENTRIES,
    },
    RomRegionDesc {
        name: "game_7_temp",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_22_ENTRIES,
    },
    RomRegionDesc {
        name: "game_7_prom",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TENSPOT_REG_23_ENTRIES,
    },
    RomRegionDesc {
        name: "game_8_cpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_24_ENTRIES,
    },
    RomRegionDesc {
        name: "game_8_temp",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_25_ENTRIES,
    },
    RomRegionDesc {
        name: "game_8_prom",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TENSPOT_REG_26_ENTRIES,
    },
    RomRegionDesc {
        name: "game_9_cpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_27_ENTRIES,
    },
    RomRegionDesc {
        name: "game_9_temp",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_28_ENTRIES,
    },
    RomRegionDesc {
        name: "game_9_prom",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TENSPOT_REG_29_ENTRIES,
    },
    RomRegionDesc {
        name: "selectcpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_30_ENTRIES,
    },
    RomRegionDesc {
        name: "unknown",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TENSPOT_REG_31_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0xFF,
        entries: TENSPOT_REG_32_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0xFF,
        entries: TENSPOT_REG_33_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0xFF,
        entries: TENSPOT_REG_34_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0xFF,
        entries: TENSPOT_REG_35_ENTRIES,
    },
];

/// ROM set descriptor for `tenspot`.
pub static TENSPOT_DESC: RomSetDesc = RomSetDesc {
    shortname: "tenspot",
    parent: None,
    bios: None,
    description: "Ten Spot",
    year: "1982",
    manufacturer: "Thomas Automatics",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TENSPOT_REGIONS,
};

static DEVILFSHG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "df1", size: 0x800, crc32: 0x5AF8DB02, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "df2", size: 0x800, crc32: 0x6E4EB2AF, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "df3", size: 0x800, crc32: 0xEF37CC08, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "df4", size: 0x800, crc32: 0xD344706F, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "df5", size: 0x800, crc32: 0xAB9F2F7C, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "df6", size: 0x800, crc32: 0x5681D1F9, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "df7", size: 0x800, crc32: 0x16A4B6C3, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "df8", size: 0x800, crc32: 0x236FD69D, offset: 0x3800, flags: RomFlags::NONE },
];

static DEVILFSHG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "df12", size: 0x800, crc32: 0xAA62441D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "df11", size: 0x800, crc32: 0x12A1F15D, offset: 0x800, flags: RomFlags::NONE },
];

static DEVILFSHG_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "df10", size: 0x800, crc32: 0x5DA97CCF, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "df9", size: 0x800, crc32: 0xEDD41C4C, offset: 0x800, flags: RomFlags::NONE },
];

static DEVILFSHG_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DEVILFSHG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: DEVILFSHG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: DEVILFSHG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: DEVILFSHG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: DEVILFSHG_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `devilfshg`.
pub static DEVILFSHG_DESC: RomSetDesc = RomSetDesc {
    shortname: "devilfshg",
    parent: Some("devilfsh"),
    bios: None,
    description: "Devil Fish (Galaxian hardware)",
    year: "1982",
    manufacturer: "Artic",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DEVILFSHG_REGIONS,
};

static DEVILFSHGB_REG_0_ENTRIES: &[RomEntry] = &[];

static DEVILFSHGB_REG_1_ENTRIES: &[RomEntry] = &[];

static DEVILFSHGB_REG_2_ENTRIES: &[RomEntry] = &[];

static DEVILFSHGB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DEVILFSHGB_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "dfish1.7f",
        size: 0x1000,
        crc32: 0x2AB19698,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dfish2.7h",
        size: 0x1000,
        crc32: 0x4E77F097,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dfish3.7k",
        size: 0x1000,
        crc32: 0x3F16A4C6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dfish4.7m",
        size: 0x1000,
        crc32: 0x11FC7E59,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static DEVILFSHGB_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "dfish5.1h",
        size: 0x1000,
        crc32: 0xACE6E31F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dfish6.1k",
        size: 0x1000,
        crc32: 0xD7A6C4C4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static DEVILFSHGB_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "dfish5.1h",
        size: 0x1000,
        crc32: 0xACE6E31F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dfish6.1k",
        size: 0x1000,
        crc32: 0xD7A6C4C4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static DEVILFSHGB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: DEVILFSHGB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: DEVILFSHGB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: DEVILFSHGB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: DEVILFSHGB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: DEVILFSHGB_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: DEVILFSHGB_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: DEVILFSHGB_REG_6_ENTRIES,
    },
];

static DEVILFSHGB_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1800,
        dst_region: "maincpu",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x3000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2800,
        dst_region: "maincpu",
        dst_offset: 0x1000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3000,
        dst_region: "maincpu",
        dst_offset: 0x3800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3800,
        dst_region: "maincpu",
        dst_offset: 0x1800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1000,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx2_raw",
        src_offset: 0x0,
        dst_region: "gfx2",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx2_raw",
        src_offset: 0x1000,
        dst_region: "gfx2",
        dst_offset: 0x800,
        len: 0x800,
    },
];

/// ROM set descriptor for `devilfshgb`.
pub static DEVILFSHGB_DESC: RomSetDesc = RomSetDesc {
    shortname: "devilfshgb",
    parent: Some("devilfsh"),
    bios: None,
    description: "Devil Fish (Galaxian hardware, bootleg)",
    year: "1984",
    manufacturer: "bootleg (Vision)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DEVILFSHGB_REGIONS,
};

static ZIGZAGB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "zz_d1.7l",
        size: 0x1000,
        crc32: 0x8CC08D81,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zz_d2.7k",
        size: 0x1000,
        crc32: 0x326D8D45,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zz_d4.7f",
        size: 0x1000,
        crc32: 0xA94ED92A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zz_d3.7h",
        size: 0x1000,
        crc32: 0xCE5E7A00,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static ZIGZAGB_REG_1_ENTRIES: &[RomEntry] = &[];

static ZIGZAGB_REG_2_ENTRIES: &[RomEntry] = &[];

static ZIGZAGB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "zzbpr_e9.bin",
    size: 0x20,
    crc32: 0xAA486DD0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ZIGZAGB_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "zz_6.1h",
        size: 0x1000,
        crc32: 0x780C162A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zz_5.1k",
        size: 0x1000,
        crc32: 0xF3CDFEC5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static ZIGZAGB_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "zz_6.1h",
        size: 0x1000,
        crc32: 0x780C162A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zz_5.1k",
        size: 0x1000,
        crc32: 0xF3CDFEC5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static ZIGZAGB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ZIGZAGB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ZIGZAGB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ZIGZAGB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ZIGZAGB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ZIGZAGB_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ZIGZAGB_REG_5_ENTRIES,
    },
];

static ZIGZAGB_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1000,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx2_raw",
        src_offset: 0x0,
        dst_region: "gfx2",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx2_raw",
        src_offset: 0x800,
        dst_region: "gfx2",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx2_raw",
        src_offset: 0x1000,
        dst_region: "gfx2",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx2_raw",
        src_offset: 0x1800,
        dst_region: "gfx2",
        dst_offset: 0x800,
        len: 0x800,
    },
];

/// ROM set descriptor for `zigzagb`.
pub static ZIGZAGB_DESC: RomSetDesc = RomSetDesc {
    shortname: "zigzagb",
    parent: None,
    bios: None,
    description: "Zig Zag (bootleg Dig Dug conversion on Galaxian hardware, set 1)",
    year: "1982",
    manufacturer: "bootleg (LAX)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ZIGZAGB_REGIONS,
};

static ZIGZAGB2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "z1.7l", size: 0x1000, crc32: 0x4C28349A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "zz_d2.7k",
        size: 0x1000,
        crc32: 0x326D8D45,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zz_d4.7f",
        size: 0x1000,
        crc32: 0xA94ED92A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zz_d3.7h",
        size: 0x1000,
        crc32: 0xCE5E7A00,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static ZIGZAGB2_REG_1_ENTRIES: &[RomEntry] = &[];

static ZIGZAGB2_REG_2_ENTRIES: &[RomEntry] = &[];

static ZIGZAGB2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "zzbpr_e9.bin",
    size: 0x20,
    crc32: 0xAA486DD0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ZIGZAGB2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "zz_6.1h",
        size: 0x1000,
        crc32: 0x780C162A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zz_5.1k",
        size: 0x1000,
        crc32: 0xF3CDFEC5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static ZIGZAGB2_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "zz_6.1h",
        size: 0x1000,
        crc32: 0x780C162A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zz_5.1k",
        size: 0x1000,
        crc32: 0xF3CDFEC5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static ZIGZAGB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ZIGZAGB2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ZIGZAGB2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ZIGZAGB2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ZIGZAGB2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ZIGZAGB2_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ZIGZAGB2_REG_5_ENTRIES,
    },
];

static ZIGZAGB2_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1000,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx2_raw",
        src_offset: 0x0,
        dst_region: "gfx2",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx2_raw",
        src_offset: 0x800,
        dst_region: "gfx2",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx2_raw",
        src_offset: 0x1000,
        dst_region: "gfx2",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx2_raw",
        src_offset: 0x1800,
        dst_region: "gfx2",
        dst_offset: 0x800,
        len: 0x800,
    },
];

/// ROM set descriptor for `zigzagb2`.
pub static ZIGZAGB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "zigzagb2",
    parent: Some("zigzagb"),
    bios: None,
    description: "Zig Zag (bootleg Dig Dug conversion on Galaxian hardware, set 2)",
    year: "1982",
    manufacturer: "bootleg (LAX)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ZIGZAGB2_REGIONS,
};

static GMGALAX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pcb1_pm1.bin",
        size: 0x1000,
        crc32: 0x19338C70,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pcb1_pm2.bin",
        size: 0x1000,
        crc32: 0x18DB074D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pcb1_pm3.bin",
        size: 0x1000,
        crc32: 0xABB98B1D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pcb1_pm4.bin",
        size: 0x1000,
        crc32: 0x2403C78E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pcb1_gx1.bin",
        size: 0x1000,
        crc32: 0x2FAA9F53,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pcb1_gx2.bin",
        size: 0x1000,
        crc32: 0x121C5F16,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pcb1_gx3.bin",
        size: 0x1000,
        crc32: 0x02D81A21,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static GMGALAX_REG_1_ENTRIES: &[RomEntry] = &[];

static GMGALAX_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ghostmuncher_mb7051_top.6l",
        size: 0x20,
        crc32: 0x499F4440,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxian_mb7051_bottom.6l",
        size: 0x20,
        crc32: 0x6A0C7D87,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static GMGALAX_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pcb2gfx1.bin",
        size: 0x1000,
        crc32: 0x7021BBC0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pcb2gfx3.bin",
        size: 0x1000,
        crc32: 0x089C922B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pcb2gfx2.bin",
        size: 0x1000,
        crc32: 0x51BF58EE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pcb2gfx4.bin",
        size: 0x1000,
        crc32: 0x908FD0DC,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static GMGALAX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: GMGALAX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GMGALAX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x40,
        fill_byte: 0x00,
        entries: GMGALAX_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GMGALAX_REG_3_ENTRIES,
    },
];

static GMGALAX_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1000,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x2000,
        dst_region: "gfx1",
        dst_offset: 0x2000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x2800,
        dst_region: "gfx1",
        dst_offset: 0x3000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x3000,
        dst_region: "gfx1",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x3800,
        dst_region: "gfx1",
        dst_offset: 0x3800,
        len: 0x800,
    },
];

/// ROM set descriptor for `gmgalax`.
pub static GMGALAX_DESC: RomSetDesc = RomSetDesc {
    shortname: "gmgalax",
    parent: None,
    bios: None,
    description: "Ghostmuncher Galaxian (bootleg)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GMGALAX_REGIONS,
};

static FOURPLAY_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "fourplay.bin",
    size: 0x10000,
    crc32: 0xB42B2C2C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FOURPLAY_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "graph1.bin",
        size: 0x1000,
        crc32: 0x359C0C1F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "graph2.bin",
        size: 0x1000,
        crc32: 0xB22A51C9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FOURPLAY_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FOURPLAY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FOURPLAY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: FOURPLAY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FOURPLAY_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `fourplay`.
pub static FOURPLAY_DESC: RomSetDesc = RomSetDesc {
    shortname: "fourplay",
    parent: None,
    bios: None,
    description: "Four Play",
    year: "2002",
    manufacturer: "Macro",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FOURPLAY_REGIONS,
};

static VIDEIGHT_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "videight.bin",
    size: 0x20000,
    crc32: 0x0601DB09,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static VIDEIGHT_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "v8g1.bin",
        size: 0x8000,
        crc32: 0xAF771E33,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "v8g2.bin",
        size: 0x8000,
        crc32: 0x776C34E6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static VIDEIGHT_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "v8c.bin",
    size: 0x100,
    crc32: 0xB35A6CA8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static VIDEIGHT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: VIDEIGHT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: VIDEIGHT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: VIDEIGHT_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `videight`.
pub static VIDEIGHT_DESC: RomSetDesc = RomSetDesc {
    shortname: "videight",
    parent: None,
    bios: None,
    description: "Video Eight",
    year: "2001",
    manufacturer: "Macro",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VIDEIGHT_REGIONS,
};

static MOONCRST_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mc1", size: 0x800, crc32: 0x7D954A7A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "mc2", size: 0x800, crc32: 0x44BB7CFA, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "mc3", size: 0x800, crc32: 0x9C412104, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "mc4", size: 0x800, crc32: 0x7E9B1AB5, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry {
        name: "mc5.7r",
        size: 0x800,
        crc32: 0x16C759AF,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc6.8d",
        size: 0x800,
        crc32: 0x69BCAFDB,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc7.8e",
        size: 0x800,
        crc32: 0xB50DBC46,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "mc8", size: 0x800, crc32: 0x18CA312B, offset: 0x3800, flags: RomFlags::NONE },
];

static MOONCRST_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mcs_b", size: 0x800, crc32: 0xFB0F1F81, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mcs_d",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_a",
        size: 0x800,
        crc32: 0x631EBB5A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONCRST_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRST_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRST_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRST_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRST_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mooncrst`.
pub static MOONCRST_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrst",
    parent: None,
    bios: None,
    description: "Moon Cresta (Nichibutsu)",
    year: "1980",
    manufacturer: "Nichibutsu",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRST_REGIONS,
};

static MOONCRSTUK_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mc1", size: 0x800, crc32: 0x7D954A7A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "mc2", size: 0x800, crc32: 0x44BB7CFA, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "mc3", size: 0x800, crc32: 0x9C412104, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "mc4", size: 0x800, crc32: 0x7E9B1AB5, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry {
        name: "mc5.7r",
        size: 0x800,
        crc32: 0x16C759AF,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc6.8d",
        size: 0x800,
        crc32: 0x69BCAFDB,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc7.8e",
        size: 0x800,
        crc32: 0xB50DBC46,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8_uk.bin",
        size: 0x800,
        crc32: 0xCE727AD4,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTUK_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mcs_b", size: 0x800, crc32: 0xFB0F1F81, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mcs_d",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_a",
        size: 0x800,
        crc32: 0x631EBB5A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTUK_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRSTUK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRSTUK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRSTUK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRSTUK_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mooncrstuk`.
pub static MOONCRSTUK_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrstuk",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (Nichibutsu UK)",
    year: "1980",
    manufacturer: "Nichibutsu UK",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRSTUK_REGIONS,
};

static MOONCRSTUKU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "smc1f", size: 0x800, crc32: 0x389CA0D6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "smc2f",
        size: 0x800,
        crc32: 0x410AB430,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "smc3f",
        size: 0x800,
        crc32: 0xA6B4144B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "smc4f",
        size: 0x800,
        crc32: 0x4CC046FE,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "smc5f",
        size: 0x800,
        crc32: 0x06D378A6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "smc6f",
        size: 0x800,
        crc32: 0x6E84A927,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "smc7f",
        size: 0x800,
        crc32: 0xB45AF1E8,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "smc8f_uk",
        size: 0x800,
        crc32: 0xB968B2FF,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTUKU_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mcs_b", size: 0x800, crc32: 0xFB0F1F81, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mcs_d",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_a",
        size: 0x800,
        crc32: 0x631EBB5A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTUKU_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRSTUKU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRSTUKU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRSTUKU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRSTUKU_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mooncrstuku`.
pub static MOONCRSTUKU_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrstuku",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (Nichibutsu UK, unencrypted)",
    year: "1980",
    manufacturer: "Nichibutsu UK",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRSTUKU_REGIONS,
};

static MOONCRSTU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mcue_mc1.bin",
        size: 0x800,
        crc32: 0x2FF840D1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcue_mc2.bin",
        size: 0x800,
        crc32: 0x44BB7CFA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcue_mc3.bin",
        size: 0x800,
        crc32: 0x9C412104,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcue_mc4.bin",
        size: 0x800,
        crc32: 0x7E9B1AB5,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcue_mc5.bin",
        size: 0x800,
        crc32: 0x16C759AF,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcue_mc6.bin",
        size: 0x800,
        crc32: 0x69BCAFDB,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcue_mc7.bin",
        size: 0x800,
        crc32: 0xB50DBC46,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcue_mc8.bin",
        size: 0x800,
        crc32: 0x414678B4,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTU_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mcs_b", size: 0x800, crc32: 0xFB0F1F81, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mcs_d",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_a",
        size: 0x800,
        crc32: 0x631EBB5A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTU_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRSTU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRSTU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRSTU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRSTU_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mooncrstu`.
pub static MOONCRSTU_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrstu",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (Nichibutsu USA, encrypted)",
    year: "1980",
    manufacturer: "Nichibutsu USA",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRSTU_REGIONS,
};

static MOONCRSTUU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "smc1f", size: 0x800, crc32: 0x389CA0D6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "smc2f",
        size: 0x800,
        crc32: 0x410AB430,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "smc3f",
        size: 0x800,
        crc32: 0xA6B4144B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "smc4f",
        size: 0x800,
        crc32: 0x4CC046FE,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "e5", size: 0x800, crc32: 0x06D378A6, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry {
        name: "bepr199",
        size: 0x800,
        crc32: 0x6E84A927,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "e7", size: 0x800, crc32: 0xB45AF1E8, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry {
        name: "smc8f",
        size: 0x800,
        crc32: 0xF42164C5,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTUU_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mcs_b", size: 0x800, crc32: 0xFB0F1F81, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mcs_d",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_a",
        size: 0x800,
        crc32: 0x631EBB5A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTUU_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRSTUU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRSTUU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRSTUU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRSTUU_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mooncrstuu`.
pub static MOONCRSTUU_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrstuu",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (Nichibutsu USA, unencrypted)",
    year: "1980",
    manufacturer: "Nichibutsu USA",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRSTUU_REGIONS,
};

static MOONCRSTO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mc1.7d", size: 0x800, crc32: 0x92A86AAC, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mc2.7e",
        size: 0x800,
        crc32: 0x438C2B4B,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc3.7j",
        size: 0x800,
        crc32: 0x67E3D21D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc4.7p",
        size: 0x800,
        crc32: 0xF4DB39F6,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc5.7r",
        size: 0x800,
        crc32: 0x16C759AF,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc6.8d",
        size: 0x800,
        crc32: 0x69BCAFDB,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc7.8e",
        size: 0x800,
        crc32: 0xB50DBC46,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc8.8h",
        size: 0x800,
        crc32: 0x7E2B1928,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mcs_b", size: 0x800, crc32: 0xFB0F1F81, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mcs_d",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_a",
        size: 0x800,
        crc32: 0x631EBB5A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTO_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRSTO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRSTO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRSTO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRSTO_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mooncrsto`.
pub static MOONCRSTO_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrsto",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (Nichibutsu, old rev)",
    year: "1980",
    manufacturer: "Nichibutsu",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRSTO_REGIONS,
};

static MOONCRSTG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "epr194", size: 0x800, crc32: 0x0E5582B1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "epr195",
        size: 0x800,
        crc32: 0x12CB201B,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr196",
        size: 0x800,
        crc32: 0x18255614,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr197",
        size: 0x800,
        crc32: 0x05AC1466,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr198",
        size: 0x800,
        crc32: 0xC28A2E8F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr199",
        size: 0x800,
        crc32: 0x5A4571DE,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr200",
        size: 0x800,
        crc32: 0xB7C85BF1,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr201",
        size: 0x800,
        crc32: 0x2CABA07F,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "epr203", size: 0x800, crc32: 0xBE26B561, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mcs_d",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr202",
        size: 0x800,
        crc32: 0x26C7E800,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRSTG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRSTG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRSTG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRSTG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mooncrstg`.
pub static MOONCRSTG_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrstg",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (Gremlin)",
    year: "1980",
    manufacturer: "Nichibutsu (Gremlin license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRSTG_REGIONS,
};

static MOONCRSTS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mcs1.bin",
        size: 0x800,
        crc32: 0x322859E6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs2.bin",
        size: 0x800,
        crc32: 0x463DE381,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs3.bin",
        size: 0x800,
        crc32: 0x29A2B0AB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs4.bin",
        size: 0x800,
        crc32: 0x4C6A5A6D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs5.bin",
        size: 0x800,
        crc32: 0x06D378A6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs6.bin",
        size: 0x800,
        crc32: 0x6E84A927,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs7.bin",
        size: 0x800,
        crc32: 0xB45AF1E8,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs8.bin",
        size: 0x800,
        crc32: 0x699197DD,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mcs_b.bin",
        size: 0x800,
        crc32: 0xBF14074E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_d.bin",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_a.bin",
        size: 0x800,
        crc32: 0x2705A395,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c.bin",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRSTS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRSTS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRSTS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRSTS_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mooncrsts`.
pub static MOONCRSTS_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrsts",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (SNK)",
    year: "1980",
    manufacturer: "Nichibutsu (SNK license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRSTS_REGIONS,
};

static EAGLE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "e1", size: 0x800, crc32: 0x224C9526, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "e2", size: 0x800, crc32: 0xCC538EBD, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "f03.bin",
        size: 0x800,
        crc32: 0x29A2B0AB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f04.bin",
        size: 0x800,
        crc32: 0x4C6A5A6D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "e5", size: 0x800, crc32: 0x06D378A6, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "e6", size: 0x800, crc32: 0x0DEA20D5, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "e7", size: 0x800, crc32: 0xB45AF1E8, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "e8", size: 0x800, crc32: 0xC437A876, offset: 0x3800, flags: RomFlags::NONE },
];

static EAGLE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "e10", size: 0x800, crc32: 0x40CE58BF, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "e9", size: 0x800, crc32: 0xBA664099, offset: 0x1000, flags: RomFlags::NONE },
];

static EAGLE_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EAGLE_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "e12", size: 0x800, crc32: 0x628FDEED, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "e11", size: 0x800, crc32: 0xEE4EC5FD, offset: 0x800, flags: RomFlags::NONE },
];

static EAGLE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: EAGLE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: EAGLE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: EAGLE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: EAGLE_REG_3_ENTRIES,
    },
];

static EAGLE_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `eagle`.
pub static EAGLE_DESC: RomSetDesc = RomSetDesc {
    shortname: "eagle",
    parent: Some("mooncrst"),
    bios: None,
    description: "Eagle (set 1)",
    year: "1980",
    manufacturer: "Nichibutsu (Centuri license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EAGLE_REGIONS,
};

static EAGLE2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "e1.7f", size: 0x800, crc32: 0x45AAB7A3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "e2", size: 0x800, crc32: 0xCC538EBD, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "f03.bin",
        size: 0x800,
        crc32: 0x29A2B0AB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f04.bin",
        size: 0x800,
        crc32: 0x4C6A5A6D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "e5", size: 0x800, crc32: 0x06D378A6, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry {
        name: "e6.6",
        size: 0x800,
        crc32: 0x9F09F8C6,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "e7", size: 0x800, crc32: 0xB45AF1E8, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "e8", size: 0x800, crc32: 0xC437A876, offset: 0x3800, flags: RomFlags::NONE },
];

static EAGLE2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "e10.2", size: 0x800, crc32: 0x25B38EBD, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "e9", size: 0x800, crc32: 0xBA664099, offset: 0x1000, flags: RomFlags::NONE },
];

static EAGLE2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EAGLE2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "e12", size: 0x800, crc32: 0x628FDEED, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "e11", size: 0x800, crc32: 0xEE4EC5FD, offset: 0x800, flags: RomFlags::NONE },
];

static EAGLE2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: EAGLE2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: EAGLE2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: EAGLE2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: EAGLE2_REG_3_ENTRIES,
    },
];

static EAGLE2_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `eagle2`.
pub static EAGLE2_DESC: RomSetDesc = RomSetDesc {
    shortname: "eagle2",
    parent: Some("mooncrst"),
    bios: None,
    description: "Eagle (set 2)",
    year: "1980",
    manufacturer: "Nichibutsu (Centuri license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EAGLE2_REGIONS,
};

static EAGLE3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "e1", size: 0x800, crc32: 0x224C9526, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "e2", size: 0x800, crc32: 0xCC538EBD, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "f03.bin",
        size: 0x800,
        crc32: 0x29A2B0AB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f04.bin",
        size: 0x800,
        crc32: 0x4C6A5A6D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "e5", size: 0x800, crc32: 0x06D378A6, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "e6", size: 0x800, crc32: 0x0DEA20D5, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "e7", size: 0x800, crc32: 0xB45AF1E8, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "e8", size: 0x800, crc32: 0xC437A876, offset: 0x3800, flags: RomFlags::NONE },
];

static EAGLE3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "e10a", size: 0x800, crc32: 0xE3C63D4C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "e9a", size: 0x800, crc32: 0x59429E47, offset: 0x1000, flags: RomFlags::NONE },
];

static EAGLE3_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EAGLE3_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "e12", size: 0x800, crc32: 0x628FDEED, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "e11", size: 0x800, crc32: 0xEE4EC5FD, offset: 0x800, flags: RomFlags::NONE },
];

static EAGLE3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: EAGLE3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: EAGLE3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: EAGLE3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: EAGLE3_REG_3_ENTRIES,
    },
];

static EAGLE3_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `eagle3`.
pub static EAGLE3_DESC: RomSetDesc = RomSetDesc {
    shortname: "eagle3",
    parent: Some("mooncrst"),
    bios: None,
    description: "Eagle (set 3)",
    year: "1980",
    manufacturer: "Nichibutsu (Centuri license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EAGLE3_REGIONS,
};

static MOONCRSB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bepr194",
        size: 0x800,
        crc32: 0x6A23EC6D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bepr195",
        size: 0x800,
        crc32: 0xEE262FF2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f03.bin",
        size: 0x800,
        crc32: 0x29A2B0AB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f04.bin",
        size: 0x800,
        crc32: 0x4C6A5A6D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "e5", size: 0x800, crc32: 0x06D378A6, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry {
        name: "bepr199",
        size: 0x800,
        crc32: 0x6E84A927,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "e7", size: 0x800, crc32: 0xB45AF1E8, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry {
        name: "bepr201",
        size: 0x800,
        crc32: 0x66DA55D5,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "epr203", size: 0x800, crc32: 0xBE26B561, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mcs_d",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr202",
        size: 0x800,
        crc32: 0x26C7E800,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRSB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRSB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRSB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRSB_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mooncrsb`.
pub static MOONCRSB_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrsb",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (bootleg set 1)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRSB_REGIONS,
};

static MOONCRS2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "f8.bin", size: 0x800, crc32: 0xD36003E5, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "bepr195",
        size: 0x800,
        crc32: 0xEE262FF2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f03.bin",
        size: 0x800,
        crc32: 0x29A2B0AB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f04.bin",
        size: 0x800,
        crc32: 0x4C6A5A6D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "e5", size: 0x800, crc32: 0x06D378A6, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry {
        name: "bepr199",
        size: 0x800,
        crc32: 0x6E84A927,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "e7", size: 0x800, crc32: 0xB45AF1E8, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry {
        name: "m7.bin",
        size: 0x800,
        crc32: 0x957EE078,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCRS2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1h_1_10.bin",
        size: 0x800,
        crc32: 0x528DA705,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1k_1_11.bin",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MOONCRS2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRS2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "12.chr", size: 0x800, crc32: 0x5A4B17EA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "11.chr",
        size: 0x800,
        crc32: 0xE0EDCCBD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MOONCRS2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRS2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRS2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRS2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MOONCRS2_REG_3_ENTRIES,
    },
];

static MOONCRS2_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `mooncrs2`.
pub static MOONCRS2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrs2",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (bootleg set 2)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRS2_REGIONS,
};

static MOONCRS3_REG_0_ENTRIES: &[RomEntry] = &[];

static MOONCRS3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "o.1h", size: 0x800, crc32: 0x528DA705, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p.1k",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MOONCRS3_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRS3_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "b1.7f", size: 0x1000, crc32: 0x0B28CD8A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b2.7h",
        size: 0x1000,
        crc32: 0x74A6F0CA,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3.7j",
        size: 0x1000,
        crc32: 0xEEB34CC9,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b4.7k",
        size: 0x1000,
        crc32: 0x714330E5,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MOONCRS3_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "q.1h", size: 0x800, crc32: 0x5A4B17EA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "r.1k", size: 0x800, crc32: 0xE0EDCCBD, offset: 0x800, flags: RomFlags::NONE },
];

static MOONCRS3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRS3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRS3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRS3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MOONCRS3_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MOONCRS3_REG_4_ENTRIES,
    },
];

static MOONCRS3_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1800,
        dst_region: "maincpu",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x1000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2800,
        dst_region: "maincpu",
        dst_offset: 0x3000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3000,
        dst_region: "maincpu",
        dst_offset: 0x1800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3800,
        dst_region: "maincpu",
        dst_offset: 0x3800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `mooncrs3`.
pub static MOONCRS3_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrs3",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (bootleg set 3)",
    year: "1980",
    manufacturer: "bootleg (Jeutel)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRS3_REGIONS,
};

static MOONCRS4_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mooncrs4.7k",
        size: 0x1000,
        crc32: 0x5E201041,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mooncrs4.7j",
        size: 0x1000,
        crc32: 0x8DE07C8E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mooncrs4.7h",
        size: 0x1000,
        crc32: 0x888C6D61,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mooncrs4.7f",
        size: 0x1000,
        crc32: 0x492F9B01,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MOONCRS4_REG_1_ENTRIES: &[RomEntry] = &[];

static MOONCRS4_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRS4_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mooncrs4.1h",
        size: 0x1000,
        crc32: 0xF508A7A5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mooncrs4.1k",
        size: 0x1000,
        crc32: 0x9B549313,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MOONCRS4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MOONCRS4_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRS4_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRS4_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRS4_REG_3_ENTRIES,
    },
];

static MOONCRS4_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1000,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1200,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1400,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1600,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x1000,
        len: 0x800,
    },
];

/// ROM set descriptor for `mooncrs4`.
pub static MOONCRS4_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrs4",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Crest (bootleg of Moon Cresta)",
    year: "1980",
    manufacturer: "bootleg (SG-Florence)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRS4_REGIONS,
};

static MOONCRS5_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "f_r_a.bin",
        size: 0x800,
        crc32: 0x73CD07CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f_f_a.bin",
        size: 0x800,
        crc32: 0xEE262FF2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f_f_b.bin",
        size: 0x800,
        crc32: 0x29A2B0AB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f_r_c.bin",
        size: 0x800,
        crc32: 0x4C6A5A6D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f_r_d.bin",
        size: 0x800,
        crc32: 0x06D378A6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f_f_e.bin",
        size: 0x800,
        crc32: 0x6E84A927,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f_f_f.bin",
        size: 0x800,
        crc32: 0xB45AF1E8,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f_r_f.bin",
        size: 0x800,
        crc32: 0x2D36A3E6,
        offset: 0x3800,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "m7.bin",
        size: 0x800,
        crc32: 0x957EE078,
        offset: 0x3800,
        flags: RomFlags::BAD_DUMP,
    },
];

static MOONCRS5_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "r_r_a.bin",
        size: 0x800,
        crc32: 0x528DA705,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r_r_b.bin",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MOONCRS5_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRS5_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "r_f_a.bin",
        size: 0x800,
        crc32: 0x5A4B17EA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r_f_b.bin",
        size: 0x800,
        crc32: 0xE0EDCCBD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MOONCRS5_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRS5_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRS5_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRS5_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MOONCRS5_REG_3_ENTRIES,
    },
];

static MOONCRS5_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `mooncrs5`.
pub static MOONCRS5_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrs5",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (bootleg set 4)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRS5_REGIONS,
};

static FANTAZIA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "f01.bin",
        size: 0x800,
        crc32: 0xD3E23863,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f02.bin",
        size: 0x800,
        crc32: 0x63FA4149,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f03.bin",
        size: 0x800,
        crc32: 0x29A2B0AB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f04.bin",
        size: 0x800,
        crc32: 0x4C6A5A6D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f09.bin",
        size: 0x800,
        crc32: 0x75FD5CA1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f10.bin",
        size: 0x800,
        crc32: 0xE4DA2DD4,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f11.bin",
        size: 0x800,
        crc32: 0x42869646,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f12.bin",
        size: 0x800,
        crc32: 0xA48D7FB0,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static FANTAZIA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1h_1_10.bin",
        size: 0x800,
        crc32: 0x528DA705,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_d",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1k_1_11.bin",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static FANTAZIA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "fantazia.clr",
    size: 0x20,
    crc32: 0xA84FF0AF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FANTAZIA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: FANTAZIA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: FANTAZIA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FANTAZIA_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `fantazia`.
pub static FANTAZIA_DESC: RomSetDesc = RomSetDesc {
    shortname: "fantazia",
    parent: Some("mooncrst"),
    bios: None,
    description: "Fantazia (bootleg?)",
    year: "1980",
    manufacturer: "bootleg (Subelectro)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FANTAZIA_REGIONS,
};

static SPCTBIRD_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tssa-7f",
        size: 0x800,
        crc32: 0x45AAB7A3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tssa-7h",
        size: 0x800,
        crc32: 0x8B328F48,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tssa-7k",
        size: 0x800,
        crc32: 0x29A2B0AB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tssa-7m",
        size: 0x800,
        crc32: 0x99C9166D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tssa-5",
        size: 0x800,
        crc32: 0x797B6261,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tssa-6",
        size: 0x800,
        crc32: 0x4825692C,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tssa-7",
        size: 0x800,
        crc32: 0xB45AF1E8,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tssa-8",
        size: 0x800,
        crc32: 0xC9B77B85,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SPCTBIRD_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "tssb-2", size: 0x800, crc32: 0x7D23E1F2, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "tssb-1",
        size: 0x800,
        crc32: 0x9B9267C3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SPCTBIRD_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SPCTBIRD_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "tssb-4", size: 0x800, crc32: 0xE4977833, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "tssb-3",
        size: 0x800,
        crc32: 0x5CA5E233,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SPCTBIRD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SPCTBIRD_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SPCTBIRD_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SPCTBIRD_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SPCTBIRD_REG_3_ENTRIES,
    },
];

static SPCTBIRD_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `spctbird`.
pub static SPCTBIRD_DESC: RomSetDesc = RomSetDesc {
    shortname: "spctbird",
    parent: Some("mooncrst"),
    bios: None,
    description: "Space Thunderbird",
    year: "1981?",
    manufacturer: "bootleg (Fortrek)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPCTBIRD_REGIONS,
};

static SMOONCRS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "927", size: 0x800, crc32: 0x55C5B994, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "928a", size: 0x800, crc32: 0x77AE26D3, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "929", size: 0x800, crc32: 0x716EAA10, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "930", size: 0x800, crc32: 0xCEA864F2, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "931", size: 0x800, crc32: 0x702C5F51, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry {
        name: "932a",
        size: 0x800,
        crc32: 0xE6A2039F,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "933", size: 0x800, crc32: 0x73783CEE, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "934", size: 0x800, crc32: 0xC1A14AA2, offset: 0x3800, flags: RomFlags::NONE },
];

static SMOONCRS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "epr203", size: 0x800, crc32: 0xBE26B561, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mcs_d",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr202",
        size: 0x800,
        crc32: 0x26C7E800,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static SMOONCRS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SMOONCRS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SMOONCRS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SMOONCRS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SMOONCRS_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `smooncrs`.
pub static SMOONCRS_DESC: RomSetDesc = RomSetDesc {
    shortname: "smooncrs",
    parent: Some("mooncrst"),
    bios: None,
    description: "Super Moon Cresta (Gremlin, bootleg)",
    year: "1980?",
    manufacturer: "bootleg (Gremlin)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SMOONCRS_REGIONS,
};

static METEORA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mr02.6", size: 0x800, crc32: 0x55C5B994, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mr01.5",
        size: 0x800,
        crc32: 0x0F08057E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr03.13",
        size: 0x800,
        crc32: 0x716EAA10,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr04.14",
        size: 0x800,
        crc32: 0xCEA864F2,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr05.18",
        size: 0x800,
        crc32: 0x702C5F51,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr06.19",
        size: 0x800,
        crc32: 0xD2A740B2,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr07.26",
        size: 0x800,
        crc32: 0x73783CEE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr08.27",
        size: 0x800,
        crc32: 0xC1A14AA2,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static METEORA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mr10.38",
        size: 0x800,
        crc32: 0x528DA705,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr09.37",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr11.20",
        size: 0x800,
        crc32: 0xE0EDCCBD,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static METEORA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mr13.31",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static METEORA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mr12.21",
    size: 0x800,
    crc32: 0x5A4B17EA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static METEORA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: METEORA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: METEORA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: METEORA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: METEORA_REG_3_ENTRIES,
    },
];

static METEORA_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
];

/// ROM set descriptor for `meteora`.
pub static METEORA_DESC: RomSetDesc = RomSetDesc {
    shortname: "meteora",
    parent: Some("mooncrst"),
    bios: None,
    description: "Meteor (Alca bootleg of Moon Cresta)",
    year: "1980?",
    manufacturer: "bootleg (Alca)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: METEORA_REGIONS,
};

static MOONCRSTSO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x800, crc32: 0x0357AB1A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x800,
        crc32: 0xCF6E78F5,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x800,
        crc32: 0x716EAA10,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x800,
        crc32: 0xCEA864F2,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x800,
        crc32: 0x32CD9ADC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x800,
        crc32: 0xF0230048,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x800,
        crc32: 0x73783CEE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x800,
        crc32: 0x1644965A,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTSO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "epr203", size: 0x800, crc32: 0xBE26B561, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mcs_d",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr202",
        size: 0x800,
        crc32: 0x26C7E800,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSTSO_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRSTSO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRSTSO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRSTSO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRSTSO_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mooncrstso`.
pub static MOONCRSTSO_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrstso",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (SegaSA / Sonic)",
    year: "1980",
    manufacturer: "bootleg (Sonic)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRSTSO_REGIONS,
};

static MOONCPTC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mc1.bin",
        size: 0x800,
        crc32: 0x16F17CD5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc2.bin",
        size: 0x800,
        crc32: 0xE2128805,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc3.bin",
        size: 0x800,
        crc32: 0x716EAA10,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc4.bin",
        size: 0x800,
        crc32: 0xBD45CD8F,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc5.bin",
        size: 0x800,
        crc32: 0x9A1E0528,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc6.bin",
        size: 0x800,
        crc32: 0xF0230048,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc7.bin",
        size: 0x800,
        crc32: 0xEAFD4D02,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc8.bin",
        size: 0x800,
        crc32: 0xCCEE32F8,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCPTC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mc12.bin",
        size: 0x800,
        crc32: 0x528DA705,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc11.bin",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MOONCPTC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCPTC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mc14.bin",
        size: 0x800,
        crc32: 0x5A4B17EA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc13.bin",
        size: 0x800,
        crc32: 0xE0EDCCBD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MOONCPTC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCPTC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCPTC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCPTC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MOONCPTC_REG_3_ENTRIES,
    },
];

static MOONCPTC_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `mooncptc`.
pub static MOONCPTC_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncptc",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (Petaco S.A. Spanish bootleg)",
    year: "1980?",
    manufacturer: "bootleg (Petaco S.A.)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCPTC_REGIONS,
};

static MOUNCRST_REG_0_ENTRIES: &[RomEntry] = &[];

static MOUNCRST_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "k.1h", size: 0x800, crc32: 0x528DA705, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "l.1k",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MOUNCRST_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOUNCRST_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "w.7f", size: 0x1000, crc32: 0xB8EF3A6B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "x.7h",
        size: 0x1000,
        crc32: 0xB878F354,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "y.7j",
        size: 0x1000,
        crc32: 0x021762F4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z.7k",
        size: 0x1000,
        crc32: 0xF249AE30,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MOUNCRST_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "m.1h", size: 0x800, crc32: 0x5A4B17EA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "n.1k", size: 0x800, crc32: 0xE0EDCCBD, offset: 0x800, flags: RomFlags::NONE },
];

static MOUNCRST_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOUNCRST_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOUNCRST_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOUNCRST_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MOUNCRST_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MOUNCRST_REG_4_ENTRIES,
    },
];

static MOUNCRST_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1800,
        dst_region: "maincpu",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x1000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2800,
        dst_region: "maincpu",
        dst_offset: 0x3000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3000,
        dst_region: "maincpu",
        dst_offset: 0x1800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3800,
        dst_region: "maincpu",
        dst_offset: 0x3800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `mouncrst`.
pub static MOUNCRST_DESC: RomSetDesc = RomSetDesc {
    shortname: "mouncrst",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moune Creste (Jeutel French bootleg of Moon Cresta)",
    year: "1980?",
    manufacturer: "bootleg (Jeutel)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOUNCRST_REGIONS,
};

static SIRIO2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sirio2_1.bin",
        size: 0x800,
        crc32: 0x1E6A4B49,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sirio2_2.bin",
        size: 0x800,
        crc32: 0x0B316F33,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sirio2_3.bin",
        size: 0x800,
        crc32: 0x716EAA10,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sirio2_4.bin",
        size: 0x800,
        crc32: 0x73D0B1F2,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sirio2_5.bin",
        size: 0x800,
        crc32: 0x413A836A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sirio2_6.bin",
        size: 0x800,
        crc32: 0x2A9C3F13,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sirio2_7.bin",
        size: 0x800,
        crc32: 0xEAFD4D02,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sirio2_8.bin",
        size: 0x800,
        crc32: 0x6E614BD6,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SIRIO2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sirio2_f2.bin",
        size: 0x800,
        crc32: 0x528DA705,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sirio2_f1.bin",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SIRIO2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sirio2_im5610.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SIRIO2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sirio2_f4.bin",
        size: 0x800,
        crc32: 0x5A4B17EA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sirio2_f3.bin",
        size: 0x800,
        crc32: 0xE0EDCCBD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SIRIO2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SIRIO2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SIRIO2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SIRIO2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SIRIO2_REG_3_ENTRIES,
    },
];

static SIRIO2_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `sirio2`.
pub static SIRIO2_DESC: RomSetDesc = RomSetDesc {
    shortname: "sirio2",
    parent: Some("mooncrst"),
    bios: None,
    description: "Sirio II (Calfesa S.L. Spanish bootleg of Moon Cresta)",
    year: "1980?",
    manufacturer: "bootleg (Calfesa S.L.)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SIRIO2_REGIONS,
};

static ATAQANDR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ataque_androide_1.bin",
        size: 0x800,
        crc32: 0x1E6A4B49,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ataque_androide_2.bin",
        size: 0x800,
        crc32: 0x382F5E37,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ataque_androide_3.bin",
        size: 0x800,
        crc32: 0x716EAA10,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ataque_androide_4.bin",
        size: 0x800,
        crc32: 0x73D0B1F2,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ataque_androide_5.bin",
        size: 0x800,
        crc32: 0x413A836A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ataque_androide_6.bin",
        size: 0x800,
        crc32: 0x2A9C3F13,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ataque_androide_7.bin",
        size: 0x800,
        crc32: 0xEAFD4D02,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ataque_androide_8.bin",
        size: 0x800,
        crc32: 0x6E614BD6,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static ATAQANDR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ataque_androide_d.bin",
        size: 0x800,
        crc32: 0x528DA705,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ataque_androide_b.bin",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static ATAQANDR_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ataque_androide_p.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ATAQANDR_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ataque_androide_c.bin",
        size: 0x800,
        crc32: 0x5A4B17EA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ataque_androide_a.bin",
        size: 0x800,
        crc32: 0xE0EDCCBD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ATAQANDR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: ATAQANDR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ATAQANDR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ATAQANDR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ATAQANDR_REG_3_ENTRIES,
    },
];

static ATAQANDR_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `ataqandr`.
pub static ATAQANDR_DESC: RomSetDesc = RomSetDesc {
    shortname: "ataqandr",
    parent: Some("mooncrst"),
    bios: None,
    description: "Ataque Androide - Moon Cresta (FAR S.A. Spanish bootleg)",
    year: "1980?",
    manufacturer: "bootleg (FAR S.A.)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ATAQANDR_REGIONS,
};

static MUTACION_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mutacion_i.4",
        size: 0x1000,
        crc32: 0x78290F7E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mutacion_i.3",
        size: 0x1000,
        crc32: 0xC47A4D04,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "mutacion_i.2",
        size: 0x1000,
        crc32: 0xF6121DA2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mutacion_i.1",
        size: 0x1000,
        crc32: 0xB622B601,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MUTACION_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mutacion_i.f2",
        size: 0x800,
        crc32: 0x91664E98,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mutacion_i.f1",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MUTACION_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTACION_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mutacion_i.f4",
        size: 0x800,
        crc32: 0x5A4B17EA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mutacion_i.f3",
        size: 0x800,
        crc32: 0xE0EDCCBD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MUTACION_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MUTACION_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MUTACION_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MUTACION_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MUTACION_REG_3_ENTRIES,
    },
];

static MUTACION_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `mutacion`.
pub static MUTACION_DESC: RomSetDesc = RomSetDesc {
    shortname: "mutacion",
    parent: Some("mooncrst"),
    bios: None,
    description: "Mutacion (Explomatic Spanish bootleg of Moon Cresta)",
    year: "1980?",
    manufacturer: "bootleg (Explomatic)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MUTACION_REGIONS,
};

static SSTARCRS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ss1", size: 0x800, crc32: 0x2FF72897, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "ss2", size: 0x800, crc32: 0x565E7880, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "ss3", size: 0x800, crc32: 0xA1939DEF, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "ss4", size: 0x800, crc32: 0xA332E012, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "ss5", size: 0x800, crc32: 0xB9E58453, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "ss6", size: 0x800, crc32: 0x7CBB5BC8, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "ss7", size: 0x800, crc32: 0x57713B91, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "ss8", size: 0x800, crc32: 0xC857E898, offset: 0x3800, flags: RomFlags::NONE },
];

static SSTARCRS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ss10", size: 0x800, crc32: 0x2A95B8EA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "ss9", size: 0x800, crc32: 0x3661E084, offset: 0x1000, flags: RomFlags::NONE },
];

static SSTARCRS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SSTARCRS_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ss12", size: 0x800, crc32: 0xB92C4C30, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "ss11", size: 0x800, crc32: 0x95613048, offset: 0x800, flags: RomFlags::NONE },
];

static SSTARCRS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SSTARCRS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SSTARCRS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SSTARCRS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SSTARCRS_REG_3_ENTRIES,
    },
];

static SSTARCRS_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `sstarcrs`.
pub static SSTARCRS_DESC: RomSetDesc = RomSetDesc {
    shortname: "sstarcrs",
    parent: Some("mooncrst"),
    bios: None,
    description: "Super Star Crest",
    year: "1980?",
    manufacturer: "bootleg (Taito do Brasil)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SSTARCRS_REGIONS,
};

static MOONCMW_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "60.1x", size: 0x800, crc32: 0x322859E6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "61.2x",
        size: 0x800,
        crc32: 0xC249902D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "62.3x",
        size: 0x800,
        crc32: 0x29A2B0AB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "63.4x",
        size: 0x800,
        crc32: 0x4C6A5A6D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "64.5x",
        size: 0x800,
        crc32: 0x06D378A6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "65.6x",
        size: 0x800,
        crc32: 0x6E84A927,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "66.7x",
        size: 0x800,
        crc32: 0xF23CD8CE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "67.8x",
        size: 0x800,
        crc32: 0x66DA55D5,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCMW_REG_1_ENTRIES: &[RomEntry] = &[];

static MOONCMW_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom-sn74s288n-71.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCMW_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "68.1h", size: 0x1000, crc32: 0x78663D86, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "69.1k",
        size: 0x1000,
        crc32: 0x162C50D3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MOONCMW_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCMW_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCMW_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCMW_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCMW_REG_3_ENTRIES,
    },
];

static MOONCMW_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1000,
        dst_region: "gfx1",
        dst_offset: 0x1000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1a00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1c00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1e00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `mooncmw`.
pub static MOONCMW_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncmw",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon War (bootleg of Moon Cresta)",
    year: "198?",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCMW_REGIONS,
};

static STARFGMC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sei-sf-a2.bin",
        size: 0x800,
        crc32: 0x322859E6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sei-sf-a1.bin",
        size: 0x800,
        crc32: 0x7FED0654,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sei-sf-b2.bin",
        size: 0x800,
        crc32: 0x935F7435,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sei-sf-c1.bin",
        size: 0x800,
        crc32: 0x29D54869,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sei-sf-d1.bin",
        size: 0x800,
        crc32: 0x9126CCA6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sei-sf-e2.bin",
        size: 0x800,
        crc32: 0x9D394261,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sei-sf-f2.bin",
        size: 0x800,
        crc32: 0x94F161DD,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sei-sf-f1.bin",
        size: 0x800,
        crc32: 0x6CED7F80,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static STARFGMC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sei-sf-jh2.bin",
        size: 0x800,
        crc32: 0x8EDBA3CD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sei-sf-jh3.bin",
        size: 0x800,
        crc32: 0xF5A871A9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sei-sf-lk2.bin",
        size: 0x800,
        crc32: 0x44B0F06A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sei-sf-lk3.bin",
        size: 0x800,
        crc32: 0x773B1EE6,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static STARFGMC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom-sn74s288n-71.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STARFGMC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: STARFGMC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: STARFGMC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STARFGMC_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `starfgmc`.
pub static STARFGMC_DESC: RomSetDesc = RomSetDesc {
    shortname: "starfgmc",
    parent: Some("mooncrst"),
    bios: None,
    description: "Starfighter (bootleg of Moon Cresta)",
    year: "198?",
    manufacturer: "bootleg (Samyra Engineering)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STARFGMC_REGIONS,
};

static SPCDRAG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a.bin", size: 0x800, crc32: 0x38CC9839, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b.bin",
        size: 0x800,
        crc32: 0x419FA8D6,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c.bin",
        size: 0x800,
        crc32: 0xA1939DEF,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d.bin",
        size: 0x800,
        crc32: 0xCBCF17C5,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "em.bin",
        size: 0x800,
        crc32: 0xEB81C19C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fm.bin",
        size: 0x800,
        crc32: 0x757B7672,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g.bin",
        size: 0x800,
        crc32: 0x57713B91,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h.bin",
        size: 0x800,
        crc32: 0x159AD847,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SPCDRAG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "203.bin",
        size: 0x800,
        crc32: 0xA2E82527,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "172.bin",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "202.bin",
        size: 0x800,
        crc32: 0x80C3AD74,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "171.bin",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static SPCDRAG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SPCDRAG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SPCDRAG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SPCDRAG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SPCDRAG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `spcdrag`.
pub static SPCDRAG_DESC: RomSetDesc = RomSetDesc {
    shortname: "spcdrag",
    parent: Some("mooncrst"),
    bios: None,
    description: "Space Dragon (bootleg of Moon Cresta)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPCDRAG_REGIONS,
};

static FLORITAS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.7g", size: 0x800, crc32: 0x38CC9839, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2.7g", size: 0x800, crc32: 0x29E00AE4, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "3.7g",
        size: 0x800,
        crc32: 0xA1939DEF,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.7g",
        size: 0x800,
        crc32: 0x068F8830,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.10g",
        size: 0x800,
        crc32: 0x32CD9ADC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.10g",
        size: 0x800,
        crc32: 0x50DB67C5,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.10g",
        size: 0x800,
        crc32: 0x22415271,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.10g",
        size: 0x800,
        crc32: 0x159AD847,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static FLORITAS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a2.7a", size: 0x800, crc32: 0x38B042DD, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "a1.9a",
        size: 0x800,
        crc32: 0x24441AB3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FLORITAS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom_6331.10f",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FLORITAS_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a4.7a", size: 0x800, crc32: 0x5A4B17EA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "a3.9a",
        size: 0x800,
        crc32: 0xE0EDCCBD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FLORITAS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FLORITAS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: FLORITAS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FLORITAS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FLORITAS_REG_3_ENTRIES,
    },
];

static FLORITAS_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `floritas`.
pub static FLORITAS_DESC: RomSetDesc = RomSetDesc {
    shortname: "floritas",
    parent: Some("mooncrst"),
    bios: None,
    description: "Floritas (bootleg of Moon Cresta)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FLORITAS_REGIONS,
};

static FLORITASM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom1-2716.bin",
        size: 0x800,
        crc32: 0xF82B5B29,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom2-2716.bin",
        size: 0x800,
        crc32: 0xEE234F00,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom3-2716.bin",
        size: 0x800,
        crc32: 0x4E384771,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom4-2716.bin",
        size: 0x800,
        crc32: 0x27F7CDA1,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom5-2716.bin",
        size: 0x800,
        crc32: 0x32CD9ADC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom6-2716.bin",
        size: 0x800,
        crc32: 0x811F2E0D,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom7-2716.bin",
        size: 0x800,
        crc32: 0x36A25D93,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom8-2716.bin",
        size: 0x800,
        crc32: 0xBEAD5E83,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static FLORITASM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1h-2716.bin",
        size: 0x800,
        crc32: 0x528DA705,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1k-2716.bin",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FLORITASM_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l-82s123.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FLORITASM_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "0h-2716.bin",
        size: 0x800,
        crc32: 0x5A4B17EA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "0k-2716.bin",
        size: 0x800,
        crc32: 0xE0EDCCBD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FLORITASM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FLORITASM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: FLORITASM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FLORITASM_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FLORITASM_REG_3_ENTRIES,
    },
];

static FLORITASM_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `floritasm`.
pub static FLORITASM_DESC: RomSetDesc = RomSetDesc {
    shortname: "floritasm",
    parent: Some("mooncrst"),
    bios: None,
    description: "Floritas (Multivideo Spanish bootleg of Moon Cresta)",
    year: "1980",
    manufacturer: "bootleg (Multivideo)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FLORITASM_REGIONS,
};

static MOONCREG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "eg1", size: 0x800, crc32: 0xA67CA4AF, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "eg2", size: 0x800, crc32: 0xB57B140E, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "eg3", size: 0x800, crc32: 0xA1939DEF, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "eg4", size: 0x800, crc32: 0x068F8830, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "eg5", size: 0x800, crc32: 0x32CD9ADC, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "eg6", size: 0x800, crc32: 0x3A4B62D9, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "eg7", size: 0x800, crc32: 0x22415271, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "eg8", size: 0x800, crc32: 0x7B9CC105, offset: 0x3800, flags: RomFlags::NONE },
];

static MOONCREG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "eg_2b", size: 0x800, crc32: 0xFB0F1F81, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "eg_4b",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg_1b",
        size: 0x800,
        crc32: 0x631EBB5A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg_3b",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONCREG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom_6331.10f",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCREG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MOONCREG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCREG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCREG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mooncreg`.
pub static MOONCREG_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncreg",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (Electrogame S.A. Spanish bootleg, set 1)",
    year: "1980",
    manufacturer: "bootleg (Electrogame S.A.)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCREG_REGIONS,
};

static MOONCREG2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x800, crc32: 0xF82B5B29, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2_bb.bin",
        size: 0x800,
        crc32: 0xB5E90C11,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x800,
        crc32: 0xA1939DEF,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4_b.bin",
        size: 0x800,
        crc32: 0x27F7CDA1,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x800,
        crc32: 0x32CD9ADC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x800,
        crc32: 0xF0230048,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7_r.bin",
        size: 0x800,
        crc32: 0x3E798858,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x800,
        crc32: 0xBEAD5E83,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCREG2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cm_2b.bin",
        size: 0x800,
        crc32: 0x528DA705,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cm_1b.bin",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MOONCREG2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mb7051.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCREG2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cm_4.bin",
        size: 0x800,
        crc32: 0x5A4B17EA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cm_3.bin",
        size: 0x800,
        crc32: 0xE0EDCCBD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MOONCREG2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MOONCREG2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCREG2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCREG2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MOONCREG2_REG_3_ENTRIES,
    },
];

static MOONCREG2_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `mooncreg2`.
pub static MOONCREG2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncreg2",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (Electrogame S.A. Spanish bootleg, set 2)",
    year: "1980",
    manufacturer: "bootleg (Electrogame S.A.)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCREG2_REGIONS,
};

static MOONCRSL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "01.bin", size: 0x800, crc32: 0xA67CA4AF, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "02.bin",
        size: 0x800,
        crc32: 0x16EDCE3E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "03.bin",
        size: 0x800,
        crc32: 0xA1939DEF,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "04.bin",
        size: 0x800,
        crc32: 0x068F8830,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "05.bin",
        size: 0x800,
        crc32: 0x28AE612D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "06.bin",
        size: 0x800,
        crc32: 0x803DA987,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "07.bin",
        size: 0x800,
        crc32: 0x8E9AC0FC,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08.bin",
        size: 0x800,
        crc32: 0x020A8E2F,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mcs_b", size: 0x800, crc32: 0xFB0F1F81, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mcs_d",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_a",
        size: 0x800,
        crc32: 0x631EBB5A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs_c",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONCRSL_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRSL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MOONCRSL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRSL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRSL_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mooncrsl`.
pub static MOONCRSL_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrsl",
    parent: Some("mooncrst"),
    bios: None,
    description: "Cresta Mundo (Spanish bootleg of Moon Cresta)",
    year: "1980",
    manufacturer: "bootleg (Laguna S.A.)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRSL_REGIONS,
};

static MOONCRECM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mc1b.bin",
        size: 0x800,
        crc32: 0xBFC72C59,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc2b.bin",
        size: 0x800,
        crc32: 0x0E78C5A1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc3b.bin",
        size: 0x800,
        crc32: 0xA1939DEF,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc4b.bin",
        size: 0x800,
        crc32: 0x068F8830,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc5b.bin",
        size: 0x800,
        crc32: 0x59A390D0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc6b.bin",
        size: 0x800,
        crc32: 0x00286799,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc7b.bin",
        size: 0x800,
        crc32: 0x34E7A54E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc8b.bin",
        size: 0x800,
        crc32: 0xBEAD5E83,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MOONCRECM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "f2.bin", size: 0x800, crc32: 0x528DA705, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "f1.bin",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MOONCRECM_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.6l",
    size: 0x20,
    crc32: 0xAA1F7F5E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRECM_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "f4.bin", size: 0x800, crc32: 0x5A4B17EA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "f3.bin",
        size: 0x800,
        crc32: 0xE0EDCCBD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MOONCRECM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MOONCRECM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRECM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRECM_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MOONCRECM_REG_3_ENTRIES,
    },
];

static MOONCRECM_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `mooncrecm`.
pub static MOONCRECM_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrecm",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (Centromatic Spanish bootleg)",
    year: "1980",
    manufacturer: "bootleg (Centromatic)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRECM_REGIONS,
};

static STERA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "stera.1",
        size: 0x800,
        crc32: 0xCD04FEA8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stera.2",
        size: 0x800,
        crc32: 0xCCD1878E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stera.3",
        size: 0x800,
        crc32: 0x29A2B0AB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stera.4",
        size: 0x800,
        crc32: 0x4C6A5A6D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stera.5",
        size: 0x800,
        crc32: 0x06D378A6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stera.6",
        size: 0x800,
        crc32: 0x6E84A927,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stera.7",
        size: 0x800,
        crc32: 0xB45AF1E8,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stera.8",
        size: 0x800,
        crc32: 0x37F19956,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static STERA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "stera.10",
        size: 0x800,
        crc32: 0x528DA705,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stera.12",
        size: 0x800,
        crc32: 0x13932A15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stera.11",
        size: 0x800,
        crc32: 0x4E79FF6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stera.9",
        size: 0x800,
        crc32: 0x24CFD145,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static STERA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "stera.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STERA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: STERA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: STERA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STERA_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `stera`.
pub static STERA_DESC: RomSetDesc = RomSetDesc {
    shortname: "stera",
    parent: Some("mooncrst"),
    bios: None,
    description: "Steraranger (bootleg of Moon Cresta)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STERA_REGIONS,
};

static MOONCRGX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1", size: 0x800, crc32: 0x84CF420B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2", size: 0x800, crc32: 0x4C2A61A1, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "3", size: 0x800, crc32: 0x1962523A, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "4", size: 0x800, crc32: 0x75DCA896, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "5", size: 0x800, crc32: 0x32483039, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "6", size: 0x800, crc32: 0x43F2AB89, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "7", size: 0x800, crc32: 0x1E9C168C, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "8", size: 0x800, crc32: 0x5E09DA94, offset: 0x3800, flags: RomFlags::NONE },
];

static MOONCRGX_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1h_1_10.bin",
        size: 0x800,
        crc32: 0x528DA705,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.chr",
        size: 0x800,
        crc32: 0x70DF525C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MOONCRGX_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONCRGX_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "12.chr", size: 0x800, crc32: 0x5A4B17EA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "11.chr",
        size: 0x800,
        crc32: 0xE0EDCCBD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MOONCRGX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MOONCRGX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONCRGX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONCRGX_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MOONCRGX_REG_3_ENTRIES,
    },
];

static MOONCRGX_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x200,
        dst_region: "gfx1",
        dst_offset: 0xc00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x400,
        dst_region: "gfx1",
        dst_offset: 0xa00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x600,
        dst_region: "gfx1",
        dst_offset: 0xe00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x1800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xa00,
        dst_region: "gfx1",
        dst_offset: 0x1c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xc00,
        dst_region: "gfx1",
        dst_offset: 0x1a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0xe00,
        dst_region: "gfx1",
        dst_offset: 0x1e00,
        len: 0x200,
    },
];

/// ROM set descriptor for `mooncrgx`.
pub static MOONCRGX_DESC: RomSetDesc = RomSetDesc {
    shortname: "mooncrgx",
    parent: Some("mooncrst"),
    bios: None,
    description: "Moon Cresta (bootleg on Galaxian hardware)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONCRGX_REGIONS,
};

static MOONQSR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mq1", size: 0x800, crc32: 0x132C13EC, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "mq2", size: 0x800, crc32: 0xC8EB74F1, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "mq3", size: 0x800, crc32: 0x33965A89, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "mq4", size: 0x800, crc32: 0xA3861D17, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "mq5", size: 0x800, crc32: 0x8BCF9C67, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "mq6", size: 0x800, crc32: 0x5750CDA9, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "mq7", size: 0x800, crc32: 0x78D7FE5B, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "mq8", size: 0x800, crc32: 0x4919EED5, offset: 0x3800, flags: RomFlags::NONE },
];

static MOONQSR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mqb", size: 0x800, crc32: 0xB55EC806, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "mqd", size: 0x800, crc32: 0x9E7D0E13, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "mqa", size: 0x800, crc32: 0x66EEE0DB, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "mqc", size: 0x800, crc32: 0xA6DB5B0D, offset: 0x1800, flags: RomFlags::NONE },
];

static MOONQSR_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "vid_e6.bin",
    size: 0x20,
    crc32: 0x0B878B54,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONQSR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MOONQSR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONQSR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONQSR_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `moonqsr`.
pub static MOONQSR_DESC: RomSetDesc = RomSetDesc {
    shortname: "moonqsr",
    parent: None,
    bios: None,
    description: "Moon Quasar",
    year: "1980",
    manufacturer: "Nichibutsu",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONQSR_REGIONS,
};

static MOONAL2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ali1", size: 0x400, crc32: 0x0DCECAB4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "ali2", size: 0x400, crc32: 0xC6EE75A7, offset: 0x400, flags: RomFlags::NONE },
    RomEntry { name: "ali3", size: 0x400, crc32: 0xCD1BE7E9, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "ali4", size: 0x400, crc32: 0x83B03F08, offset: 0xc00, flags: RomFlags::NONE },
    RomEntry {
        name: "ali5",
        size: 0x400,
        crc32: 0x6F3CF61D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ali6",
        size: 0x400,
        crc32: 0xE169D432,
        offset: 0x1400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ali7",
        size: 0x400,
        crc32: 0x41F64B73,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ali8",
        size: 0x400,
        crc32: 0xF72EE876,
        offset: 0x1c00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ali9",
        size: 0x400,
        crc32: 0xB7FB763C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ali10",
        size: 0x400,
        crc32: 0xB1059179,
        offset: 0x2400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ali11",
        size: 0x400,
        crc32: 0x9E79A1C6,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static MOONAL2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ali13.1h",
        size: 0x800,
        crc32: 0xA1287BF6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ali13.1h",
        size: 0x800,
        crc32: 0xA1287BF6,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ali12.1k",
        size: 0x800,
        crc32: 0x528F1481,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ali12.1k",
        size: 0x800,
        crc32: 0x528F1481,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONAL2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONAL2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MOONAL2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONAL2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONAL2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `moonal2`.
pub static MOONAL2_DESC: RomSetDesc = RomSetDesc {
    shortname: "moonal2",
    parent: None,
    bios: None,
    description: "Moon Alien Part 2",
    year: "1980",
    manufacturer: "Namco / Nichibutsu",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONAL2_REGIONS,
};

static MOONAL2B_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "md-1.a", size: 0x800, crc32: 0xD41FD873, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "md-2.b",
        size: 0x800,
        crc32: 0x8318B187,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "md-3.d",
        size: 0x800,
        crc32: 0xB2170D3B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "md-4.g",
        size: 0x800,
        crc32: 0xBAA4D0BF,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "md-5.h",
        size: 0x800,
        crc32: 0x61AFB53C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "md-6.f",
        size: 0x800,
        crc32: 0x9CC973E0,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static MOONAL2B_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "md-13.h1",
        size: 0x800,
        crc32: 0xA1287BF6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "md-13.h1",
        size: 0x800,
        crc32: 0xA1287BF6,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "md-12.k1",
        size: 0x800,
        crc32: 0x528F1481,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "md-12.k1",
        size: 0x800,
        crc32: 0x528F1481,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MOONAL2B_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6331.l6",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONAL2B_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MOONAL2B_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MOONAL2B_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONAL2B_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `moonal2b`.
pub static MOONAL2B_DESC: RomSetDesc = RomSetDesc {
    shortname: "moonal2b",
    parent: Some("moonal2"),
    bios: None,
    description: "Moon Alien Part 2 (older version)",
    year: "1980",
    manufacturer: "Namco / Nichibutsu",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONAL2B_REGIONS,
};

static GALACTICA2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a_2_galactica_cirsa",
        size: 0x800,
        crc32: 0xC561235E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b_2_galactica_cirsa",
        size: 0x800,
        crc32: 0x0B3C3CAE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c_2_galactica_cirsa",
        size: 0x800,
        crc32: 0xB2170D3B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f_2_galactica_cirsa",
        size: 0x800,
        crc32: 0x51C95126,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g_2_galactica_cirsa",
        size: 0x1000,
        crc32: 0x16B9D56D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALACTICA2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "h_2_galactica_cirsa",
        size: 0x800,
        crc32: 0x6BABD14E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h_2_galactica_cirsa",
        size: 0x800,
        crc32: 0x6BABD14E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i_2_galactica_cirsa",
        size: 0x800,
        crc32: 0x0997E81B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i_2_galactica_cirsa",
        size: 0x800,
        crc32: 0x0997E81B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static GALACTICA2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "74s288n",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALACTICA2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALACTICA2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GALACTICA2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALACTICA2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galactica2`.
pub static GALACTICA2_DESC: RomSetDesc = RomSetDesc {
    shortname: "galactica2",
    parent: Some("moonal2"),
    bios: None,
    description: "Galactica-2 (bootleg of Moon Alien Part 2)",
    year: "1980",
    manufacturer: "bootleg (Cirsa)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GALACTICA2_REGIONS,
};

static THEPITM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x800, crc32: 0x0F78D6EA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x800,
        crc32: 0xEBACC6EB,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x800,
        crc32: 0x14FD0706,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x800,
        crc32: 0x613E920F,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x800,
        crc32: 0x5A791F3F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x800,
        crc32: 0x0BB37F51,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x800,
        crc32: 0x4DFDEC6F,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x800,
        crc32: 0xA39A9189,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.bin",
        size: 0x800,
        crc32: 0x2EB90E07,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static THEPITM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1h.bin", size: 0x800, crc32: 0x00DCE65F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "1k.bin",
        size: 0x800,
        crc32: 0x3EC0056E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static THEPITM_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static THEPITM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: THEPITM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: THEPITM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: THEPITM_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `thepitm`.
pub static THEPITM_DESC: RomSetDesc = RomSetDesc {
    shortname: "thepitm",
    parent: Some("thepit"),
    bios: None,
    description: "The Pit (bootleg on Moon Quasar hardware)",
    year: "198?",
    manufacturer: "bootleg (KZH)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEPITM_REGIONS,
};

static BONGO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bg1.bin",
        size: 0x1000,
        crc32: 0xDE9A8EC6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg2.bin",
        size: 0x1000,
        crc32: 0xA19DA662,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg3.bin",
        size: 0x1000,
        crc32: 0x9F6F2150,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg4.bin",
        size: 0x1000,
        crc32: 0xF80372D2,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg5.bin",
        size: 0x1000,
        crc32: 0xFC92EADE,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg6.bin",
        size: 0x1000,
        crc32: 0x561D9E5D,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static BONGO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b-h.bin",
        size: 0x1000,
        crc32: 0xFC79D103,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-k.bin",
        size: 0x1000,
        crc32: 0x94D17BF3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static BONGO_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "b-clr.bin",
    size: 0x20,
    crc32: 0xC4761ADA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BONGO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BONGO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BONGO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BONGO_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `bongo`.
pub static BONGO_DESC: RomSetDesc = RomSetDesc {
    shortname: "bongo",
    parent: None,
    bios: None,
    description: "Bongo",
    year: "1983",
    manufacturer: "Jetsoft",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BONGO_REGIONS,
};

static BONGOG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1-2532.bin",
        size: 0x1000,
        crc32: 0xEBCC50BB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2-2532.bin",
        size: 0x1000,
        crc32: 0xA19DA662,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3-2532.bin",
        size: 0x1000,
        crc32: 0x684DB826,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4-2532.bin",
        size: 0x1000,
        crc32: 0xF80372D2,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5-2532.bin",
        size: 0x1000,
        crc32: 0xE29737EF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6-2532.bin",
        size: 0x1000,
        crc32: 0x561D9E5D,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static BONGOG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2732.hj",
        size: 0x1000,
        crc32: 0xFC79D103,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2732.kl",
        size: 0x1000,
        crc32: 0x94D17BF3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static BONGOG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6l",
    size: 0x20,
    crc32: 0xC5F12BC3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BONGOG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BONGOG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BONGOG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BONGOG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `bongog`.
pub static BONGOG_DESC: RomSetDesc = RomSetDesc {
    shortname: "bongog",
    parent: Some("bongo"),
    bios: None,
    description: "Bongo (Galaxian hardware)",
    year: "1983",
    manufacturer: "bootleg?",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BONGOG_REGIONS,
};

static CKONGG_REG_0_ENTRIES: &[RomEntry] = &[];

static CKONGG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ckvid10.bin",
        size: 0x1000,
        crc32: 0x7866D2CB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ckvid7.bin",
        size: 0x1000,
        crc32: 0x7311A101,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static CKONGG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ck_cp.bin",
    size: 0x20,
    crc32: 0x7E0B79CB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CKONGG_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g_ck1.bin",
        size: 0x1000,
        crc32: 0xA4323B94,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ck2.bin",
        size: 0x1000,
        crc32: 0x1E532996,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g_ck3.bin",
        size: 0x1000,
        crc32: 0x65157CDE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g_ck4.bin",
        size: 0x1000,
        crc32: 0x43827BC6,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g_ck5.bin",
        size: 0x1000,
        crc32: 0xA74ED96E,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g_ck7.bin",
        size: 0x800,
        crc32: 0x2C4D8129,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static CKONGG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CKONGG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CKONGG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CKONGG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x5800,
        fill_byte: 0x00,
        entries: CKONGG_REG_3_ENTRIES,
    },
];

static CKONGG_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x2400,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x400,
        dst_region: "maincpu",
        dst_offset: 0x1c00,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x4800,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0xc00,
        dst_region: "maincpu",
        dst_offset: 0xc00,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x4400,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1400,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1800,
        dst_region: "maincpu",
        dst_offset: 0x1800,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1c00,
        dst_region: "maincpu",
        dst_offset: 0x2800,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x3400,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2400,
        dst_region: "maincpu",
        dst_offset: 0x4c00,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2800,
        dst_region: "maincpu",
        dst_offset: 0x5000,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2c00,
        dst_region: "maincpu",
        dst_offset: 0x400,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3000,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3400,
        dst_region: "maincpu",
        dst_offset: 0x3800,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3800,
        dst_region: "maincpu",
        dst_offset: 0x1000,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3c00,
        dst_region: "maincpu",
        dst_offset: 0x4000,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x4000,
        dst_region: "maincpu",
        dst_offset: 0x800,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x4400,
        dst_region: "maincpu",
        dst_offset: 0x5400,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x4800,
        dst_region: "maincpu",
        dst_offset: 0x2c00,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x4c00,
        dst_region: "maincpu",
        dst_offset: 0x1400,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x5000,
        dst_region: "maincpu",
        dst_offset: 0x3000,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x5400,
        dst_region: "maincpu",
        dst_offset: 0x3c00,
        len: 0x400,
    },
];

/// ROM set descriptor for `ckongg`.
pub static CKONGG_DESC: RomSetDesc = RomSetDesc {
    shortname: "ckongg",
    parent: Some("ckong"),
    bios: None,
    description: "Crazy Kong (bootleg on Galaxian hardware)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CKONGG_REGIONS,
};

static CKONGMC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kc5.bin",
        size: 0x800,
        crc32: 0x5A9EE1ED,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kc6.bin",
        size: 0x800,
        crc32: 0xF787431E,
        offset: 0x4800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kc7.bin",
        size: 0x800,
        crc32: 0x7A185E31,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static CKONGMC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kc8carat.bin",
        size: 0x1000,
        crc32: 0x7866D2CB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kc9carat.bin",
        size: 0x1000,
        crc32: 0x7311A101,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static CKONGMC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ck_cp.bin",
    size: 0x20,
    crc32: 0x7E0B79CB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CKONGMC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kc1.bin",
        size: 0x1000,
        crc32: 0xA87FC828,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kc2.bin",
        size: 0x1000,
        crc32: 0x94A13DEC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kc3.bin",
        size: 0x1000,
        crc32: 0x5EFC6705,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kc4.bin",
        size: 0x1000,
        crc32: 0xAC917D66,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static CKONGMC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CKONGMC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CKONGMC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CKONGMC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: CKONGMC_REG_3_ENTRIES,
    },
];

static CKONGMC_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1800,
        dst_region: "maincpu",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x1000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2800,
        dst_region: "maincpu",
        dst_offset: 0x3000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3000,
        dst_region: "maincpu",
        dst_offset: 0x1800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3800,
        dst_region: "maincpu",
        dst_offset: 0x3800,
        len: 0x800,
    },
];

/// ROM set descriptor for `ckongmc`.
pub static CKONGMC_DESC: RomSetDesc = RomSetDesc {
    shortname: "ckongmc",
    parent: Some("ckong"),
    bios: None,
    description: "Crazy Kong (bootleg on Moon Cresta hardware, set 1)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CKONGMC_REGIONS,
};

static CKONGMC2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "dkprom1.bin",
        size: 0x800,
        crc32: 0x0FC3BEA3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dkprom2.bin",
        size: 0x800,
        crc32: 0x5A321026,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dkprom3.bin",
        size: 0x800,
        crc32: 0xC6C018E0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dkprom4.bin",
        size: 0x800,
        crc32: 0x2141E537,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dkprom5.bin",
        size: 0x800,
        crc32: 0x74F15A59,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dkprom6.bin",
        size: 0x800,
        crc32: 0x5F8A4544,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dkprom7.bin",
        size: 0x800,
        crc32: 0x8E0BE5C3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dkprom8.bin",
        size: 0x800,
        crc32: 0x82290105,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dkprom9.bin",
        size: 0x800,
        crc32: 0x5A9EE1ED,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dkprom10.bin",
        size: 0x800,
        crc32: 0xDA9216D8,
        offset: 0x4800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dkprom11.bin",
        size: 0x800,
        crc32: 0x61900DC8,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static CKONGMC2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "dkpromhj.bin",
        size: 0x1000,
        crc32: 0x7866D2CB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dkpromkl.bin",
        size: 0x1000,
        crc32: 0x7311A101,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static CKONGMC2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "dk_cprom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CKONGMC2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CKONGMC2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CKONGMC2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CKONGMC2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `ckongmc2`.
pub static CKONGMC2_DESC: RomSetDesc = RomSetDesc {
    shortname: "ckongmc2",
    parent: Some("ckong"),
    bios: None,
    description: "Crazy Kong (bootleg on Moon Cresta hardware, set 2)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CKONGMC2_REGIONS,
};

static CKONGGX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kk1.bin",
        size: 0x800,
        crc32: 0x615C1DDB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk2.bin",
        size: 0x800,
        crc32: 0x72F259BC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk3.bin",
        size: 0x800,
        crc32: 0x17F5E9AC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk4.bin",
        size: 0x800,
        crc32: 0x7AEAFD74,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk5.bin",
        size: 0x1000,
        crc32: 0x184B9D7E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk6.bin",
        size: 0x1000,
        crc32: 0x1324AEEC,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk7.bin",
        size: 0x1000,
        crc32: 0xD9DB69B8,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk8.bin",
        size: 0x800,
        crc32: 0x8CD4BC17,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static CKONGGX_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kk10.bin",
        size: 0x1000,
        crc32: 0x7311A101,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk9.bin",
        size: 0x1000,
        crc32: 0x7866D2CB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static CKONGGX_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ckonggx__,6l.bpr",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CKONGGX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CKONGGX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CKONGGX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CKONGGX_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `ckonggx`.
pub static CKONGGX_DESC: RomSetDesc = RomSetDesc {
    shortname: "ckonggx",
    parent: Some("ckong"),
    bios: None,
    description: "Crazy Kong (bootleg on Galaxian hardware, encrypted, set 1)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CKONGGX_REGIONS,
};

static CKONGCV_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "c-k2.bin",
        size: 0x800,
        crc32: 0xB0FCF6C1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c-k1.bin",
        size: 0x800,
        crc32: 0xEA9603B2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c-k4.bin",
        size: 0x800,
        crc32: 0xF5743990,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c-k3.bin",
        size: 0x800,
        crc32: 0xC4338A77,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c-k6.bin",
        size: 0x1000,
        crc32: 0x184B9D7E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c-k5.bin",
        size: 0x1000,
        crc32: 0xD8DF2EC4,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c-k7.bin",
        size: 0x1000,
        crc32: 0x9DDCC06F,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static CKONGCV_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1h.bin",
        size: 0x1000,
        crc32: 0x7866D2CB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1k.bin",
        size: 0x1000,
        crc32: 0x7311A101,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static CKONGCV_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bin",
    size: 0x20,
    crc32: 0xFD81E715,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CKONGCV_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "k.bin",
    size: 0x20,
    crc32: 0xD46ED869,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CKONGCV_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CKONGCV_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CKONGCV_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CKONGCV_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms2",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CKONGCV_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `ckongcv`.
pub static CKONGCV_DESC: RomSetDesc = RomSetDesc {
    shortname: "ckongcv",
    parent: Some("ckong"),
    bios: None,
    description: "Crazy Kong (bootleg on Galaxian hardware, encrypted, set 2)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CKONGCV_REGIONS,
};

static CKONGIS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "dk1.bin",
        size: 0x800,
        crc32: 0xB0FCF6C1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk2.bin",
        size: 0x800,
        crc32: 0xEA9603B2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk3.bin",
        size: 0x1000,
        crc32: 0x6DBD515D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk4.bin",
        size: 0x1000,
        crc32: 0x184B9D7E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk5.bin",
        size: 0x1000,
        crc32: 0xD8DF2EC4,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk6.bin",
        size: 0x1000,
        crc32: 0x9DDCC06F,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static CKONGIS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1h.bin",
        size: 0x1000,
        crc32: 0x7866D2CB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1k.bin",
        size: 0x1000,
        crc32: 0x7311A101,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static CKONGIS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bin",
    size: 0x20,
    crc32: 0xFD81E715,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CKONGIS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "dkp.bin",
    size: 0x20,
    crc32: 0x97C473CC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CKONGIS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CKONGIS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CKONGIS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CKONGIS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms2",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CKONGIS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `ckongis`.
pub static CKONGIS_DESC: RomSetDesc = RomSetDesc {
    shortname: "ckongis",
    parent: Some("ckong"),
    bios: None,
    description: "Crazy Kong (bootleg on Galaxian hardware, encrypted, set 3)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CKONGIS_REGIONS,
};

static BIGKONGGX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "gc1.a", size: 0x1000, crc32: 0x4D7DE80D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "gc2.a",
        size: 0x1000,
        crc32: 0xFDA78222,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gc3.a",
        size: 0x1000,
        crc32: 0x0F40CE30,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gc4.a",
        size: 0x1000,
        crc32: 0x50B653C0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gc5.a",
        size: 0x1000,
        crc32: 0xA67DA7D2,
        offset: 0xd400,
        flags: RomFlags::NONE,
    },
];

static BIGKONGGX_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "gc.h1", size: 0x1000, crc32: 0x7866D2CB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "gc.k1",
        size: 0x1000,
        crc32: 0x7311A101,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static BIGKONGGX_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x7E0B79CB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BIGKONGGX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BIGKONGGX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BIGKONGGX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BIGKONGGX_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `bigkonggx`.
pub static BIGKONGGX_DESC: RomSetDesc = RomSetDesc {
    shortname: "bigkonggx",
    parent: Some("ckong"),
    bios: None,
    description: "Big Kong (bootleg of Crazy Kong on Galaxian hardware)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BIGKONGGX_REGIONS,
};

static BAGMANMC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b1.bin",
        size: 0x1000,
        crc32: 0xB74C75EE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b2.bin",
        size: 0x1000,
        crc32: 0xA7D99916,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3.bin",
        size: 0x1000,
        crc32: 0xC78F5360,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b4.bin",
        size: 0x1000,
        crc32: 0xEEBD3BD1,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b5.bin",
        size: 0x1000,
        crc32: 0x0FE24B8C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b6.bin",
        size: 0x1000,
        crc32: 0xF50390E7,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static BAGMANMC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g1-l.bin",
        size: 0x800,
        crc32: 0x2AE6B5AB,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "g2-u.bin",
        size: 0x1000,
        crc32: 0xA2790089,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g2-l.bin",
        size: 0x800,
        crc32: 0x98B37397,
        offset: 0x2000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "g1-u.bin",
        size: 0x1000,
        crc32: 0xB63CFAE4,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static BAGMANMC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bagmanmc.clr",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static BAGMANMC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BAGMANMC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: BAGMANMC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BAGMANMC_REG_2_ENTRIES,
    },
];

static BAGMANMC_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1",
        src_offset: 0x3800,
        dst_region: "gfx1",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
];

/// ROM set descriptor for `bagmanmc`.
pub static BAGMANMC_DESC: RomSetDesc = RomSetDesc {
    shortname: "bagmanmc",
    parent: Some("bagman"),
    bios: None,
    description: "Bagman (bootleg on Moon Cresta hardware, set 1)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BAGMANMC_REGIONS,
};

static BAGMANM2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bagmanm2.1",
        size: 0x2000,
        crc32: 0x53769EBE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bagmanm2.2",
        size: 0x2000,
        crc32: 0x9435BB87,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bagmanm2.3",
        size: 0x2000,
        crc32: 0xF37BA7F6,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static BAGMANM2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bagmanm2.9",
        size: 0x2000,
        crc32: 0xF1E70D9E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bagmanm2.7",
        size: 0x2000,
        crc32: 0x777E48C4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static BAGMANM2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bagmanmc.clr",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static BAGMANM2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BAGMANM2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: BAGMANM2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BAGMANM2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `bagmanm2`.
pub static BAGMANM2_DESC: RomSetDesc = RomSetDesc {
    shortname: "bagmanm2",
    parent: Some("bagmanmc"),
    bios: None,
    description: "Bagman (bootleg on Moon Cresta hardware, set 2)",
    year: "1984",
    manufacturer: "bootleg (GIB)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BAGMANM2_REGIONS,
};

static BAGMANM3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1-2-tms2564.bin",
        size: 0x2000,
        crc32: 0x90E5AE76,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3-4-tms2564.bin",
        size: 0x2000,
        crc32: 0xF68FC60D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5a.bin",
        size: 0x800,
        crc32: 0x99992FFB,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5b.bin",
        size: 0x800,
        crc32: 0x838C1462,
        offset: 0x4800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5c.bin",
        size: 0x800,
        crc32: 0xDF4139FE,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5d.bin",
        size: 0x800,
        crc32: 0xD07A1FCB,
        offset: 0x5800,
        flags: RomFlags::NONE,
    },
];

static BAGMANM3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "top-tms2532.bin",
        size: 0x1000,
        crc32: 0xA2790089,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c3-top-tms2532.bin",
        size: 0x1000,
        crc32: 0xB63CFAE4,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static BAGMANM3_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.bin",
    size: 0x20,
    crc32: 0x9FE412FF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BAGMANM3_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123-74157.bin",
    size: 0x20,
    crc32: 0x66BB08A3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BAGMANM3_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bottom-tms2532.bin",
        size: 0x1000,
        crc32: 0xC26409B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c3-bottom-tms2532.bin",
        size: 0x1000,
        crc32: 0x4FDD460F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static BAGMANM3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BAGMANM3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: BAGMANM3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BAGMANM3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms2",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BAGMANM3_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BAGMANM3_REG_4_ENTRIES,
    },
];

static BAGMANM3_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1000,
        dst_region: "gfx1",
        dst_offset: 0x2000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1",
        src_offset: 0x3800,
        dst_region: "gfx1",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
];

/// ROM set descriptor for `bagmanm3`.
pub static BAGMANM3_DESC: RomSetDesc = RomSetDesc {
    shortname: "bagmanm3",
    parent: Some("bagmanmc"),
    bios: None,
    description: "Bagman (bootleg on Moon Cresta hardware, set 3)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BAGMANM3_REGIONS,
};

static PORTER_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "port5.bin",
        size: 0x800,
        crc32: 0x2978A9AA,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port6.bin",
        size: 0x800,
        crc32: 0x7ECDFFB5,
        offset: 0x4800,
        flags: RomFlags::NONE,
    },
];

static PORTER_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "port7.bin",
        size: 0x1000,
        crc32: 0x603294F9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port8.bin",
        size: 0x1000,
        crc32: 0xB66A763D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static PORTER_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static PORTER_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "port1.bin",
        size: 0x1000,
        crc32: 0xBABAF7FE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port2.bin",
        size: 0x1000,
        crc32: 0x8F7EB0E3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port3.bin",
        size: 0x1000,
        crc32: 0x683939B5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port4.bin",
        size: 0x1000,
        crc32: 0x6A65D58D,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PORTER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x5000,
        fill_byte: 0x00,
        entries: PORTER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PORTER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PORTER_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PORTER_REG_3_ENTRIES,
    },
];

static PORTER_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1800,
        dst_region: "maincpu",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x1000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2800,
        dst_region: "maincpu",
        dst_offset: 0x3000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3000,
        dst_region: "maincpu",
        dst_offset: 0x1800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3800,
        dst_region: "maincpu",
        dst_offset: 0x3800,
        len: 0x800,
    },
];

/// ROM set descriptor for `porter`.
pub static PORTER_DESC: RomSetDesc = RomSetDesc {
    shortname: "porter",
    parent: Some("dockman"),
    bios: None,
    description: "Port Man (bootleg on Moon Cresta hardware)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PORTER_REGIONS,
};

static PORTERA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "port_man_sub_1.a1",
        size: 0x800,
        crc32: 0x09B80D10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port_man_sub_2.a2",
        size: 0x800,
        crc32: 0xC86973FB,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port_man_sub_3.b2",
        size: 0x800,
        crc32: 0x610B2DA8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port_man_sub_4.c1",
        size: 0x800,
        crc32: 0x5A3B3584,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port_man_sub_5.d1",
        size: 0x800,
        crc32: 0x2A34CFBA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port_man_sub_6.e2",
        size: 0x800,
        crc32: 0x58C01681,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port_man_sub_7.f2",
        size: 0x800,
        crc32: 0x72A38AD0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port_man_sub_8.f1",
        size: 0x800,
        crc32: 0xD7017450,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port_man_sub_9.1d",
        size: 0x1000,
        crc32: 0x2459FE44,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static PORTERA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "port_man_4k.kl",
        size: 0x1000,
        crc32: 0x71E3DEBD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "port_man_4k.hj",
        size: 0x1000,
        crc32: 0xB66A763D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static PORTERA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "port_man_82s123.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static PORTERA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x5000,
        fill_byte: 0x00,
        entries: PORTERA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PORTERA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: PORTERA_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `portera`.
pub static PORTERA_DESC: RomSetDesc = RomSetDesc {
    shortname: "portera",
    parent: Some("dockman"),
    bios: None,
    description: "El Estivador (Spanish bootleg of Port Man on Galaxian hardware)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PORTERA_REGIONS,
};

static SKYBASE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "skybase.9a",
        size: 0x1000,
        crc32: 0x845B87A5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "skybase.8a",
        size: 0x1000,
        crc32: 0x096785C2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "skybase.7a",
        size: 0x1000,
        crc32: 0xD50C715B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "skybase.6a",
        size: 0x1000,
        crc32: 0xF57EDB27,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "skybase.5a",
        size: 0x1000,
        crc32: 0x50365D95,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "skybase.4a",
        size: 0x1000,
        crc32: 0xCBD6647F,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SKYBASE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "skybase.7t",
        size: 0x1000,
        crc32: 0x9B471686,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "skybase.8t",
        size: 0x1000,
        crc32: 0x1CF723DA,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "skybase.10t",
        size: 0x1000,
        crc32: 0xFE02E72C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "skybase.9t",
        size: 0x1000,
        crc32: 0x0871291F,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static SKYBASE_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.bpr",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SKYBASE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SKYBASE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SKYBASE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SKYBASE_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `skybase`.
pub static SKYBASE_DESC: RomSetDesc = RomSetDesc {
    shortname: "skybase",
    parent: None,
    bios: None,
    description: "Sky Base",
    year: "1982",
    manufacturer: "Omori Electric Co., Ltd.",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SKYBASE_REGIONS,
};

static KONG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1", size: 0x1000, crc32: 0xA206BEB5, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2", size: 0x1000, crc32: 0xD75597B6, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "3", size: 0x1000, crc32: 0x54E0B87B, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "4", size: 0x1000, crc32: 0x356C4CA2, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "5", size: 0x1000, crc32: 0x2D295976, offset: 0x4000, flags: RomFlags::NONE },
    RomEntry { name: "6", size: 0x1000, crc32: 0x77131CCA, offset: 0x5000, flags: RomFlags::NONE },
    RomEntry { name: "7", size: 0x1000, crc32: 0x3D5EC3F1, offset: 0x6000, flags: RomFlags::NONE },
    RomEntry { name: "8", size: 0x1000, crc32: 0x015FE5E5, offset: 0x7000, flags: RomFlags::NONE },
];

static KONG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9", size: 0x800, crc32: 0xFE42A052, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "10", size: 0x800, crc32: 0x91FA187E, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "11", size: 0x800, crc32: 0xAD2B2CDD, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "12", size: 0x800, crc32: 0xB74724DF, offset: 0x1800, flags: RomFlags::NONE },
];

static KONG_REG_2_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "13", size: 0x1000, crc32: 0x7D33CA0A, offset: 0x0, flags: RomFlags::NONE }];

static KONG_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom",
    size: 0x20,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];

static KONG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: KONG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: KONG_REG_1_ENTRIES,
    },
    RomRegionDesc { name: "unk", total_size: 0x2000, fill_byte: 0x00, entries: KONG_REG_2_ENTRIES },
    RomRegionDesc { name: "proms", total_size: 0x20, fill_byte: 0x00, entries: KONG_REG_3_ENTRIES },
];

/// ROM set descriptor for `kong`.
pub static KONG_DESC: RomSetDesc = RomSetDesc {
    shortname: "kong",
    parent: None,
    bios: None,
    description: "Kong (Donkey Kong conversion on Galaxian hardware)",
    year: "198?",
    manufacturer: "Taito do Brasil",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KONG_REGIONS,
};

static FANTASTC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "f1", size: 0x1000, crc32: 0x8019F0B7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "f2", size: 0x1000, crc32: 0x988A9BC6, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "f3", size: 0x1000, crc32: 0xA3C0CC0B, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "f4", size: 0x1000, crc32: 0xC1361BE8, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "f5", size: 0x1000, crc32: 0x6787E93F, offset: 0x4000, flags: RomFlags::NONE },
    RomEntry { name: "f6", size: 0x1000, crc32: 0x597029AE, offset: 0x5000, flags: RomFlags::NONE },
    RomEntry { name: "f7", size: 0x1000, crc32: 0x8DE08D9A, offset: 0x6000, flags: RomFlags::NONE },
    RomEntry { name: "f8", size: 0x1000, crc32: 0x489E2FB7, offset: 0x7000, flags: RomFlags::NONE },
];

static FANTASTC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "37", size: 0x1000, crc32: 0x3A54F749, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "38", size: 0x1000, crc32: 0x88B71264, offset: 0x1000, flags: RomFlags::NONE },
];

static FANTASTC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom-74g138",
    size: 0x20,
    crc32: 0x800F5718,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FANTASTC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: FANTASTC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: FANTASTC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FANTASTC_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `fantastc`.
pub static FANTASTC_DESC: RomSetDesc = RomSetDesc {
    shortname: "fantastc",
    parent: None,
    bios: None,
    description: "Fantastic (Galaga conversion on Galaxian hardware)",
    year: "198?",
    manufacturer: "Taito do Brasil",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FANTASTC_REGIONS,
};

static TIMEFGTR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "tp01", size: 0x1000, crc32: 0xBA8B3E70, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "tp02",
        size: 0x1000,
        crc32: 0x796158C0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tp03",
        size: 0x1000,
        crc32: 0xFE6A1C98,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tp04",
        size: 0x1000,
        crc32: 0xEFF73185,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tp05",
        size: 0x1000,
        crc32: 0x85023E4A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tp06",
        size: 0x1000,
        crc32: 0xB6B8AAF9,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static TIMEFGTR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "tp07", size: 0x1000, crc32: 0x5F57342C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "tp09",
        size: 0x1000,
        crc32: 0x636FD772,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tp08",
        size: 0x1000,
        crc32: 0x2DC3C48B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tp10",
        size: 0x1000,
        crc32: 0xB27B450C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static TIMEFGTR_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom",
    size: 0x20,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];

static TIMEFGTR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: TIMEFGTR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TIMEFGTR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TIMEFGTR_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `timefgtr`.
pub static TIMEFGTR_DESC: RomSetDesc = RomSetDesc {
    shortname: "timefgtr",
    parent: None,
    bios: None,
    description: "Time Fighter (Time Pilot conversion on Galaxian hardware)",
    year: "198?",
    manufacturer: "Taito do Brasil",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TIMEFGTR_REGIONS,
};

static JUMPBUG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "jb1", size: 0x1000, crc32: 0x415AA1B7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "jb2",
        size: 0x1000,
        crc32: 0xB1C27510,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jb3",
        size: 0x1000,
        crc32: 0x97C24BE2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jb4",
        size: 0x1000,
        crc32: 0x66751D12,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jb5",
        size: 0x1000,
        crc32: 0xE2D66FAF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jb6",
        size: 0x1000,
        crc32: 0x49E0BDFD,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "jb7", size: 0x800, crc32: 0x83D71302, offset: 0xa000, flags: RomFlags::NONE },
];

static JUMPBUG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "jbl", size: 0x800, crc32: 0x9A091B0A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "jbm", size: 0x800, crc32: 0x8A0FC082, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "jbn", size: 0x800, crc32: 0x155186E0, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "jbi", size: 0x800, crc32: 0x7749B111, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "jbj", size: 0x800, crc32: 0x06E8D7DF, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "jbk", size: 0x800, crc32: 0xB8DBDDF3, offset: 0x2800, flags: RomFlags::NONE },
];

static JUMPBUG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static JUMPBUG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JUMPBUG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: JUMPBUG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: JUMPBUG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `jumpbug`.
pub static JUMPBUG_DESC: RomSetDesc = RomSetDesc {
    shortname: "jumpbug",
    parent: None,
    bios: None,
    description: "Jump Bug",
    year: "1981",
    manufacturer: "Hoei (Rock-Ola license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JUMPBUG_REGIONS,
};

static JUMPBUGB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "jb1", size: 0x1000, crc32: 0x415AA1B7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "jb2",
        size: 0x1000,
        crc32: 0xB1C27510,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jb3b",
        size: 0x1000,
        crc32: 0xCB8B8A0F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jb4",
        size: 0x1000,
        crc32: 0x66751D12,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jb5b",
        size: 0x1000,
        crc32: 0x7553B5E2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jb6b",
        size: 0x1000,
        crc32: 0x47BE9843,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jb7b",
        size: 0x800,
        crc32: 0x460AED61,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static JUMPBUGB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "jbl", size: 0x800, crc32: 0x9A091B0A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "jbm", size: 0x800, crc32: 0x8A0FC082, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "jbn", size: 0x800, crc32: 0x155186E0, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "jbi", size: 0x800, crc32: 0x7749B111, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "jbj", size: 0x800, crc32: 0x06E8D7DF, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "jbk", size: 0x800, crc32: 0xB8DBDDF3, offset: 0x2800, flags: RomFlags::NONE },
];

static JUMPBUGB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l06_prom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static JUMPBUGB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JUMPBUGB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: JUMPBUGB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: JUMPBUGB_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `jumpbugb`.
pub static JUMPBUGB_DESC: RomSetDesc = RomSetDesc {
    shortname: "jumpbugb",
    parent: Some("jumpbug"),
    bios: None,
    description: "Jump Bug (bootleg, set 1)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JUMPBUGB_REGIONS,
};

static JUMPBUGBRF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bg1-2732.bin",
        size: 0x1000,
        crc32: 0x415AA1B7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg2-2732.bin",
        size: 0x1000,
        crc32: 0xB1C27510,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg3-2732.bin",
        size: 0x1000,
        crc32: 0xCB8B8A0F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg4-2732.bin",
        size: 0x1000,
        crc32: 0x66751D12,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg5-2732.bin",
        size: 0x1000,
        crc32: 0x7553B5E2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg6-2732.bin",
        size: 0x1000,
        crc32: 0x47BE9843,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg7-2732.bin",
        size: 0x1000,
        crc32: 0x2C4B37AA,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static JUMPBUGBRF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jbl",
        size: 0x800,
        crc32: 0x9A091B0A,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "jbm",
        size: 0x800,
        crc32: 0x8A0FC082,
        offset: 0x800,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "jbn",
        size: 0x800,
        crc32: 0x155186E0,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "jbi",
        size: 0x800,
        crc32: 0x7749B111,
        offset: 0x1800,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "jbj",
        size: 0x800,
        crc32: 0x06E8D7DF,
        offset: 0x2000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "jbk",
        size: 0x800,
        crc32: 0xB8DBDDF3,
        offset: 0x2800,
        flags: RomFlags::BAD_DUMP,
    },
];

static JUMPBUGBRF_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.bin",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static JUMPBUGBRF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JUMPBUGBRF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: JUMPBUGBRF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: JUMPBUGBRF_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `jumpbugbrf`.
pub static JUMPBUGBRF_DESC: RomSetDesc = RomSetDesc {
    shortname: "jumpbugbrf",
    parent: Some("jumpbug"),
    bios: None,
    description: "Jump Bug (bootleg, set 2)",
    year: "1982",
    manufacturer: "bootleg (Recreativos Franco)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JUMPBUGBRF_REGIONS,
};

static JUMPBUGBC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "j7_2716_e0572.b2",
        size: 0x800,
        crc32: 0x81FDC344,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j8_2716_e0572.b3",
        size: 0x800,
        crc32: 0xA75EA283,
        offset: 0xa800,
        flags: RomFlags::NONE,
    },
];

static JUMPBUGBC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "c1_2716_sub.bin",
        size: 0x800,
        crc32: 0x9A091B0A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c2_2716_sub.bin",
        size: 0x800,
        crc32: 0x7749B111,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static JUMPBUGBC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "74s288.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static JUMPBUGBC_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s135_e0572.a6",
    size: 0x100,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];

static JUMPBUGBC_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "j3_2732_e0572.a3",
        size: 0x1000,
        crc32: 0x74B16A8A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j4_2732_e0572.a2",
        size: 0x1000,
        crc32: 0x24308E02,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j1_2732_e0572.a5",
        size: 0x1000,
        crc32: 0xB45A5BA1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j2_2732_e0572.a4",
        size: 0x1000,
        crc32: 0xCF9085A4,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j6_2732_e0572.b1",
        size: 0x1000,
        crc32: 0xBB9049FD,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j5_2732_e0572.a1",
        size: 0x1000,
        crc32: 0x9C6C77BB,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static JUMPBUGBC_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "c4_2532_sub.bin",
        size: 0x1000,
        crc32: 0xE12E6F3D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c3_2532_sub.bin",
        size: 0x1000,
        crc32: 0x5D7DF54F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static JUMPBUGBC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JUMPBUGBC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: JUMPBUGBC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: JUMPBUGBC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "nvs",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: JUMPBUGBC_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: JUMPBUGBC_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: JUMPBUGBC_REG_5_ENTRIES,
    },
];

static JUMPBUGBC_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x200,
        dst_region: "maincpu",
        dst_offset: 0x2200,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x400,
        dst_region: "maincpu",
        dst_offset: 0x400,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x600,
        dst_region: "maincpu",
        dst_offset: 0x2600,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x1000,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1200,
        dst_region: "maincpu",
        dst_offset: 0x3200,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1400,
        dst_region: "maincpu",
        dst_offset: 0x1400,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1600,
        dst_region: "maincpu",
        dst_offset: 0x3600,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1800,
        dst_region: "maincpu",
        dst_offset: 0x3800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2200,
        dst_region: "maincpu",
        dst_offset: 0x200,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2400,
        dst_region: "maincpu",
        dst_offset: 0x2400,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2600,
        dst_region: "maincpu",
        dst_offset: 0x600,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2800,
        dst_region: "maincpu",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3000,
        dst_region: "maincpu",
        dst_offset: 0x3000,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3200,
        dst_region: "maincpu",
        dst_offset: 0x1200,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3400,
        dst_region: "maincpu",
        dst_offset: 0x3400,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3600,
        dst_region: "maincpu",
        dst_offset: 0x1600,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3800,
        dst_region: "maincpu",
        dst_offset: 0x1800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x4000,
        dst_region: "maincpu",
        dst_offset: 0x8000,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x4200,
        dst_region: "maincpu",
        dst_offset: 0x9200,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x4400,
        dst_region: "maincpu",
        dst_offset: 0x8400,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x4600,
        dst_region: "maincpu",
        dst_offset: 0x9600,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x4800,
        dst_region: "maincpu",
        dst_offset: 0x8800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x4a00,
        dst_region: "maincpu",
        dst_offset: 0x9a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x4c00,
        dst_region: "maincpu",
        dst_offset: 0x8c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x4e00,
        dst_region: "maincpu",
        dst_offset: 0x9e00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x5000,
        dst_region: "maincpu",
        dst_offset: 0x9000,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x5200,
        dst_region: "maincpu",
        dst_offset: 0x8200,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x5400,
        dst_region: "maincpu",
        dst_offset: 0x9400,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x5600,
        dst_region: "maincpu",
        dst_offset: 0x8600,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x5800,
        dst_region: "maincpu",
        dst_offset: 0x9800,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x5a00,
        dst_region: "maincpu",
        dst_offset: 0x8a00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x5c00,
        dst_region: "maincpu",
        dst_offset: 0x9c00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x5e00,
        dst_region: "maincpu",
        dst_offset: 0x8e00,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x1000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1000,
        dst_region: "gfx1",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x2000,
        len: 0x800,
    },
];

/// ROM set descriptor for `jumpbugbc`.
pub static JUMPBUGBC_DESC: RomSetDesc = RomSetDesc {
    shortname: "jumpbugbc",
    parent: Some("jumpbug"),
    bios: None,
    description: "Jump Bug (bootleg, set 3)",
    year: "1982",
    manufacturer: "bootleg (Cirsa)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JUMPBUGBC_REGIONS,
};

static OLIBUG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b1.bin",
        size: 0x1000,
        crc32: 0x415AA1B7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b2.bin",
        size: 0x1000,
        crc32: 0xB1C27510,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3.bin",
        size: 0x1000,
        crc32: 0xCB8B8A0F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b4.bin",
        size: 0x1000,
        crc32: 0x66751D12,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b5.bin",
        size: 0x1000,
        crc32: 0x7553B5E2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b6.bin",
        size: 0x1000,
        crc32: 0xBED2E85C,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b7.bin",
        size: 0x1000,
        crc32: 0x859A11D0,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static OLIBUG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b10.bin",
        size: 0x800,
        crc32: 0x9A091B0A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b11.bin",
        size: 0x800,
        crc32: 0x795E81BE,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static OLIBUG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "m866l_im5610.6l",
    size: 0x20,
    crc32: 0xB549AD5A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static OLIBUG_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b9.bin",
        size: 0x1000,
        crc32: 0xFEB20DB0,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "b8.bin",
        size: 0x1000,
        crc32: 0x9A9D35B3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static OLIBUG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: OLIBUG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: OLIBUG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: OLIBUG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: OLIBUG_REG_3_ENTRIES,
    },
];

static OLIBUG_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x1000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1000,
        dst_region: "gfx1",
        dst_offset: 0x2800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1800,
        dst_region: "gfx1",
        dst_offset: 0x2000,
        len: 0x800,
    },
];

/// ROM set descriptor for `olibug`.
pub static OLIBUG_DESC: RomSetDesc = RomSetDesc {
    shortname: "olibug",
    parent: Some("jumpbug"),
    bios: None,
    description: "Oli Bug (bootleg of Jump Bug)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: OLIBUG_REGIONS,
};

static LEVERS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g96059.a8",
        size: 0x1000,
        crc32: 0x9550627A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g96060.d8",
        size: 0x1000,
        crc32: 0x5AC64646,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g96061.e8",
        size: 0x1000,
        crc32: 0x9DB8E520,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g96062.h8",
        size: 0x1000,
        crc32: 0x7C8E8B3A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g96063.j8",
        size: 0x1000,
        crc32: 0xFA61E793,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g96064.l8",
        size: 0x1000,
        crc32: 0xF797F389,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static LEVERS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g95948.n1",
        size: 0x800,
        crc32: 0xD8A0C692,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g95949.s1",
        size: 0x800,
        crc32: 0x3660A552,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g95946.j1",
        size: 0x800,
        crc32: 0x73B61B2D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g95947.m1",
        size: 0x800,
        crc32: 0x72FF67E2,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static LEVERS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g960lev.clr",
    size: 0x20,
    crc32: 0x01FEBBBE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static LEVERS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LEVERS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: LEVERS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: LEVERS_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `levers`.
pub static LEVERS_DESC: RomSetDesc = RomSetDesc {
    shortname: "levers",
    parent: None,
    bios: None,
    description: "Levers",
    year: "1983",
    manufacturer: "Rock-Ola",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LEVERS_REGIONS,
};

static CHECKMAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "cm1", size: 0x800, crc32: 0xE8CBDD28, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "cm2", size: 0x800, crc32: 0xB8432D4D, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "cm3", size: 0x800, crc32: 0x15A97F61, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "cm4", size: 0x800, crc32: 0x8C12ECC0, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "cm5", size: 0x800, crc32: 0x2352CFD6, offset: 0x2000, flags: RomFlags::NONE },
];

static CHECKMAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "cm13", size: 0x800, crc32: 0x0B09A3E8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "cm14", size: 0x800, crc32: 0x47F043BE, offset: 0x800, flags: RomFlags::NONE },
];

static CHECKMAN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "cm11", size: 0x800, crc32: 0x8D1BCCA0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "cm11", size: 0x800, crc32: 0x8D1BCCA0, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "cm9", size: 0x800, crc32: 0x3CD5C751, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "cm9", size: 0x800, crc32: 0x3CD5C751, offset: 0x1800, flags: RomFlags::NONE },
];

static CHECKMAN_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "checkman.clr",
    size: 0x20,
    crc32: 0x57A45057,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CHECKMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CHECKMAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CHECKMAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CHECKMAN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CHECKMAN_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `checkman`.
pub static CHECKMAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "checkman",
    parent: None,
    bios: None,
    description: "Check Man",
    year: "1982",
    manufacturer: "Zilec-Zenitone",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CHECKMAN_REGIONS,
};

static CHECKMANJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cm_1.bin",
        size: 0x1000,
        crc32: 0x456A118F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cm_2.bin",
        size: 0x1000,
        crc32: 0x146B2C44,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cm_3.bin",
        size: 0x800,
        crc32: 0x73E1C945,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static CHECKMANJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cm_4.bin",
    size: 0x1000,
    crc32: 0x923CFFA1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CHECKMANJ_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cm_6.bin",
        size: 0x800,
        crc32: 0x476A7CC3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cm_5.bin",
        size: 0x800,
        crc32: 0xB3DF2B5F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static CHECKMANJ_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "checkman.clr",
    size: 0x20,
    crc32: 0x57A45057,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CHECKMANJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CHECKMANJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CHECKMANJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: CHECKMANJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CHECKMANJ_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `checkmanj`.
pub static CHECKMANJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "checkmanj",
    parent: Some("checkman"),
    bios: None,
    description: "Check Man (Japan)",
    year: "1982",
    manufacturer: "Zilec-Zenitone (Jaleco license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CHECKMANJ_REGIONS,
};

static DINGO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "003.e7",
        size: 0x1000,
        crc32: 0xD088550F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "004.h7",
        size: 0x1000,
        crc32: 0xA228446A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "005.j7",
        size: 0x800,
        crc32: 0x14D680BB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static DINGO_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6.7l",
    size: 0x1000,
    crc32: 0x047092E0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DINGO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "001.h1", size: 0x800, crc32: 0x1AB1DD4D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "002.k1",
        size: 0x800,
        crc32: 0x4BE375EE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static DINGO_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "18s030.l6",
    size: 0x20,
    crc32: 0x3061D0F9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DINGO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: DINGO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: DINGO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: DINGO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: DINGO_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `dingo`.
pub static DINGO_DESC: RomSetDesc = RomSetDesc {
    shortname: "dingo",
    parent: None,
    bios: None,
    description: "Dingo",
    year: "1983",
    manufacturer: "Ashby Computers and Graphics Ltd. (Jaleco license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DINGO_REGIONS,
};

static DINGOE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "unk.2b",
        size: 0x1000,
        crc32: 0x0DF7AC6D,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "unk.2d",
        size: 0x1000,
        crc32: 0x0881E204,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "unk.3b",
        size: 0x1000,
        crc32: 0x0B6AEAB5,
        offset: 0x2000,
        flags: RomFlags::BAD_DUMP,
    },
];

static DINGOE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "unk.1c", size: 0x800, crc32: 0x8E354C38, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "unk.1d",
        size: 0x800,
        crc32: 0x092878D6,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static DINGOE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "unk.4d", size: 0x800, crc32: 0x76A00A56, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "unk.4b",
        size: 0x800,
        crc32: 0x5ACF57AA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static DINGOE_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123n.001",
    size: 0x20,
    crc32: 0x02B11865,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DINGOE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: DINGOE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: DINGOE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: DINGOE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: DINGOE_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `dingoe`.
pub static DINGOE_DESC: RomSetDesc = RomSetDesc {
    shortname: "dingoe",
    parent: Some("dingo"),
    bios: None,
    description: "Dingo (encrypted)",
    year: "1983",
    manufacturer: "Ashby Computers and Graphics Ltd.",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DINGOE_REGIONS,
};

static MSHUTTLE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "my05", size: 0x1000, crc32: 0x83574AF1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "my04",
        size: 0x1000,
        crc32: 0x1CFAE2C8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my03",
        size: 0x1000,
        crc32: 0xC8B8A368,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my02",
        size: 0x1000,
        crc32: 0xB6AEEE6E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my01",
        size: 0x1000,
        crc32: 0xDEF82ADC,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "my09", size: 0x1000, crc32: 0x3601B380, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "my11",
        size: 0x800,
        crc32: 0xB659E932,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my08",
        size: 0x1000,
        crc32: 0x992B06CD,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my10",
        size: 0x800,
        crc32: 0xD860E6CE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLE_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mscprom1.bin",
    size: 0x20,
    crc32: 0xEA0D1AF0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MSHUTTLE_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "my07", size: 0x1000, crc32: 0x522A2920, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "my06",
        size: 0x1000,
        crc32: 0x466415F2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSHUTTLE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MSHUTTLE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MSHUTTLE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "cclimber_audio:samples",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSHUTTLE_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mshuttle`.
pub static MSHUTTLE_DESC: RomSetDesc = RomSetDesc {
    shortname: "mshuttle",
    parent: None,
    bios: None,
    description: "Moon Shuttle (US? set 1)",
    year: "1981",
    manufacturer: "Nichibutsu",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MSHUTTLE_REGIONS,
};

static MSHUTTLE2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "my05", size: 0x1000, crc32: 0x83574AF1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "my04",
        size: 0x1000,
        crc32: 0x1CFAE2C8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my03",
        size: 0x1000,
        crc32: 0xC8B8A368,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my02",
        size: 0x1000,
        crc32: 0x9804061C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my01",
        size: 0x1000,
        crc32: 0xCA746A61,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLE2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "my09", size: 0x1000, crc32: 0x3601B380, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "my11",
        size: 0x800,
        crc32: 0xD860E6CE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my08",
        size: 0x1000,
        crc32: 0x992B06CD,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my10",
        size: 0x800,
        crc32: 0xD860E6CE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLE2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mscprom1.bin",
    size: 0x20,
    crc32: 0xEA0D1AF0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MSHUTTLE2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "my07", size: 0x1000, crc32: 0x522A2920, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "my06",
        size: 0x1000,
        crc32: 0x6D2DD711,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLE2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSHUTTLE2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MSHUTTLE2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MSHUTTLE2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "cclimber_audio:samples",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSHUTTLE2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mshuttle2`.
pub static MSHUTTLE2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mshuttle2",
    parent: Some("mshuttle"),
    bios: None,
    description: "Moon Shuttle (US? set 2)",
    year: "1981",
    manufacturer: "Nichibutsu",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MSHUTTLE2_REGIONS,
};

static MSHUTTLEA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "my-5a.4l",
        size: 0x1000,
        crc32: 0x14FA3E75,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my04.4j",
        size: 0x1000,
        crc32: 0x1CFAE2C8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my03.4f",
        size: 0x1000,
        crc32: 0xC8B8A368,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my-2a.4e",
        size: 0x1000,
        crc32: 0x51D348B0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my-1a.4c",
        size: 0x1000,
        crc32: 0xC4AD042D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLEA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "my09", size: 0x1000, crc32: 0x3601B380, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "my11",
        size: 0x800,
        crc32: 0xB659E932,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my08",
        size: 0x1000,
        crc32: 0x992B06CD,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my10",
        size: 0x800,
        crc32: 0xD860E6CE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLEA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mscprom1.bin",
    size: 0x20,
    crc32: 0xEA0D1AF0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MSHUTTLEA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "my07.4p",
        size: 0x1000,
        crc32: 0x522A2920,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my06.4s",
        size: 0x1000,
        crc32: 0x466415F2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLEA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSHUTTLEA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MSHUTTLEA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MSHUTTLEA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "cclimber_audio:samples",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSHUTTLEA_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mshuttlea`.
pub static MSHUTTLEA_DESC: RomSetDesc = RomSetDesc {
    shortname: "mshuttlea",
    parent: Some("mshuttle"),
    bios: None,
    description: "Moon Shuttle (US, version A)",
    year: "1981",
    manufacturer: "Nichibutsu",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MSHUTTLEA_REGIONS,
};

static MSHUTTLEJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mcs.5", size: 0x1000, crc32: 0xA5A292B4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mcs.4",
        size: 0x1000,
        crc32: 0xACDC0F9E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs.3",
        size: 0x1000,
        crc32: 0xC1E3F5D8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs.2",
        size: 0x1000,
        crc32: 0x14577703,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs.1",
        size: 0x1000,
        crc32: 0x27D46772,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLEJ_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "my09", size: 0x1000, crc32: 0x3601B380, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "my11",
        size: 0x800,
        crc32: 0xB659E932,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my08",
        size: 0x1000,
        crc32: 0x992B06CD,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my10",
        size: 0x800,
        crc32: 0xD860E6CE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLEJ_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mscprom1.bin",
    size: 0x20,
    crc32: 0xEA0D1AF0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MSHUTTLEJ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "my07", size: 0x1000, crc32: 0x522A2920, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "my06",
        size: 0x1000,
        crc32: 0x6D2DD711,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLEJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSHUTTLEJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MSHUTTLEJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MSHUTTLEJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "cclimber_audio:samples",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSHUTTLEJ_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mshuttlej`.
pub static MSHUTTLEJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "mshuttlej",
    parent: Some("mshuttle"),
    bios: None,
    description: "Moon Shuttle (Japan set 1)",
    year: "1981",
    manufacturer: "Nichibutsu",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MSHUTTLEJ_REGIONS,
};

static MSHUTTLEJ2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ali5.bin",
        size: 0x1000,
        crc32: 0x320FE630,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs.4",
        size: 0x1000,
        crc32: 0xACDC0F9E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcs.3",
        size: 0x1000,
        crc32: 0xC1E3F5D8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ali2.bin",
        size: 0x1000,
        crc32: 0x9ED169E1,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ali1.bin",
        size: 0x1000,
        crc32: 0x7F8A52D9,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLEJ2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "my09", size: 0x1000, crc32: 0x3601B380, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "my11",
        size: 0x800,
        crc32: 0xB659E932,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my08",
        size: 0x1000,
        crc32: 0x992B06CD,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "my10",
        size: 0x800,
        crc32: 0xD860E6CE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLEJ2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mscprom1.bin",
    size: 0x20,
    crc32: 0xEA0D1AF0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MSHUTTLEJ2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "my07", size: 0x1000, crc32: 0x522A2920, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "my06.4r",
        size: 0x1000,
        crc32: 0x4162BE4D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MSHUTTLEJ2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSHUTTLEJ2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MSHUTTLEJ2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MSHUTTLEJ2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "cclimber_audio:samples",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSHUTTLEJ2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mshuttlej2`.
pub static MSHUTTLEJ2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mshuttlej2",
    parent: Some("mshuttle"),
    bios: None,
    description: "Moon Shuttle (Japan set 2)",
    year: "1981",
    manufacturer: "Nichibutsu",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MSHUTTLEJ2_REGIONS,
};

static KINGBALL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prg1.7f",
        size: 0x1000,
        crc32: 0x6CB49046,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prg2.7j",
        size: 0x1000,
        crc32: 0xC223B416,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prg3.7l",
        size: 0x800,
        crc32: 0x453634C0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static KINGBALL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kbe1.ic4",
        size: 0x800,
        crc32: 0x5BE2C80A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kbe2.ic5",
        size: 0x800,
        crc32: 0xBB59E965,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kbe3.ic6",
        size: 0x800,
        crc32: 0xFBC7D286,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kbe2.ic7",
        size: 0x800,
        crc32: 0xBB59E965,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static KINGBALL_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "chg1.1h",
        size: 0x800,
        crc32: 0x9CD550E7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "chg1.1h",
        size: 0x800,
        crc32: 0x9CD550E7,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "chg2.1k",
        size: 0x800,
        crc32: 0xA206757D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "chg2.1k",
        size: 0x800,
        crc32: 0xA206757D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static KINGBALL_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "kb2-1",
    size: 0x20,
    crc32: 0x15DD5B16,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static KINGBALL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: KINGBALL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: KINGBALL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: KINGBALL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: KINGBALL_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `kingball`.
pub static KINGBALL_DESC: RomSetDesc = RomSetDesc {
    shortname: "kingball",
    parent: None,
    bios: None,
    description: "King & Balloon (US)",
    year: "1980",
    manufacturer: "Namco",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KINGBALL_REGIONS,
};

static KINGBALLJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prg1.7f",
        size: 0x1000,
        crc32: 0x6CB49046,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prg2.7j",
        size: 0x1000,
        crc32: 0xC223B416,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prg3.7l",
        size: 0x800,
        crc32: 0x453634C0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static KINGBALLJ_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kbj1.ic4",
        size: 0x800,
        crc32: 0xBA16BEB7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kbj2.ic5",
        size: 0x800,
        crc32: 0x56686A63,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kbj3.ic6",
        size: 0x800,
        crc32: 0xFBC570A5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kbj2.ic7",
        size: 0x800,
        crc32: 0x56686A63,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static KINGBALLJ_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "chg1.1h",
        size: 0x800,
        crc32: 0x9CD550E7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "chg1.1h",
        size: 0x800,
        crc32: 0x9CD550E7,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "chg2.1k",
        size: 0x800,
        crc32: 0xA206757D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "chg2.1k",
        size: 0x800,
        crc32: 0xA206757D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static KINGBALLJ_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "kb2-1",
    size: 0x20,
    crc32: 0x15DD5B16,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static KINGBALLJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: KINGBALLJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: KINGBALLJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: KINGBALLJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: KINGBALLJ_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `kingballj`.
pub static KINGBALLJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "kingballj",
    parent: Some("kingball"),
    bios: None,
    description: "King & Balloon (Japan)",
    year: "1980",
    manufacturer: "Namco",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KINGBALLJ_REGIONS,
};

static FROGGERMC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1031.15",
        size: 0x1000,
        crc32: 0x4B7C8D11,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1032.16",
        size: 0x1000,
        crc32: 0xAC00B9D9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1033.33",
        size: 0x1000,
        crc32: 0xBC1D6FBC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1034.34",
        size: 0x1000,
        crc32: 0x9EFE7399,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static FROGGERMC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1082.42",
        size: 0x1000,
        crc32: 0x802843C2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1035.43",
        size: 0x800,
        crc32: 0x14E74148,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FROGGERMC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1037.1h",
        size: 0x800,
        crc32: 0x05F7D883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1036.1k",
        size: 0x800,
        crc32: 0x658745F8,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGGERMC_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91.6l",
    size: 0x20,
    crc32: 0x413703BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGGERMC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERMC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERMC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGGERMC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGERMC_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `froggermc`.
pub static FROGGERMC_DESC: RomSetDesc = RomSetDesc {
    shortname: "froggermc",
    parent: Some("frogger"),
    bios: None,
    description: "Frogger (Moon Cresta hardware)",
    year: "1981",
    manufacturer: "Konami (Sega license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGGERMC_REGIONS,
};

static FROGG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p1.bin", size: 0x800, crc32: 0x1762B266, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p2.bin",
        size: 0x800,
        crc32: 0x322F3916,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p3.bin",
        size: 0x800,
        crc32: 0x28BD6151,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p4.bin",
        size: 0x800,
        crc32: 0x5A69AB18,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p5.bin",
        size: 0x800,
        crc32: 0xB4F17745,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p6.bin",
        size: 0x800,
        crc32: 0x34BE71B5,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p7.bin",
        size: 0x800,
        crc32: 0xDE3EDC8C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static FROGG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "k.bin", size: 0x800, crc32: 0x05F7D883, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "h.bin",
        size: 0x800,
        crc32: 0x658745F8,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91.6l",
    size: 0x20,
    crc32: 0x413703BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `frogg`.
pub static FROGG_DESC: RomSetDesc = RomSetDesc {
    shortname: "frogg",
    parent: Some("frogger"),
    bios: None,
    description: "Frog (bootleg on Galaxian hardware)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGG_REGIONS,
};

static FROGGEG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "f1-2716-satellite_low.bin",
        size: 0x800,
        crc32: 0x1762B266,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f2-2716-satellite_low.bin",
        size: 0x800,
        crc32: 0xC4037087,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f3-2716-satellite_low.bin",
        size: 0x800,
        crc32: 0x28BD6151,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f4-2516-satellite_low.bin",
        size: 0x800,
        crc32: 0x5A69AB18,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f5-2516-satellite_up.bin",
        size: 0x800,
        crc32: 0x7ACFD5E3,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f6-2716-satellite_up.bin",
        size: 0x800,
        crc32: 0x0CBDF821,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f7-2716-satellite_up.bin",
        size: 0x800,
        crc32: 0xDE3EDC8C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static FROGGEG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "fr8-2716.bin",
        size: 0x800,
        crc32: 0x05F7D883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fr7-2716.bin",
        size: 0x800,
        crc32: 0x658745F8,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGGEG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.bin",
    size: 0x20,
    crc32: 0xC5F12BC3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGGEG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGEG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGGEG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGEG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `froggeg`.
pub static FROGGEG_DESC: RomSetDesc = RomSetDesc {
    shortname: "froggeg",
    parent: Some("frogger"),
    bios: None,
    description: "Frog (Hermatic, bootleg on Galaxian hardware from Electro Game)",
    year: "1981",
    manufacturer: "bootleg (Hermatic)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGGEG_REGIONS,
};

static FROGGERVD_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frogvd_r1-libro-s1.ac9",
        size: 0x800,
        crc32: 0x81C2020E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogvd_r2-libro-s2.ae9",
        size: 0x800,
        crc32: 0xA892AB61,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogvd_r3-libro-s3.af9",
        size: 0x800,
        crc32: 0x637A2FF8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogvd_r4-libro-s4.ah9",
        size: 0x800,
        crc32: 0x1DC9AB15,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogvd_r5-libro-s5.aj9",
        size: 0x800,
        crc32: 0x35E11CD2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogvd_r6-libro-s6.al9",
        size: 0x800,
        crc32: 0x5DB899ED,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static FROGGERVD_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frogvd_r11-ot1.bc5",
        size: 0x800,
        crc32: 0x79326EFE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogvd_r12-ot2.bd5",
        size: 0x800,
        crc32: 0x7380A48F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogvd_r13-ot3.be5",
        size: 0x800,
        crc32: 0x31D7EB27,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FROGGERVD_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frogvd_r9-libro-c1.af9",
        size: 0x800,
        crc32: 0x05F7D883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogvd_r10-libro-c2.ah9",
        size: 0x800,
        crc32: 0x658745F8,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGGERVD_REG_3_ENTRIES: &[RomEntry] = &[];

static FROGGERVD_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "frogvd.5e",
    size: 0x20,
    crc32: 0xC5F12BC3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGGERVD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERVD_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERVD_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGGERVD_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGERVD_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms_raw",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGERVD_REG_4_ENTRIES,
    },
];

static FROGGERVD_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "proms_raw",
        src_offset: 0x0,
        dst_region: "proms",
        dst_offset: 0x0,
        len: 0x4,
    },
    RomPatchOp::Copy {
        src_region: "proms_raw",
        src_offset: 0x4,
        dst_region: "proms",
        dst_offset: 0x10,
        len: 0x4,
    },
    RomPatchOp::Copy {
        src_region: "proms_raw",
        src_offset: 0x8,
        dst_region: "proms",
        dst_offset: 0x4,
        len: 0x4,
    },
    RomPatchOp::Copy {
        src_region: "proms_raw",
        src_offset: 0xc,
        dst_region: "proms",
        dst_offset: 0x14,
        len: 0x4,
    },
    RomPatchOp::Copy {
        src_region: "proms_raw",
        src_offset: 0x10,
        dst_region: "proms",
        dst_offset: 0x8,
        len: 0x4,
    },
    RomPatchOp::Copy {
        src_region: "proms_raw",
        src_offset: 0x14,
        dst_region: "proms",
        dst_offset: 0x18,
        len: 0x4,
    },
    RomPatchOp::Copy {
        src_region: "proms_raw",
        src_offset: 0x18,
        dst_region: "proms",
        dst_offset: 0xc,
        len: 0x4,
    },
    RomPatchOp::Copy {
        src_region: "proms_raw",
        src_offset: 0x1c,
        dst_region: "proms",
        dst_offset: 0x1c,
        len: 0x4,
    },
];

/// ROM set descriptor for `froggervd`.
pub static FROGGERVD_DESC: RomSetDesc = RomSetDesc {
    shortname: "froggervd",
    parent: Some("frogger"),
    bios: None,
    description: "Frogger (Hermatic, bootleg on Scramble hardware from Video Dens)",
    year: "1981",
    manufacturer: "bootleg (Hermatic)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGGERVD_REGIONS,
};

static QUAAK_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1f.bin", size: 0x800, crc32: 0x5D0E2716, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2f.bin",
        size: 0x800,
        crc32: 0xCFBF8219,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3f.bin",
        size: 0x800,
        crc32: 0xCBB17731,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4f.bin",
        size: 0x800,
        crc32: 0x817FF82D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5f.bin",
        size: 0x800,
        crc32: 0x5A8DD54B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6f.bin",
        size: 0x800,
        crc32: 0xE1D46369,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static QUAAK_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a.bin", size: 0x800, crc32: 0xB4C2180E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b.bin",
        size: 0x800,
        crc32: 0xA1AAE0BC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c.bin",
        size: 0x800,
        crc32: 0x9D88FD0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static QUAAK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7h.bin", size: 0x800, crc32: 0x28350F17, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "8h.bin",
        size: 0x800,
        crc32: 0xE080F942,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static QUAAK_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "n82s123.bin",
    size: 0x20,
    crc32: 0xA35EC965,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static QUAAK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: QUAAK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: QUAAK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: QUAAK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: QUAAK_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `quaak`.
pub static QUAAK_DESC: RomSetDesc = RomSetDesc {
    shortname: "quaak",
    parent: Some("frogger"),
    bios: None,
    description: "Quaak (bootleg of Frogger)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: QUAAK_REGIONS,
};

static FROGGERAM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.d2", size: 0x800, crc32: 0xB680E622, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2.e2", size: 0x800, crc32: 0x32C56A50, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "3.f2",
        size: 0x800,
        crc32: 0x4223A053,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.h2",
        size: 0x800,
        crc32: 0xBCD02AA7,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.j2",
        size: 0x800,
        crc32: 0xB11B36F7,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.l2",
        size: 0x800,
        crc32: 0xA239048A,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static FROGGERAM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "top7.c5",
        size: 0x800,
        crc32: 0xB4C2180E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b.bin",
        size: 0x800,
        crc32: 0xA1AAE0BC,
        offset: 0x800,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "c.bin",
        size: 0x800,
        crc32: 0x9D88FD0A,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
];

static FROGGERAM_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "bl7h", size: 0x800, crc32: 0x05F7D883, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "bl8h", size: 0x800, crc32: 0x658745F8, offset: 0x800, flags: RomFlags::NONE },
];

static FROGGERAM_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "n82s123.bin",
    size: 0x20,
    crc32: 0xA35EC965,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGGERAM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERAM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERAM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGGERAM_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGERAM_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `froggeram`.
pub static FROGGERAM_DESC: RomSetDesc = RomSetDesc {
    shortname: "froggeram",
    parent: Some("frogger"),
    bios: None,
    description: "Frogger (bootleg on Amigo? hardware)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGGERAM_REGIONS,
};

static TURTLES_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "turt_vid.2c",
        size: 0x1000,
        crc32: 0xEC5E61FB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "turt_vid.2e",
        size: 0x1000,
        crc32: 0xFD10821E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "turt_vid.2f",
        size: 0x1000,
        crc32: 0xDDCFC5FA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "turt_vid.2h",
        size: 0x1000,
        crc32: 0x9E71696C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "turt_vid.2j",
        size: 0x1000,
        crc32: 0xFCD49FEF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static TURTLES_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "turt_snd.5c",
        size: 0x1000,
        crc32: 0xF0C30F9A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "turt_snd.5d",
        size: 0x1000,
        crc32: 0xAF5FC43C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TURTLES_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "turt_vid.5h",
        size: 0x800,
        crc32: 0xE5999D52,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "turt_vid.5f",
        size: 0x800,
        crc32: 0xC3FFD655,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static TURTLES_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "turtles.clr",
    size: 0x20,
    crc32: 0xF3EF02DD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TURTLES_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TURTLES_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TURTLES_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TURTLES_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TURTLES_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `turtles`.
pub static TURTLES_DESC: RomSetDesc = RomSetDesc {
    shortname: "turtles",
    parent: None,
    bios: None,
    description: "Turtles",
    year: "1981",
    manufacturer: "Konami (Stern Electronics license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TURTLES_REGIONS,
};

static TURPIN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "m1", size: 0x1000, crc32: 0x89177473, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "m2", size: 0x1000, crc32: 0x4C6CA5C6, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "m3", size: 0x1000, crc32: 0x62291652, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry {
        name: "turt_vid.2h",
        size: 0x1000,
        crc32: 0x9E71696C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "m5", size: 0x1000, crc32: 0x7D2600F2, offset: 0x4000, flags: RomFlags::NONE },
];

static TURPIN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "turt_snd.5c",
        size: 0x1000,
        crc32: 0xF0C30F9A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "turt_snd.5d",
        size: 0x1000,
        crc32: 0xAF5FC43C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TURPIN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "turt_vid.5h",
        size: 0x800,
        crc32: 0xE5999D52,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "turt_vid.5f",
        size: 0x800,
        crc32: 0xC3FFD655,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static TURPIN_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "turtles.clr",
    size: 0x20,
    crc32: 0xF3EF02DD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TURPIN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TURPIN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TURPIN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TURPIN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TURPIN_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `turpin`.
pub static TURPIN_DESC: RomSetDesc = RomSetDesc {
    shortname: "turpin",
    parent: Some("turtles"),
    bios: None,
    description: "Turpin",
    year: "1981",
    manufacturer: "Konami (Sega license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TURPIN_REGIONS,
};

static G_600_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "600_vid.2c",
        size: 0x1000,
        crc32: 0x8EE090AE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "600_vid.2e",
        size: 0x1000,
        crc32: 0x45BFAFF2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "600_vid.2f",
        size: 0x1000,
        crc32: 0x9F4C8ED7,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "600_vid.2h",
        size: 0x1000,
        crc32: 0xA92EF056,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "600_vid.2j",
        size: 0x1000,
        crc32: 0x6DADD72D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static G_600_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "600_snd.5c",
        size: 0x1000,
        crc32: 0x1773C68E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "600_snd.5d",
        size: 0x1000,
        crc32: 0xA311B998,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static G_600_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "600_vid.5h",
        size: 0x800,
        crc32: 0x006C3D56,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "600_vid.5f",
        size: 0x800,
        crc32: 0x7DBC0426,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static G_600_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "turtles.clr",
    size: 0x20,
    crc32: 0xF3EF02DD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static G_600_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: G_600_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: G_600_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: G_600_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: G_600_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `600`.
pub static G_600_DESC: RomSetDesc = RomSetDesc {
    shortname: "600",
    parent: Some("turtles"),
    bios: None,
    description: "600",
    year: "1981",
    manufacturer: "Konami",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: G_600_REGIONS,
};

static TURPINS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "t1.bin",
        size: 0x1000,
        crc32: 0x89DD50CC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t3.bin",
        size: 0x1000,
        crc32: 0x9562DC29,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t4.bin",
        size: 0x1000,
        crc32: 0x62291652,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t5.bin",
        size: 0x1000,
        crc32: 0x804118E8,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t2.bin",
        size: 0x1000,
        crc32: 0x8024F678,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static TURPINS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "8tur.bin",
        size: 0x1000,
        crc32: 0xC97ED8AB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5tur.bin",
        size: 0x1000,
        crc32: 0xAF5FC43C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TURPINS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "tur.4f", size: 0x800, crc32: 0xE5999D52, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "tur.5f",
        size: 0x800,
        crc32: 0xC3FFD655,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static TURPINS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "turtles.clr",
    size: 0x20,
    crc32: 0xF3EF02DD,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static TURPINS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TURPINS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TURPINS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TURPINS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TURPINS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `turpins`.
pub static TURPINS_DESC: RomSetDesc = RomSetDesc {
    shortname: "turpins",
    parent: Some("turtles"),
    bios: None,
    description: "Turpin (bootleg on Super Cobra hardware)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TURPINS_REGIONS,
};

static TURPINNV_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2532.2c",
        size: 0x1000,
        crc32: 0xF8E1EDEE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2532.2f",
        size: 0x1000,
        crc32: 0xCDF884BA,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2532.2j",
        size: 0x1000,
        crc32: 0xBF7D4F3B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2532.2m",
        size: 0x1000,
        crc32: 0xEC9D0E04,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2532.2p",
        size: 0x1000,
        crc32: 0xC1C4D304,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static TURPINNV_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2532.5c",
        size: 0x1000,
        crc32: 0xF0C30F9A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2532.5d",
        size: 0x1000,
        crc32: 0xAF5FC43C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static TURPINNV_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2716.5f",
        size: 0x800,
        crc32: 0xE5999D52,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716.5h",
        size: 0x800,
        crc32: 0xC3FFD655,
        offset: 0x800,
        flags: RomFlags::BAD_DUMP,
    },
];

static TURPINNV_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "74s288.6e",
    size: 0x20,
    crc32: 0xC5F12BC3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TURPINNV_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TURPINNV_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TURPINNV_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TURPINNV_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TURPINNV_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `turpinnv`.
pub static TURPINNV_DESC: RomSetDesc = RomSetDesc {
    shortname: "turpinnv",
    parent: Some("turtles"),
    bios: None,
    description: "Turpin (Novatronic bootleg)",
    year: "1981",
    manufacturer: "bootleg (Novatronic)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TURPINNV_REGIONS,
};

static AMIDAR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.2c", size: 0x1000, crc32: 0x621B74DE, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.2e",
        size: 0x1000,
        crc32: 0x38538B98,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.2f",
        size: 0x1000,
        crc32: 0x099ECB24,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.2h",
        size: 0x1000,
        crc32: 0xBA149A93,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.2j",
        size: 0x1000,
        crc32: 0xEECC1ABF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static AMIDAR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "s1.5c", size: 0x1000, crc32: 0x8CA7B750, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "s2.5d",
        size: 0x1000,
        crc32: 0x9B5BDC0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static AMIDAR_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "c2.5f", size: 0x800, crc32: 0x2CFE5EDE, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "c2.5d",
        size: 0x800,
        crc32: 0x57C4FD0D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static AMIDAR_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "amidar.clr",
    size: 0x20,
    crc32: 0xF940DCC3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AMIDAR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDAR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDAR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: AMIDAR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AMIDAR_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `amidar`.
pub static AMIDAR_DESC: RomSetDesc = RomSetDesc {
    shortname: "amidar",
    parent: None,
    bios: None,
    description: "Amidar",
    year: "1982",
    manufacturer: "Konami",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMIDAR_REGIONS,
};

static AMIDAR1_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "amidar.2c",
        size: 0x1000,
        crc32: 0xC294BF27,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidar.2e",
        size: 0x1000,
        crc32: 0xE6E96826,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidar.2f",
        size: 0x1000,
        crc32: 0x3656BE6F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidar.2h",
        size: 0x1000,
        crc32: 0x1BE170BD,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static AMIDAR1_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "amidar.5c",
        size: 0x1000,
        crc32: 0xC4B66AE4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidar.5d",
        size: 0x1000,
        crc32: 0x806785AF,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static AMIDAR1_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "amidar.5f",
        size: 0x800,
        crc32: 0x5E51E84D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidar.5h",
        size: 0x800,
        crc32: 0x2F7F1C30,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static AMIDAR1_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "amidar.clr",
    size: 0x20,
    crc32: 0xF940DCC3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AMIDAR1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDAR1_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDAR1_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: AMIDAR1_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AMIDAR1_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `amidar1`.
pub static AMIDAR1_DESC: RomSetDesc = RomSetDesc {
    shortname: "amidar1",
    parent: Some("amidar"),
    bios: None,
    description: "Amidar (older)",
    year: "1981",
    manufacturer: "Konami",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMIDAR1_REGIONS,
};

static AMIDARU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "amidarus.2c",
        size: 0x1000,
        crc32: 0x951E0792,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidarus.2e",
        size: 0x1000,
        crc32: 0xA1A3A136,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidarus.2f",
        size: 0x1000,
        crc32: 0xA5121BF5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidarus.2h",
        size: 0x1000,
        crc32: 0x051D1C7F,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidarus.2j",
        size: 0x1000,
        crc32: 0x351F00D5,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static AMIDARU_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "amidarus.5c",
        size: 0x1000,
        crc32: 0x8CA7B750,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidarus.5d",
        size: 0x1000,
        crc32: 0x9B5BDC0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static AMIDARU_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "amidarus.5f",
        size: 0x800,
        crc32: 0x2CFE5EDE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidarus.5h",
        size: 0x800,
        crc32: 0x57C4FD0D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static AMIDARU_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "amidar.clr",
    size: 0x20,
    crc32: 0xF940DCC3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AMIDARU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDARU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDARU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: AMIDARU_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AMIDARU_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `amidaru`.
pub static AMIDARU_DESC: RomSetDesc = RomSetDesc {
    shortname: "amidaru",
    parent: Some("amidar"),
    bios: None,
    description: "Amidar (Stern Electronics)",
    year: "1982",
    manufacturer: "Konami (Stern Electronics license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMIDARU_REGIONS,
};

static AMIDARO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "107.2cd",
        size: 0x1000,
        crc32: 0xC52536BE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "108.2fg",
        size: 0x1000,
        crc32: 0x38538B98,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "109.2fg",
        size: 0x1000,
        crc32: 0x69907F0F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "110.2h",
        size: 0x1000,
        crc32: 0xBA149A93,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "111.2j",
        size: 0x1000,
        crc32: 0x20D01C2E,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static AMIDARO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "amidarus.5c",
        size: 0x1000,
        crc32: 0x8CA7B750,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidarus.5d",
        size: 0x1000,
        crc32: 0x9B5BDC0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static AMIDARO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "amidarus.5f",
        size: 0x800,
        crc32: 0x2CFE5EDE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "113.5h",
        size: 0x800,
        crc32: 0xBCDCE168,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static AMIDARO_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "amidar.clr",
    size: 0x20,
    crc32: 0xF940DCC3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AMIDARO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDARO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDARO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: AMIDARO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AMIDARO_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `amidaro`.
pub static AMIDARO_DESC: RomSetDesc = RomSetDesc {
    shortname: "amidaro",
    parent: Some("amidar"),
    bios: None,
    description: "Amidar (Olympia)",
    year: "1982",
    manufacturer: "Konami (Olympia license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMIDARO_REGIONS,
};

static AMIDARB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ami2gor.2c",
        size: 0x1000,
        crc32: 0x9AD2DCD2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.2f",
        size: 0x1000,
        crc32: 0x66282FF5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.2j",
        size: 0x1000,
        crc32: 0xB0860E31,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.2m",
        size: 0x1000,
        crc32: 0x4A4086C9,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static AMIDARB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "8.11d", size: 0x1000, crc32: 0x8CA7B750, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "9.9d",
        size: 0x1000,
        crc32: 0x9B5BDC0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static AMIDARB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5.5f", size: 0x800, crc32: 0x2082AD0A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "6.5h", size: 0x800, crc32: 0x3029F94F, offset: 0x800, flags: RomFlags::NONE },
];

static AMIDARB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "n82s123n.6e",
    size: 0x20,
    crc32: 0x01004D3F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AMIDARB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDARB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDARB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: AMIDARB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AMIDARB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `amidarb`.
pub static AMIDARB_DESC: RomSetDesc = RomSetDesc {
    shortname: "amidarb",
    parent: Some("amidar"),
    bios: None,
    description: "Amidar (bootleg, set 1)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMIDARB_REGIONS,
};

static AMIDARB2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "am1.k1", size: 0x800, crc32: 0xA2536585, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "am2.k2",
        size: 0x800,
        crc32: 0xF4038373,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "am4.k4",
        size: 0x1000,
        crc32: 0x9C82A4EB,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "am5.k5",
        size: 0x1000,
        crc32: 0x8EA9BD18,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "am6.k6",
        size: 0x1000,
        crc32: 0xE5ABE8EA,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "am3.k3",
        size: 0x800,
        crc32: 0xE4CBB827,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static AMIDARB2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "am.hj", size: 0x800, crc32: 0x2082AD0A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "am.kl",
        size: 0x800,
        crc32: 0x3029F94F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static AMIDARB2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "74s288.l6",
    size: 0x20,
    crc32: 0xAA1F7F5E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AMIDARB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDARB2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: AMIDARB2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AMIDARB2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `amidarb2`.
pub static AMIDARB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "amidarb2",
    parent: Some("amidar"),
    bios: None,
    description: "Amidar (bootleg, set 2)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMIDARB2_REGIONS,
};

static AMIDARC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "amigal-a-bottom-2732.bin",
        size: 0x1000,
        crc32: 0x9B142B3C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amigal-b-2732.bin",
        size: 0x1000,
        crc32: 0x66282FF5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amigal-c-2732.bin",
        size: 0x1000,
        crc32: 0x76E2512B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amigal-f-2732.bin",
        size: 0x1000,
        crc32: 0x5871842D,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amigal-a-upper-2716.bin",
        size: 0x800,
        crc32: 0xF1944274,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static AMIDARC_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "amigal-i-2716.bin",
    size: 0x800,
    crc32: 0x2082AD0A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AMIDARC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.bin",
    size: 0x20,
    crc32: 0xC5F12BC3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AMIDARC_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "amigal-h-2732.bin",
    size: 0x1000,
    crc32: 0x8F774D5A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AMIDARC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDARC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: AMIDARC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AMIDARC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: AMIDARC_REG_3_ENTRIES,
    },
];

static AMIDARC_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x800,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
];

/// ROM set descriptor for `amidarc`.
pub static AMIDARC_DESC: RomSetDesc = RomSetDesc {
    shortname: "amidarc",
    parent: Some("amidar"),
    bios: None,
    description: "Amidar (Cirsa bootleg)",
    year: "1982",
    manufacturer: "bootleg (Cirsa)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMIDARC_REGIONS,
};

static AMIGO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2732.a1",
        size: 0x1000,
        crc32: 0x930DC856,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2732.a2",
        size: 0x1000,
        crc32: 0x66282FF5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2732.a3",
        size: 0x1000,
        crc32: 0xE9D3DC76,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2732.a4",
        size: 0x1000,
        crc32: 0x4A4086C9,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static AMIGO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "amidarus.5c",
        size: 0x1000,
        crc32: 0x8CA7B750,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidarus.5d",
        size: 0x1000,
        crc32: 0x9B5BDC0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static AMIGO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2716.a6",
        size: 0x800,
        crc32: 0x2082AD0A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716.a5",
        size: 0x800,
        crc32: 0x3029F94F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static AMIGO_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "amidar.clr",
    size: 0x20,
    crc32: 0xF940DCC3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AMIGO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIGO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIGO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: AMIGO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AMIGO_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `amigo`.
pub static AMIGO_DESC: RomSetDesc = RomSetDesc {
    shortname: "amigo",
    parent: Some("amidar"),
    bios: None,
    description: "Amigo (bootleg of Amidar, set 1)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMIGO_REGIONS,
};

static AMIGO2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a1.10l",
        size: 0x1000,
        crc32: 0xE4AEAC3F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2.9l",
        size: 0x1000,
        crc32: 0x66AE3320,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a3.8l",
        size: 0x1000,
        crc32: 0xC369B877,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a4.7l",
        size: 0x1000,
        crc32: 0x2194A1D3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static AMIGO2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a7.3b", size: 0x1000, crc32: 0x8CA7B750, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "a8.4b",
        size: 0x1000,
        crc32: 0x9B5BDC0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static AMIGO2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a6.3h", size: 0x800, crc32: 0x2082AD0A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "a5.5h",
        size: 0x800,
        crc32: 0x3029F94F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static AMIGO2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sn74s288n.1k",
    size: 0x20,
    crc32: 0x01004D3F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AMIGO2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIGO2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIGO2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: AMIGO2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AMIGO2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `amigo2`.
pub static AMIGO2_DESC: RomSetDesc = RomSetDesc {
    shortname: "amigo2",
    parent: Some("amidar"),
    bios: None,
    description: "Amigo (bootleg of Amidar, set 2)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMIGO2_REGIONS,
};

static AMIDARS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "am2d", size: 0x800, crc32: 0x24B79547, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "am2e", size: 0x800, crc32: 0x4C64161E, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "am2f",
        size: 0x800,
        crc32: 0xB3987A72,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "am2h",
        size: 0x800,
        crc32: 0x29873461,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "am2j",
        size: 0x800,
        crc32: 0x0FDD54D8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "am2l",
        size: 0x800,
        crc32: 0x5382F7ED,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "am2m",
        size: 0x800,
        crc32: 0x1D7109E9,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "am2p",
        size: 0x800,
        crc32: 0xC9163AC6,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static AMIDARS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "amidarus.5c",
        size: 0x1000,
        crc32: 0x8CA7B750,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "amidarus.5d",
        size: 0x1000,
        crc32: 0x9B5BDC0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static AMIDARS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2716.a6",
        size: 0x800,
        crc32: 0x2082AD0A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716.a5",
        size: 0x800,
        crc32: 0x3029F94F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static AMIDARS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "amidar.clr",
    size: 0x20,
    crc32: 0xF940DCC3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AMIDARS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDARS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AMIDARS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: AMIDARS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AMIDARS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `amidars`.
pub static AMIDARS_DESC: RomSetDesc = RomSetDesc {
    shortname: "amidars",
    parent: Some("amidar"),
    bios: None,
    description: "Amidar (Scramble hardware)",
    year: "1982",
    manufacturer: "Konami",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMIDARS_REGIONS,
};

static MANDINGA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x800, crc32: 0xAC6B2F96, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x800,
        crc32: 0x4C64161E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x800,
        crc32: 0x2AACCF1A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x800,
        crc32: 0x29873461,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x800,
        crc32: 0xA684578C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x800,
        crc32: 0x5382F7ED,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x800,
        crc32: 0x1D7109E9,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x800,
        crc32: 0x049855AD,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MANDINGA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "11.bin",
        size: 0x1000,
        crc32: 0x8CA7B750,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "12.bin",
        size: 0x1000,
        crc32: 0x9B5BDC0A,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
];

static MANDINGA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9.bin", size: 0x800, crc32: 0x09ED5818, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "10.bin",
        size: 0x800,
        crc32: 0x3029F94F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MANDINGA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6e.bin",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MANDINGA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MANDINGA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MANDINGA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MANDINGA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MANDINGA_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mandinga`.
pub static MANDINGA_DESC: RomSetDesc = RomSetDesc {
    shortname: "mandinga",
    parent: Some("amidar"),
    bios: None,
    description: "Mandinga (Artemi bootleg of Amidar)",
    year: "1982",
    manufacturer: "bootleg (Artemi)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MANDINGA_REGIONS,
};

static MANDINGAEG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "eg-01.2c",
        size: 0x800,
        crc32: 0x9E765A39,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg-02.2e",
        size: 0x800,
        crc32: 0x4C64161E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg-03.2f",
        size: 0x800,
        crc32: 0xB3987A72,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg-04.2h",
        size: 0x800,
        crc32: 0x29873461,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg-05.2j",
        size: 0x800,
        crc32: 0xA684578C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg-06.2l",
        size: 0x800,
        crc32: 0x5382F7ED,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg-07.2m",
        size: 0x800,
        crc32: 0x1D7109E9,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg-08.2p",
        size: 0x800,
        crc32: 0xCF52FB24,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MANDINGAEG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "eg-m11s.5c",
        size: 0x1000,
        crc32: 0x8CA7B750,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "eg-m12s.5d",
        size: 0x1000,
        crc32: 0x9B5BDC0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MANDINGAEG_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "eg-09.5f",
        size: 0x800,
        crc32: 0x09ED5818,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eg-10.5h",
        size: 0x800,
        crc32: 0x3029F94F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MANDINGAEG_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eg-mb7051.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MANDINGAEG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MANDINGAEG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MANDINGAEG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MANDINGAEG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MANDINGAEG_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mandingaeg`.
pub static MANDINGAEG_DESC: RomSetDesc = RomSetDesc {
    shortname: "mandingaeg",
    parent: Some("amidar"),
    bios: None,
    description: "Mandinga (Electrogame S.A. bootleg of Amidar)",
    year: "1982",
    manufacturer: "bootleg (Electrogame S.A.)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MANDINGAEG_REGIONS,
};

static MANDINGAG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "am2732.2c",
        size: 0x1000,
        crc32: 0x792CB087,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "am2732.2f",
        size: 0x1000,
        crc32: 0xF7E2061C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2732.2j",
        size: 0x1000,
        crc32: 0x25E07E4F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "am2732.2m",
        size: 0x1000,
        crc32: 0x79B7B4CE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MANDINGAG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2532.5c",
        size: 0x1000,
        crc32: 0x8CA7B750,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2532.5d",
        size: 0x1000,
        crc32: 0x9B5BDC0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MANDINGAG_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "am2716.5f",
        size: 0x800,
        crc32: 0x7E7F1E67,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "am2716.5h",
        size: 0x800,
        crc32: 0x3029F94F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MANDINGAG_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "74288.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MANDINGAG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MANDINGAG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MANDINGAG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MANDINGAG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MANDINGAG_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mandingag`.
pub static MANDINGAG_DESC: RomSetDesc = RomSetDesc {
    shortname: "mandingag",
    parent: Some("amidar"),
    bios: None,
    description: "Mandinga (bootleg of Amidar)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MANDINGAG_REGIONS,
};

static MANDINKA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x800, crc32: 0xAD332C55, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x800,
        crc32: 0x2CB90C95,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x800,
        crc32: 0x5C7C74D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x800,
        crc32: 0x57FE5A01,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "no_id_2.bin",
        size: 0x800,
        crc32: 0x83B91651,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x800,
        crc32: 0x33DFCA98,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x800,
        crc32: 0xB6B835E3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "no_id_1.bin",
        size: 0x800,
        crc32: 0xD6721955,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static MANDINKA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1a_sonido.bin",
        size: 0x1000,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "2b_sonido.bin",
        size: 0x1000,
        crc32: 0xE8AF1D77,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
];

static MANDINKA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9.bin", size: 0x800, crc32: 0x2082AD0A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "10.bin",
        size: 0x800,
        crc32: 0x3029F94F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MANDINKA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "7603-5.bin",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MANDINKA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MANDINKA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MANDINKA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MANDINKA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MANDINKA_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mandinka`.
pub static MANDINKA_DESC: RomSetDesc = RomSetDesc {
    shortname: "mandinka",
    parent: Some("amidar"),
    bios: None,
    description: "Mandinka (bootleg of Amidar)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MANDINKA_REGIONS,
};

static MANDINGARF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2716-mg1.bin",
        size: 0x800,
        crc32: 0xA684A494,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-mg2.bin",
        size: 0x800,
        crc32: 0xF4038373,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-mg3.bin",
        size: 0x800,
        crc32: 0x96842877,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-mg4.bin",
        size: 0x800,
        crc32: 0x29873461,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-mg5.bin",
        size: 0x800,
        crc32: 0x400CF1BB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-mg6.bin",
        size: 0x800,
        crc32: 0x5382F7ED,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-mg7.bin",
        size: 0x800,
        crc32: 0xE78D0C6D,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-mg8.bin",
        size: 0x800,
        crc32: 0x8A4018AE,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-mg11.bin",
        size: 0x800,
        crc32: 0xD8BF57E7,
        offset: 0xc000,
        flags: RomFlags::BAD_DUMP,
    },
];

static MANDINGARF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2716-mg9.bin",
        size: 0x800,
        crc32: 0x2082AD0A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-mg10.bin",
        size: 0x800,
        crc32: 0x1891FC68,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MANDINGARF_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6e.bin",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static MANDINGARF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MANDINGARF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MANDINGARF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MANDINGARF_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mandingarf`.
pub static MANDINGARF_DESC: RomSetDesc = RomSetDesc {
    shortname: "mandingarf",
    parent: Some("amidar"),
    bios: None,
    description: "Mandanga (bootleg of Mandinga on Galaxian hardware, set 1)",
    year: "1982",
    manufacturer: "bootleg (Recreativos Franco S.A.)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MANDINGARF_REGIONS,
};

static MANDINGAC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2716-4.bin",
        size: 0x800,
        crc32: 0xA684A494,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-3.bin",
        size: 0x800,
        crc32: 0xF4038373,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-1.bin",
        size: 0x800,
        crc32: 0x96842877,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-9.bin",
        size: 0x800,
        crc32: 0xB69F9F71,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-8.bin",
        size: 0x800,
        crc32: 0x400CF1BB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-7.bin",
        size: 0x800,
        crc32: 0x5382F7ED,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-6.bin",
        size: 0x800,
        crc32: 0xC4E63305,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-5.bin",
        size: 0x800,
        crc32: 0x8A4018AE,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-2.bin",
        size: 0x800,
        crc32: 0xD8BF57E7,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static MANDINGAC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2716-10.bin",
        size: 0x800,
        crc32: 0x2082AD0A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-11.bin",
        size: 0x800,
        crc32: 0x1891FC68,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MANDINGAC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.bin",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MANDINGAC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MANDINGAC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MANDINGAC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MANDINGAC_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mandingac`.
pub static MANDINGAC_DESC: RomSetDesc = RomSetDesc {
    shortname: "mandingac",
    parent: Some("amidar"),
    bios: None,
    description: "Mandanga (bootleg of Mandinga on Galaxian hardware, set 2)",
    year: "1982",
    manufacturer: "bootleg (Centromatic)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MANDINGAC_REGIONS,
};

static OLMANDINGO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "olmandingo_1.bin",
        size: 0x800,
        crc32: 0xB5B9FCD9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "olmandingo_2.bin",
        size: 0x800,
        crc32: 0xF4038373,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "olmandingo_3.bin",
        size: 0x800,
        crc32: 0x96842877,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "olmandingo_4.bin",
        size: 0x800,
        crc32: 0xCB1E8437,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "olmandingo_5.bin",
        size: 0x800,
        crc32: 0x3F536791,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "olmandingo_6.bin",
        size: 0x800,
        crc32: 0x5382F7ED,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "olmandingo_7.bin",
        size: 0x800,
        crc32: 0xE78D0C6D,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "olmandingo_8.bin",
        size: 0x800,
        crc32: 0x8A4018AE,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "olmandingo_9.bin",
        size: 0x800,
        crc32: 0xE4CBB827,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static OLMANDINGO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "olmandingo_jh.bin",
        size: 0x800,
        crc32: 0x09ED5818,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "olmandingo_lk.bin",
        size: 0x800,
        crc32: 0x3029F94F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static OLMANDINGO_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "olmandingo_pr.bin",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static OLMANDINGO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: OLMANDINGO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: OLMANDINGO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: OLMANDINGO_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `olmandingo`.
pub static OLMANDINGO_DESC: RomSetDesc = RomSetDesc {
    shortname: "olmandingo",
    parent: Some("amidar"),
    bios: None,
    description: "Olivmandingo (Spanish bootleg of Mandinga on Galaxian hardware, set 1)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: OLMANDINGO_REGIONS,
};

static OLMANDINGC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "omc_1-2716.bin",
        size: 0x800,
        crc32: 0xB5B9FCD9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omc_2-2716.bin",
        size: 0x800,
        crc32: 0xF4038373,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omc_4-2716.bin",
        size: 0x800,
        crc32: 0x96842877,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omc_5-2516.bin",
        size: 0x800,
        crc32: 0x29873461,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omc_6-2516.bin",
        size: 0x800,
        crc32: 0x3F536791,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omc_7-2516.bin",
        size: 0x800,
        crc32: 0x5382F7ED,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omc_8-2716.bin",
        size: 0x800,
        crc32: 0xE78D0C6D,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omc_9-2516.bin",
        size: 0x800,
        crc32: 0x8A4018AE,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omc_3-2716.bin",
        size: 0x800,
        crc32: 0xE4CBB827,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static OLMANDINGC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "omc_10-2516.bin",
        size: 0x800,
        crc32: 0x2C51F2F1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "omc_11-2716.bin",
        size: 0x800,
        crc32: 0x3029F94F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static OLMANDINGC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "omc_27s19.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static OLMANDINGC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: OLMANDINGC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: OLMANDINGC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: OLMANDINGC_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `olmandingc`.
pub static OLMANDINGC_DESC: RomSetDesc = RomSetDesc {
    shortname: "olmandingc",
    parent: Some("amidar"),
    bios: None,
    description: "Olivmandingo (Spanish bootleg of Mandinga on Galaxian hardware, set 2)",
    year: "1982",
    manufacturer: "bootleg (Calfesa)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: OLMANDINGC_REGIONS,
};

static THEEND_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic13_1t.bin",
        size: 0x800,
        crc32: 0x93E555BA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic14_2t.bin",
        size: 0x800,
        crc32: 0x2DE7AD27,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic15_3t.bin",
        size: 0x800,
        crc32: 0x035F750B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic16_4t.bin",
        size: 0x800,
        crc32: 0x61286B5C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic17_5t.bin",
        size: 0x800,
        crc32: 0x434A8F68,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic18_6t.bin",
        size: 0x800,
        crc32: 0xDC4CC786,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static THEEND_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic56_1.bin",
        size: 0x800,
        crc32: 0x7A141F29,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic55_2.bin",
        size: 0x800,
        crc32: 0x218497C1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static THEEND_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic30_2c.bin",
        size: 0x800,
        crc32: 0x68CCF7BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic31_1c.bin",
        size: 0x800,
        crc32: 0x4A48C999,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static THEEND_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6331-1j.86",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static THEEND_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: THEEND_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: THEEND_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: THEEND_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: THEEND_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `theend`.
pub static THEEND_DESC: RomSetDesc = RomSetDesc {
    shortname: "theend",
    parent: None,
    bios: None,
    description: "The End",
    year: "1980",
    manufacturer: "Konami",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEEND_REGIONS,
};

static THEENDS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "the_end_ra3_13.ic13",
        size: 0x800,
        crc32: 0x90E5AB14,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ra3_14.ic14",
        size: 0x800,
        crc32: 0x950F0A07,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ra3_15.ic15",
        size: 0x800,
        crc32: 0x6786BCF5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ra3_16.ic16",
        size: 0x800,
        crc32: 0x380A0017,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ra3_17.ic17",
        size: 0x800,
        crc32: 0xAF067B7F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ra3_18.ic18",
        size: 0x800,
        crc32: 0xA0411B93,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static THEENDS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "the_end_ra3_56.ic56",
        size: 0x800,
        crc32: 0x3B2C2F70,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ra2_55.ic55",
        size: 0x800,
        crc32: 0xE0429E50,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static THEENDS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "the_end_ra3_30.ic30",
        size: 0x800,
        crc32: 0x527FD384,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ra3_31.ic31",
        size: 0x800,
        crc32: 0xAF6D09B6,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static THEENDS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6331-1j.86",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static THEENDS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: THEENDS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: THEENDS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: THEENDS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: THEENDS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `theends`.
pub static THEENDS_DESC: RomSetDesc = RomSetDesc {
    shortname: "theends",
    parent: Some("theend"),
    bios: None,
    description: "The End (Stern Electronics)",
    year: "1980",
    manufacturer: "Konami (Stern Electronics license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEENDS_REGIONS,
};

static THEENDSS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "the_end_ss_2.bin",
        size: 0x800,
        crc32: 0x326E1F69,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ss.ic14",
        size: 0x800,
        crc32: 0x950F0A07,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ss_1.bin",
        size: 0x800,
        crc32: 0x93B47650,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ss.ic16",
        size: 0x800,
        crc32: 0x380A0017,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ss.ic17",
        size: 0x800,
        crc32: 0xAF067B7F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ss.ic18",
        size: 0x800,
        crc32: 0xA0411B93,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static THEENDSS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "the_end_ss.ic56",
        size: 0x800,
        crc32: 0x7A141F29,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ss.ic55",
        size: 0x800,
        crc32: 0x218497C1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static THEENDSS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "the_end_ss.ic30",
        size: 0x800,
        crc32: 0x527FD384,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "the_end_ss.ic31",
        size: 0x800,
        crc32: 0xAF6D09B6,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static THEENDSS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6331-1j.86",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static THEENDSS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: THEENDSS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: THEENDSS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: THEENDSS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: THEENDSS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `theendss`.
pub static THEENDSS_DESC: RomSetDesc = RomSetDesc {
    shortname: "theendss",
    parent: Some("theend"),
    bios: None,
    description: "The End (SegaSA / Sonic)",
    year: "1981",
    manufacturer: "bootleg (Sonic)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEENDSS_REGIONS,
};

static TAKEOFF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "0p.t.o.10l",
        size: 0x1000,
        crc32: 0x46712D43,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1p.t.o.9l",
        size: 0x1000,
        crc32: 0x10256742,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2p.t.o.8l",
        size: 0x1000,
        crc32: 0x5EE6660A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static TAKEOFF_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "0s.t.o.3b",
    size: 0x1000,
    crc32: 0xCDC9DA78,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TAKEOFF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ic30", size: 0x800, crc32: 0x527FD384, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "ic31", size: 0x800, crc32: 0xAF6D09B6, offset: 0x800, flags: RomFlags::NONE },
];

static TAKEOFF_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6331-1j.86",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TAKEOFF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TAKEOFF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TAKEOFF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TAKEOFF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TAKEOFF_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `takeoff`.
pub static TAKEOFF_DESC: RomSetDesc = RomSetDesc {
    shortname: "takeoff",
    parent: Some("theend"),
    bios: None,
    description: "Take Off (bootleg of The End)",
    year: "1981",
    manufacturer: "bootleg (Sidam)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TAKEOFF_REGIONS,
};

static SCRAMBLES2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2d", size: 0x800, crc32: 0xDEFAE436, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2e", size: 0x800, crc32: 0x136BF894, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "2f", size: 0x800, crc32: 0x539FF711, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "2h", size: 0x800, crc32: 0xB59360EB, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "2j", size: 0x800, crc32: 0xD5AEFBD5, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "2l", size: 0x800, crc32: 0xD6F0DFC9, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "2m", size: 0x800, crc32: 0xD69E0980, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "2p", size: 0x800, crc32: 0x4FC94E8C, offset: 0x3800, flags: RomFlags::NONE },
];

static SCRAMBLES2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ot1.5c", size: 0x800, crc32: 0xBCD297F0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ot2.5d",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ot3.5e",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCRAMBLES2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f", size: 0x800, crc32: 0x5F30311A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5h", size: 0x800, crc32: 0x516E029E, offset: 0x800, flags: RomFlags::NONE },
];

static SCRAMBLES2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCRAMBLES2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBLES2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBLES2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCRAMBLES2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCRAMBLES2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scrambles2`.
pub static SCRAMBLES2_DESC: RomSetDesc = RomSetDesc {
    shortname: "scrambles2",
    parent: Some("scramble"),
    bios: None,
    description: "Scramble (Stern Electronics, set 2)",
    year: "1981",
    manufacturer: "Konami (Stern Electronics license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCRAMBLES2_REGIONS,
};

static EXPLORER_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "10l.bin",
        size: 0x1000,
        crc32: 0xD5ADF626,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9l.bin",
        size: 0x1000,
        crc32: 0x48E32788,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8l.bin",
        size: 0x1000,
        crc32: 0xC0DBDBDE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7l.bin",
        size: 0x1000,
        crc32: 0x9B30D227,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static EXPLORER_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "3f.bin",
        size: 0x1000,
        crc32: 0x9FAF18CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4b.bin",
        size: 0x800,
        crc32: 0xE910B5C3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static EXPLORER_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "c2.5f", size: 0x800, crc32: 0x4708845B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "c1.5h",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static EXPLORER_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EXPLORER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: EXPLORER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: EXPLORER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: EXPLORER_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: EXPLORER_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `explorer`.
pub static EXPLORER_DESC: RomSetDesc = RomSetDesc {
    shortname: "explorer",
    parent: Some("scramble"),
    bios: None,
    description: "Explorer (bootleg of Scramble)",
    year: "1981",
    manufacturer: "bootleg (Sidam)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EXPLORER_REGIONS,
};

static NCENTURY_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "08.bin", size: 0x800, crc32: 0x6AF06290, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "04.bin",
        size: 0x800,
        crc32: 0xB82AC737,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "09.bin",
        size: 0x800,
        crc32: 0x1EFA0F6F,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "05.bin",
        size: 0x800,
        crc32: 0xDD380A22,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x800,
        crc32: 0x92980E72,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "06.bin",
        size: 0x800,
        crc32: 0x53CA2A3B,
        offset: 0x2800,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "11.bin",
        size: 0x800,
        crc32: 0x88AC07A0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "07.bin",
        size: 0x800,
        crc32: 0x70A731F1,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static NCENTURY_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "03.bin", size: 0x800, crc32: 0xBE037CF6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "02.bin",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "01.bin",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static NCENTURY_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "12.bin", size: 0x800, crc32: 0x4708845B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "13.bin",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static NCENTURY_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static NCENTURY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NCENTURY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NCENTURY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: NCENTURY_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: NCENTURY_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `ncentury`.
pub static NCENTURY_DESC: RomSetDesc = RomSetDesc {
    shortname: "ncentury",
    parent: Some("scramble"),
    bios: None,
    description: "New Century (Spanish bootleg of Scramble)",
    year: "1981",
    manufacturer: "bootleg (Petaco S.A.)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NCENTURY_REGIONS,
};

static SCRAMMR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "301.cd2",
        size: 0x1000,
        crc32: 0x680C9355,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "302.e2",
        size: 0x1000,
        crc32: 0x5B500C90,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "303.fg2",
        size: 0x1000,
        crc32: 0x179E1C1F,
        offset: 0x2000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "304.h2",
        size: 0x1000,
        crc32: 0xB66C90D6,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static SCRAMMR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "305.c5",
        size: 0x1000,
        crc32: 0x684A0866,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "313.d5",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCRAMMR_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "310.h5", size: 0x800, crc32: 0x4708845B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "309.fg5",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCRAMMR_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "74188.k6",
    size: 0x20,
    crc32: 0xAEC6CB4E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCRAMMR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SCRAMMR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: SCRAMMR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCRAMMR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCRAMMR_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scrammr`.
pub static SCRAMMR_DESC: RomSetDesc = RomSetDesc {
    shortname: "scrammr",
    parent: Some("scramble"),
    bios: None,
    description: "Scramble (Model Racing, Italian bootleg)",
    year: "1981",
    manufacturer: "bootleg (Model Racing)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCRAMMR_REGIONS,
};

static SCRAMBLEBUN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "s1", size: 0x800, crc32: 0x2609EFDC, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "s2", size: 0x800, crc32: 0xB82AC737, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "s3", size: 0x800, crc32: 0xEEC265EE, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "34", size: 0x800, crc32: 0xDD380A22, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "35", size: 0x800, crc32: 0x92980E72, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "36", size: 0x800, crc32: 0x9FD96374, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "37", size: 0x800, crc32: 0x88AC07A0, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "38", size: 0x800, crc32: 0x75232E09, offset: 0x3800, flags: RomFlags::NONE },
];

static SCRAMBLEBUN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1.5c",
        size: 0x800,
        crc32: 0xBE037CF6,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "2.5d",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "3.5e",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
];

static SCRAMBLEBUN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "c2", size: 0x800, crc32: 0x4708845B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "c1", size: 0x800, crc32: 0x11FD2887, offset: 0x800, flags: RomFlags::NONE },
];

static SCRAMBLEBUN_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static SCRAMBLEBUN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBLEBUN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBLEBUN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCRAMBLEBUN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCRAMBLEBUN_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scramblebun`.
pub static SCRAMBLEBUN_DESC: RomSetDesc = RomSetDesc {
    shortname: "scramblebun",
    parent: Some("scramble"),
    bios: None,
    description: "Scramble (unknown bootleg)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCRAMBLEBUN_REGIONS,
};

static ASTROAMB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.sub", size: 0x1000, crc32: 0x99533FCD, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.7h",
        size: 0x1000,
        crc32: 0x45FD250D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.7k",
        size: 0x1000,
        crc32: 0xD67EEDDE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.7l",
        size: 0x1000,
        crc32: 0xE4B038FD,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static ASTROAMB_REG_1_ENTRIES: &[RomEntry] = &[];

static ASTROAMB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6l",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ASTROAMB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a.1h", size: 0x1000, crc32: 0x72E5CA44, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b.1l",
        size: 0x1000,
        crc32: 0xD3846F2B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static ASTROAMB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ASTROAMB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ASTROAMB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ASTROAMB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ASTROAMB_REG_3_ENTRIES,
    },
];

static ASTROAMB_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x0,
        dst_region: "gfx1",
        dst_offset: 0x0,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "gfx1_raw",
        src_offset: 0x1000,
        dst_region: "gfx1",
        dst_offset: 0x800,
        len: 0x800,
    },
];

/// ROM set descriptor for `astroamb`.
pub static ASTROAMB_DESC: RomSetDesc = RomSetDesc {
    shortname: "astroamb",
    parent: Some("scramble"),
    bios: None,
    description: "Astro Ambush (Scramble bootleg on Galaxian hardware)",
    year: "1981",
    manufacturer: "bootleg (U.C.E.)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ASTROAMB_REGIONS,
};

static SEAINV_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.b1", size: 0x800, crc32: 0x0ED16457, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.b23",
        size: 0x800,
        crc32: 0x7AE91AB4,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.b4",
        size: 0x800,
        crc32: 0x334E3352,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.b5",
        size: 0x800,
        crc32: 0xDD380A22,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.1a",
        size: 0x800,
        crc32: 0x3466BF92,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.a23",
        size: 0x800,
        crc32: 0x07E6D94D,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.a34",
        size: 0x800,
        crc32: 0x88AC07A0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.a5",
        size: 0x800,
        crc32: 0x041D70F9,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SEAINV_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9.jh1", size: 0x800, crc32: 0x029763DE, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "10.1kl",
        size: 0x800,
        crc32: 0x768A94D0,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SEAINV_REG_2_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "a.6l", size: 0x20, crc32: 0x4E3CAEAB, offset: 0x0, flags: RomFlags::NONE }];

static SEAINV_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SEAINV_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SEAINV_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SEAINV_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `seainv`.
pub static SEAINV_DESC: RomSetDesc = RomSetDesc {
    shortname: "seainv",
    parent: Some("scramble"),
    bios: None,
    description: "Sea Invasion",
    year: "1981",
    manufacturer: "Hoei",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SEAINV_REGIONS,
};

static ATLANTIS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2c", size: 0x800, crc32: 0x0E485B9A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2e", size: 0x800, crc32: 0xC1640513, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "2f", size: 0x800, crc32: 0xEEC265EE, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "2h", size: 0x800, crc32: 0xA5D2E442, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "2j", size: 0x800, crc32: 0x45F7CF34, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "2l", size: 0x800, crc32: 0xF335B96B, offset: 0x2800, flags: RomFlags::NONE },
];

static ATLANTIS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ot1.5c", size: 0x800, crc32: 0xBCD297F0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ot2.5d",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ot3.5e",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static ATLANTIS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f", size: 0x800, crc32: 0x57F9C6B9, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5h", size: 0x800, crc32: 0xE989F325, offset: 0x800, flags: RomFlags::NONE },
];

static ATLANTIS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ATLANTIS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ATLANTIS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ATLANTIS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ATLANTIS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ATLANTIS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `atlantis`.
pub static ATLANTIS_DESC: RomSetDesc = RomSetDesc {
    shortname: "atlantis",
    parent: None,
    bios: None,
    description: "Battle of Atlantis (set 1)",
    year: "1981",
    manufacturer: "Comsoft",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ATLANTIS_REGIONS,
};

static ATLANTIS2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "boa_1.2c",
        size: 0x800,
        crc32: 0xAD348089,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boa_2.2e",
        size: 0x800,
        crc32: 0xCAA705D1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boa_3.2f",
        size: 0x800,
        crc32: 0xAC5E9EC1,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boa_4.2h",
        size: 0x800,
        crc32: 0x04792D90,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boa_5.2j",
        size: 0x800,
        crc32: 0x45F7CF34,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boa_6.2l",
        size: 0x800,
        crc32: 0xB297BD4B,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boa_7.2m",
        size: 0x800,
        crc32: 0xA50BF8D5,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boa_8.2p",
        size: 0x800,
        crc32: 0xD2C5C984,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static ATLANTIS2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "boa_11.5c",
        size: 0x800,
        crc32: 0xBE037CF6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boa_12.5d",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boa_13.5e",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static ATLANTIS2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "boa_9.5f",
        size: 0x800,
        crc32: 0x55CD5ACD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boa_10.5h",
        size: 0x800,
        crc32: 0x72E773B8,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ATLANTIS2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ATLANTIS2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ATLANTIS2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ATLANTIS2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ATLANTIS2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ATLANTIS2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `atlantis2`.
pub static ATLANTIS2_DESC: RomSetDesc = RomSetDesc {
    shortname: "atlantis2",
    parent: Some("atlantis"),
    bios: None,
    description: "Battle of Atlantis (set 2)",
    year: "1981",
    manufacturer: "Comsoft",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ATLANTIS2_REGIONS,
};

static OZON1_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom1.bin",
        size: 0x1000,
        crc32: 0x54899E8B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom2.bin",
        size: 0x1000,
        crc32: 0x3C90FBFC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom3.bin",
        size: 0x1000,
        crc32: 0x79FE313B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static OZON1_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom7.bin",
        size: 0x800,
        crc32: 0x464285E8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom8.bin",
        size: 0x800,
        crc32: 0x92056DCC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static OZON1_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ozon1.clr",
    size: 0x20,
    crc32: 0x605EA6E9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static OZON1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: OZON1_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: OZON1_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: OZON1_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `ozon1`.
pub static OZON1_DESC: RomSetDesc = RomSetDesc {
    shortname: "ozon1",
    parent: None,
    bios: None,
    description: "Ozon I",
    year: "1983",
    manufacturer: "Proma",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: OZON1_REGIONS,
};

static CKONGS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_2c.bin",
        size: 0x1000,
        crc32: 0x49A8C234,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_2e.bin",
        size: 0x1000,
        crc32: 0xF1B667F1,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_2f.bin",
        size: 0x1000,
        crc32: 0xB194B75D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_2h.bin",
        size: 0x1000,
        crc32: 0x2052BA8A,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_2j.bin",
        size: 0x1000,
        crc32: 0xB377AFD0,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_2l.bin",
        size: 0x1000,
        crc32: 0xFE65E691,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static CKONGS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "turt_snd.5c",
        size: 0x1000,
        crc32: 0xF0C30F9A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "snd_5d.bin",
        size: 0x1000,
        crc32: 0x892C9547,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static CKONGS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_5f.bin",
        size: 0x1000,
        crc32: 0x7866D2CB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_5h.bin",
        size: 0x1000,
        crc32: 0x7311A101,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static CKONGS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "vid_6e.bin",
    size: 0x20,
    crc32: 0x5039AF97,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CKONGS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: CKONGS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CKONGS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CKONGS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CKONGS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `ckongs`.
pub static CKONGS_DESC: RomSetDesc = RomSetDesc {
    shortname: "ckongs",
    parent: Some("ckong"),
    bios: None,
    description: "Crazy Kong (bootleg on Scramble hardware)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CKONGS_REGIONS,
};

static JUNGSUB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "j1.2b", size: 0x1000, crc32: 0x15735D45, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "j2.2d",
        size: 0x1000,
        crc32: 0x7147A43D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j3.3b",
        size: 0x1000,
        crc32: 0xF65484EE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jc4.3d",
        size: 0x1000,
        crc32: 0x16D23732,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static JUNGSUB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "j13.1c", size: 0x800, crc32: 0x414B011E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "j14.1d",
        size: 0x800,
        crc32: 0x1F8C6A58,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static JUNGSUB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "j9.4b", size: 0x800, crc32: 0x230E6B60, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "j10.4c",
        size: 0x800,
        crc32: 0x4B32A431,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jc11.4d",
        size: 0x800,
        crc32: 0x5DEE4E2D,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "jc12.4f",
        size: 0x800,
        crc32: 0x6DE4827A,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static JUNGSUB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "kap.cpu",
    size: 0x20,
    crc32: 0x27EFA693,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static JUNGSUB_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.6e",
    size: 0x20,
    crc32: 0x2430F47C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static JUNGSUB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JUNGSUB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JUNGSUB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: JUNGSUB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "cpuprom",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: JUNGSUB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: JUNGSUB_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `jungsub`.
pub static JUNGSUB_DESC: RomSetDesc = RomSetDesc {
    shortname: "jungsub",
    parent: Some("jungler"),
    bios: None,
    description: "Jungler (Subelectro, bootleg on Scramble hardware)",
    year: "1981",
    manufacturer: "bootleg (Subelectro)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JUNGSUB_REGIONS,
};

static SCORPION_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.2d", size: 0x1000, crc32: 0xBA1219B4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.2f",
        size: 0x1000,
        crc32: 0xC3909AB6,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.2g",
        size: 0x1000,
        crc32: 0x43261352,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.2h",
        size: 0x1000,
        crc32: 0xABA2276A,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static SCORPION_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "igr_scorpion_32_a4.ic12",
        size: 0x1000,
        crc32: 0x361B8A36,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_a5.ic13",
        size: 0x1000,
        crc32: 0xADDECDD4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCORPION_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "igr_scorpion_32_f5.ic72",
        size: 0x1000,
        crc32: 0x1E5DA9D6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_h5.ic73",
        size: 0x1000,
        crc32: 0xA57ADB0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCORPION_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "igr_scorpion_32_a3.ic25",
        size: 0x1000,
        crc32: 0x04ABF178,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_a2.ic24",
        size: 0x1000,
        crc32: 0x90352DD4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_a1.ic23",
        size: 0x1000,
        crc32: 0x3BF2452D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static SCORPION_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331_6e.ic59",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCORPION_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "5.2k",
    size: 0x1000,
    crc32: 0x952F78F2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCORPION_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCORPION_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCORPION_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SCORPION_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "digitalker",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: SCORPION_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCORPION_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCORPION_REG_5_ENTRIES,
    },
];

static SCORPION_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x6000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x5800,
        len: 0x800,
    },
];

/// ROM set descriptor for `scorpion`.
pub static SCORPION_DESC: RomSetDesc = RomSetDesc {
    shortname: "scorpion",
    parent: None,
    bios: None,
    description: "Scorpion (set 1)",
    year: "1982",
    manufacturer: "Zaccaria",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCORPION_REGIONS,
};

static SCORPIONA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "igr_scorpion_32_d2.ic109",
        size: 0x1000,
        crc32: 0xC5B9DAEB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_e2.ic110",
        size: 0x1000,
        crc32: 0x82308D05,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_g2.ic111",
        size: 0x1000,
        crc32: 0x756B09CD,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_h2.ic112",
        size: 0x1000,
        crc32: 0x667AD8BE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_16_k2.ic113",
        size: 0x800,
        crc32: 0x42EC34D8,
        offset: 0x5800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_16_l2.ic114",
        size: 0x800,
        crc32: 0x6623DA33,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static SCORPIONA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "igr_scorpion_32_a4.ic12",
        size: 0x1000,
        crc32: 0x361B8A36,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_a5.ic13",
        size: 0x1000,
        crc32: 0xADDECDD4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCORPIONA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "igr_scorpion_32_f5.ic72",
        size: 0x1000,
        crc32: 0x1E5DA9D6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_h5.ic73",
        size: 0x1000,
        crc32: 0xA57ADB0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCORPIONA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "igr_scorpion_32_a3.ic25",
        size: 0x1000,
        crc32: 0x04ABF178,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_a2.ic24",
        size: 0x1000,
        crc32: 0x90352DD4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_a1.ic23",
        size: 0x1000,
        crc32: 0x3BF2452D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static SCORPIONA_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331_6e.ic59",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCORPIONA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCORPIONA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCORPIONA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SCORPIONA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "digitalker",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: SCORPIONA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCORPIONA_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `scorpiona`.
pub static SCORPIONA_DESC: RomSetDesc = RomSetDesc {
    shortname: "scorpiona",
    parent: Some("scorpion"),
    bios: None,
    description: "Scorpion (set 2)",
    year: "1982",
    manufacturer: "Zaccaria",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCORPIONA_REGIONS,
};

static SCORPIONB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic109.2d",
        size: 0x1000,
        crc32: 0xF54688C9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic110.2e",
        size: 0x1000,
        crc32: 0x91AAAA12,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic111.2g",
        size: 0x1000,
        crc32: 0x4C3720DA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic112.2h",
        size: 0x1000,
        crc32: 0x53E2A983,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static SCORPIONB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "igr_scorpion_32_a4.ic12",
        size: 0x1000,
        crc32: 0x361B8A36,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_a5.ic13",
        size: 0x1000,
        crc32: 0xADDECDD4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCORPIONB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "igr_scorpion_32_f5.ic72",
        size: 0x1000,
        crc32: 0x1E5DA9D6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_h5.ic73",
        size: 0x1000,
        crc32: 0xA57ADB0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCORPIONB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "igr_scorpion_32_a3.ic25",
        size: 0x1000,
        crc32: 0x04ABF178,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_a2.ic24",
        size: 0x1000,
        crc32: 0x90352DD4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igr_scorpion_32_a1.ic23",
        size: 0x1000,
        crc32: 0x3BF2452D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static SCORPIONB_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331_6e.ic59",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCORPIONB_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic113.2k",
    size: 0x1000,
    crc32: 0xE4AD299A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCORPIONB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCORPIONB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCORPIONB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SCORPIONB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "digitalker",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: SCORPIONB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCORPIONB_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCORPIONB_REG_5_ENTRIES,
    },
];

static SCORPIONB_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x6000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x5800,
        len: 0x800,
    },
];

/// ROM set descriptor for `scorpionb`.
pub static SCORPIONB_DESC: RomSetDesc = RomSetDesc {
    shortname: "scorpionb",
    parent: Some("scorpion"),
    bios: None,
    description: "Scorpion (set 3)",
    year: "1982",
    manufacturer: "Zaccaria",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCORPIONB_REGIONS,
};

static SCORPIONMC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p1.bin", size: 0x800, crc32: 0x58818D88, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p2.bin",
        size: 0x800,
        crc32: 0x8BEC5F9F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p3.bin",
        size: 0x800,
        crc32: 0x24B7FDFF,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p4.bin",
        size: 0x800,
        crc32: 0x9082E2F0,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p5.bin",
        size: 0x800,
        crc32: 0x20387FC0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p6.bin",
        size: 0x800,
        crc32: 0xF66C48E1,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p7.bin",
        size: 0x800,
        crc32: 0x931E34C7,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p8.bin",
        size: 0x800,
        crc32: 0xAB5AB61D,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p9.bin",
        size: 0x1000,
        crc32: 0xB551B974,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p10.bin",
        size: 0x800,
        crc32: 0xA7BD8D20,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static SCORPIONMC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "h.bin", size: 0x1000, crc32: 0x1E5DA9D6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "k.bin",
        size: 0x1000,
        crc32: 0xA57ADB0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCORPIONMC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.bpr",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCORPIONMC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCORPIONMC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SCORPIONMC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCORPIONMC_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `scorpionmc`.
pub static SCORPIONMC_DESC: RomSetDesc = RomSetDesc {
    shortname: "scorpionmc",
    parent: Some("scorpion"),
    bios: None,
    description: "Scorpion (Moon Cresta hardware)",
    year: "19??",
    manufacturer: "bootleg? (Dorneer)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCORPIONMC_REGIONS,
};

static ARACNIS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "00sc.bin",
        size: 0x1000,
        crc32: 0xC7E0D6B9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "01sc.bin",
        size: 0x1000,
        crc32: 0x03EB27DC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "02sc.bin",
        size: 0x1000,
        crc32: 0xF3D49D4F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "03sc.bin",
        size: 0x1000,
        crc32: 0x0E741984,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "05sc.bin",
        size: 0x1000,
        crc32: 0xF27EE3E4,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "06sc.bin",
        size: 0x800,
        crc32: 0xFDFC2C82,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static ARACNIS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "08sc.1h",
        size: 0x1000,
        crc32: 0x1E5DA9D6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "07sc.1k",
        size: 0x1000,
        crc32: 0xA57ADB0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static ARACNIS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331-1.6l",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ARACNIS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ARACNIS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ARACNIS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ARACNIS_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `aracnis`.
pub static ARACNIS_DESC: RomSetDesc = RomSetDesc {
    shortname: "aracnis",
    parent: Some("scorpion"),
    bios: None,
    description: "Aracnis (bootleg of Scorpion on Moon Cresta hardware, set 1)",
    year: "19??",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ARACNIS_REGIONS,
};

static ARACNISA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "scorpio-5-2732.bin",
        size: 0x1000,
        crc32: 0xF27EE3E4,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scorpio-6-2716.bin",
        size: 0x800,
        crc32: 0xFDFC2C82,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static ARACNISA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "scorpio-c2-2732.bin",
        size: 0x1000,
        crc32: 0x1E5DA9D6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scorpio-c1-2732.bin",
        size: 0x1000,
        crc32: 0xA57ADB0A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static ARACNISA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.bin",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ARACNISA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "promboard-mmi6309.bin",
        size: 0x100,
        crc32: 0x62371A8F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "promboard-tbp28l22n.bin",
        size: 0x100,
        crc32: 0x43105CB0,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static ARACNISA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "scorpio-4-2732.bin",
        size: 0x1000,
        crc32: 0x76EAAE54,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scorpio-3-2732.bin",
        size: 0x1000,
        crc32: 0x915223B2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scorpio-1-2732.bin",
        size: 0x1000,
        crc32: 0x8FF99C15,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scorpio-2-2732.bin",
        size: 0x1000,
        crc32: 0x8682B604,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static ARACNISA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ARACNISA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ARACNISA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ARACNISA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "extraproms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: ARACNISA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ARACNISA_REG_4_ENTRIES,
    },
];

static ARACNISA_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x200,
        dst_region: "maincpu",
        dst_offset: 0x3200,
        len: 0xe00,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x1000,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1200,
        dst_region: "maincpu",
        dst_offset: 0x2200,
        len: 0xe00,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2200,
        dst_region: "maincpu",
        dst_offset: 0x200,
        len: 0xe00,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3000,
        dst_region: "maincpu",
        dst_offset: 0x3000,
        len: 0x200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3200,
        dst_region: "maincpu",
        dst_offset: 0x1200,
        len: 0xe00,
    },
];

/// ROM set descriptor for `aracnisa`.
pub static ARACNISA_DESC: RomSetDesc = RomSetDesc {
    shortname: "aracnisa",
    parent: Some("scorpion"),
    bios: None,
    description: "Aracnis (bootleg of Scorpion on Moon Cresta hardware, set 2)",
    year: "19??",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ARACNISA_REGIONS,
};

static SFX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1.1c",
        size: 0x1000,
        crc32: 0x1B3C48E7,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.1d",
        size: 0x1000,
        crc32: 0xED44950D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "23.1e",
        size: 0x1000,
        crc32: 0xF44A3CA0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27.1a",
        size: 0x1000,
        crc32: 0xED86839F,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "24.1g",
        size: 0x1000,
        crc32: 0xE6D7DC74,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.1h",
        size: 0x1000,
        crc32: 0xD1E8D390,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
];

static SFX_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5.5j", size: 0x1000, crc32: 0x59028FB6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6.6j",
        size: 0x1000,
        crc32: 0x5427670F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SFX_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.1j", size: 0x1000, crc32: 0x2F172C58, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.2j",
        size: 0x1000,
        crc32: 0xA6AD2F6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.3j",
        size: 0x1000,
        crc32: 0xFA1274FA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.4j",
        size: 0x1000,
        crc32: 0x1CD33F3A,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.3h",
        size: 0x1000,
        crc32: 0xB833A15B,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.4h",
        size: 0x1000,
        crc32: 0xCBD76EC2,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SFX_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "28.5a", size: 0x1000, crc32: 0xD73A8252, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "29.5c",
        size: 0x1000,
        crc32: 0x1401CCF2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SFX_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6331.9g",
    size: 0x20,
    crc32: 0xCA1D9CCD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SFX_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sfx_b-0.1j",
    size: 0x2000,
    crc32: 0xE5BC6952,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SFX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SFX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SFX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SFX_REG_2_ENTRIES,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x2000, fill_byte: 0x00, entries: SFX_REG_3_ENTRIES },
    RomRegionDesc { name: "proms", total_size: 0x20, fill_byte: 0x00, entries: SFX_REG_4_ENTRIES },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SFX_REG_5_ENTRIES,
    },
];

static SFX_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x1000,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0xe000,
        len: 0x1000,
    },
];

/// ROM set descriptor for `sfx`.
pub static SFX_DESC: RomSetDesc = RomSetDesc {
    shortname: "sfx",
    parent: None,
    bios: None,
    description: "SF-X",
    year: "1983",
    manufacturer: "Nihon Game (Tokyo Nichibutsu license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 216,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SFX_REGIONS,
};

static SKELAGON_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "31.bin",
        size: 0x1000,
        crc32: 0xAE6F8647,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "32.bin",
        size: 0x1000,
        crc32: 0xA28C5838,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "33.bin",
        size: 0x1000,
        crc32: 0x32F7E99C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "37.bin",
        size: 0x1000,
        crc32: 0x47F68A31,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "24.bin",
        size: 0x1000,
        crc32: 0xE6D7DC74,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "35.bin",
        size: 0x1000,
        crc32: 0x5B2A0158,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "36.bin",
        size: 0x1000,
        crc32: 0xF53EAD29,
        offset: 0xe000,
        flags: RomFlags::BAD_DUMP,
    },
];

static SKELAGON_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5.5j", size: 0x1000, crc32: 0x59028FB6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6.6j",
        size: 0x1000,
        crc32: 0x5427670F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SKELAGON_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.1j", size: 0x1000, crc32: 0x2F172C58, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.2j",
        size: 0x1000,
        crc32: 0xA6AD2F6B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.3j",
        size: 0x1000,
        crc32: 0xFA1274FA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.4j",
        size: 0x1000,
        crc32: 0x1CD33F3A,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x1000,
        crc32: 0x2C719DE2,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x1000,
        crc32: 0x350379DD,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SKELAGON_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "38.bin",
        size: 0x1000,
        crc32: 0x2FFFA8B1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "39.bin",
        size: 0x1000,
        crc32: 0xA854B5DE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SKELAGON_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6331.9g",
    size: 0x20,
    crc32: 0xCA1D9CCD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SKELAGON_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sfx_b-0.1j",
    size: 0x2000,
    crc32: 0xE5BC6952,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static SKELAGON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SKELAGON_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SKELAGON_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SKELAGON_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SKELAGON_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SKELAGON_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SKELAGON_REG_5_ENTRIES,
    },
];

static SKELAGON_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x1000,
    },
    RomPatchOp::Fill { dst_region: "maincpu", dst_offset: 0x24, len: 0x1, value: 0xCA },
];

/// ROM set descriptor for `skelagon`.
pub static SKELAGON_DESC: RomSetDesc = RomSetDesc {
    shortname: "skelagon",
    parent: Some("sfx"),
    bios: None,
    description: "Skelagon",
    year: "1983",
    manufacturer: "Nihon Game (Nichibutsu USA license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 216,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SKELAGON_REGIONS,
};

static MONSTERZ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b-1e.a1",
        size: 0x1000,
        crc32: 0x97886542,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-2e.c1",
        size: 0x1000,
        crc32: 0x184FFCB4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-3e.d1",
        size: 0x1000,
        crc32: 0xB7B10AC7,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-4e.e1",
        size: 0x1000,
        crc32: 0xFB02C736,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-5e.g1",
        size: 0x1000,
        crc32: 0xB2788AB9,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-6e.h1",
        size: 0x1000,
        crc32: 0x77D7AA8D,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
];

static MONSTERZ_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-5e.k5",
        size: 0x1000,
        crc32: 0xB5BCDB4E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-6.k6",
        size: 0x1000,
        crc32: 0x24832B2E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-7e.k7",
        size: 0x1000,
        crc32: 0x20EBEA81,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-8.k8",
        size: 0x1000,
        crc32: 0xB833A15B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-9.k9",
        size: 0x1000,
        crc32: 0xCBD76EC2,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static MONSTERZ_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-1e.k1",
        size: 0x1000,
        crc32: 0xB88BA44E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-2.k2",
        size: 0x1000,
        crc32: 0x8913C94E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-3e.k3",
        size: 0x1000,
        crc32: 0xA8FA5095,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-4.k4",
        size: 0x1000,
        crc32: 0x93F81317,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MONSTERZ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b-7e.a5",
        size: 0x1000,
        crc32: 0xDDD4158D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-8e.c5",
        size: 0x1000,
        crc32: 0xB1331B4C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MONSTERZ_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.g9",
    size: 0x20,
    crc32: 0xB7EA00D7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MONSTERZ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MONSTERZ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MONSTERZ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MONSTERZ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MONSTERZ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MONSTERZ_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `monsterz`.
pub static MONSTERZ_DESC: RomSetDesc = RomSetDesc {
    shortname: "monsterz",
    parent: None,
    bios: None,
    description: "Monster Zero (set 1)",
    year: "1982",
    manufacturer: "Nihon Game",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 216,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MONSTERZ_REGIONS,
};

static MONSTERZA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b-1.a1",
        size: 0x1000,
        crc32: 0x97886542,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-2.b1",
        size: 0x1000,
        crc32: 0x184FFCB4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-3.c1",
        size: 0x1000,
        crc32: 0xB7B10AC7,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-4.e1",
        size: 0x1000,
        crc32: 0xFB02C736,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-5.f1",
        size: 0x1000,
        crc32: 0x43BE6F5B,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-6.k1",
        size: 0x1000,
        crc32: 0xA21AE2F6,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
];

static MONSTERZA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-5.kj5",
        size: 0x1000,
        crc32: 0xB5BCDB4E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-6.kj6",
        size: 0x1000,
        crc32: 0x24832B2E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-7.kj7",
        size: 0x1000,
        crc32: 0x20EBEA81,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-8.kj8",
        size: 0x1000,
        crc32: 0xB833A15B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-9.kj9",
        size: 0x1000,
        crc32: 0xCBD76EC2,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static MONSTERZA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-1.kj1",
        size: 0x1000,
        crc32: 0xB88BA44E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-2.kj2",
        size: 0x1000,
        crc32: 0x8913C94E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-3.kj3",
        size: 0x1000,
        crc32: 0xA8FA5095,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-4.kj4",
        size: 0x1000,
        crc32: 0x93F81317,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MONSTERZA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b-7.a5",
        size: 0x1000,
        crc32: 0xDDD4158D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-8.b5",
        size: 0x1000,
        crc32: 0xB1331B4C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MONSTERZA_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.g9",
    size: 0x20,
    crc32: 0xB7EA00D7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MONSTERZA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MONSTERZA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MONSTERZA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MONSTERZA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MONSTERZA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MONSTERZA_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `monsterza`.
pub static MONSTERZA_DESC: RomSetDesc = RomSetDesc {
    shortname: "monsterza",
    parent: Some("monsterz"),
    bios: None,
    description: "Monster Zero (set 2)",
    year: "1982",
    manufacturer: "Nihon Game",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 216,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MONSTERZA_REGIONS,
};

static SCOBRA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr1265.2c",
        size: 0x1000,
        crc32: 0xA0744B3F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "2e", size: 0x1000, crc32: 0x8E7245CD, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry {
        name: "epr1267.2f",
        size: 0x1000,
        crc32: 0x47A4E6FB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "2h", size: 0x1000, crc32: 0x7244F21C, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry {
        name: "epr1269.2j",
        size: 0x1000,
        crc32: 0xE1F8A801,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "2l", size: 0x1000, crc32: 0xD52AFFDE, offset: 0x5000, flags: RomFlags::NONE },
];

static SCOBRA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5c", size: 0x800, crc32: 0xD4346959, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5d", size: 0x800, crc32: 0xCC025D95, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "5e", size: 0x800, crc32: 0x1628C53F, offset: 0x1000, flags: RomFlags::NONE },
];

static SCOBRA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr1274.5h",
        size: 0x800,
        crc32: 0x64D113B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1273.5f",
        size: 0x800,
        crc32: 0xA96316D3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCOBRA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x9B87F90D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCOBRA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCOBRA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCOBRA_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scobra`.
pub static SCOBRA_DESC: RomSetDesc = RomSetDesc {
    shortname: "scobra",
    parent: None,
    bios: None,
    description: "Super Cobra",
    year: "1981",
    manufacturer: "Konami",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCOBRA_REGIONS,
};

static SCOBRASE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr1265.2c",
        size: 0x1000,
        crc32: 0xA0744B3F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1266.2e",
        size: 0x1000,
        crc32: 0x65306279,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1267.2f",
        size: 0x1000,
        crc32: 0x47A4E6FB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1268.2h",
        size: 0x1000,
        crc32: 0x53EECAF2,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1269.2j",
        size: 0x1000,
        crc32: 0xE1F8A801,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1270.2l",
        size: 0x1000,
        crc32: 0xF7709710,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SCOBRASE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr1275.5c",
        size: 0x800,
        crc32: 0xDEEB0DD3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1276.5d",
        size: 0x800,
        crc32: 0x872C1A74,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1277.5e",
        size: 0x800,
        crc32: 0xCCD7A110,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCOBRASE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr1274.5h",
        size: 0x800,
        crc32: 0x64D113B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1273.5f",
        size: 0x800,
        crc32: 0xA96316D3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCOBRASE_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr1278.6e",
    size: 0x20,
    crc32: 0xFD35C561,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCOBRASE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRASE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRASE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCOBRASE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCOBRASE_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scobrase`.
pub static SCOBRASE_DESC: RomSetDesc = RomSetDesc {
    shortname: "scobrase",
    parent: Some("scobra"),
    bios: None,
    description: "Super Cobra (Sega)",
    year: "1981",
    manufacturer: "Konami (Sega license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCOBRASE_REGIONS,
};

static SCOBRAS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "scobra2c.bin",
        size: 0x1000,
        crc32: 0xE15ADE38,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2e.bin",
        size: 0x1000,
        crc32: 0xA270E44D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2f.bin",
        size: 0x1000,
        crc32: 0xBDD70346,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2h.bin",
        size: 0x1000,
        crc32: 0xDCA5EC31,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2j.bin",
        size: 0x1000,
        crc32: 0x0D8F6B6E,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2l.bin",
        size: 0x1000,
        crc32: 0x6F80F3A9,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SCOBRAS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr1275.5c",
        size: 0x800,
        crc32: 0xDEEB0DD3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1276.5d",
        size: 0x800,
        crc32: 0x872C1A74,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1277.5e",
        size: 0x800,
        crc32: 0xCCD7A110,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCOBRAS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr1274.5h",
        size: 0x800,
        crc32: 0x64D113B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1273.5f",
        size: 0x800,
        crc32: 0xA96316D3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCOBRAS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x9B87F90D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCOBRAS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRAS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRAS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCOBRAS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCOBRAS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scobras`.
pub static SCOBRAS_DESC: RomSetDesc = RomSetDesc {
    shortname: "scobras",
    parent: Some("scobra"),
    bios: None,
    description: "Super Cobra (Stern Electronics)",
    year: "1981",
    manufacturer: "Konami (Stern Electronics license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCOBRAS_REGIONS,
};

static SCOBRAE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "super cobra ra1 2c 1981.2c",
        size: 0x1000,
        crc32: 0xBA9D4152,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "super cobra ra1 2e 1981.2e",
        size: 0x1000,
        crc32: 0xF9B77B27,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "super cobra ra1 2f 1981.2f",
        size: 0x1000,
        crc32: 0xE6109C2C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "super cobra ra1 2h 1981.2h",
        size: 0x1000,
        crc32: 0x8762735B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "super cobra ra1 2j 1981.2j",
        size: 0x1000,
        crc32: 0x5648F404,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "super cobra ra1 2l 1981.2l",
        size: 0x1000,
        crc32: 0x34476CC3,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SCOBRAE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "super cobra ra1 5f 1981.5f",
        size: 0x800,
        crc32: 0x64D113B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "super cobra ra1 5h 1981.5h",
        size: 0x800,
        crc32: 0xA96316D3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCOBRAE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "super cobra ra1 5c 1981.5c",
        size: 0x800,
        crc32: 0xDEEB0DD3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "super cobra ra1 5d 1981.5d",
        size: 0x800,
        crc32: 0x872C1A74,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "super cobra ra1 5e 1981.5e",
        size: 0x800,
        crc32: 0xCCD7A110,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCOBRAE_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ss1.6e",
    size: 0x20,
    crc32: 0xFD35C561,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCOBRAE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRAE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCOBRAE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRAE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCOBRAE_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scobrae`.
pub static SCOBRAE_DESC: RomSetDesc = RomSetDesc {
    shortname: "scobrae",
    parent: Some("scobra"),
    bios: None,
    description: "Super Cobra (Stern Electronics) (encrypted, KONATEC XC-103SS CPU)",
    year: "1981",
    manufacturer: "Konami (Stern Electronics license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCOBRAE_REGIONS,
};

static SCOBRAE2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2c", size: 0x1000, crc32: 0x5F38340B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2e", size: 0x1000, crc32: 0xA3EDCDB4, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "2f", size: 0x1000, crc32: 0xC6291EA6, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "2h", size: 0x1000, crc32: 0xC2197FAC, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "2j", size: 0x1000, crc32: 0x80B8270F, offset: 0x4000, flags: RomFlags::NONE },
    RomEntry { name: "2l", size: 0x1000, crc32: 0xF03475F6, offset: 0x5000, flags: RomFlags::NONE },
];

static SCOBRAE2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f", size: 0x800, crc32: 0x64D113B4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5h", size: 0x800, crc32: 0xA96316D3, offset: 0x800, flags: RomFlags::NONE },
];

static SCOBRAE2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5c", size: 0x800, crc32: 0xD4346959, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5d", size: 0x800, crc32: 0xCC025D95, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "5e", size: 0x800, crc32: 0x1628C53F, offset: 0x1000, flags: RomFlags::NONE },
];

static SCOBRAE2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x9B87F90D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCOBRAE2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRAE2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCOBRAE2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRAE2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCOBRAE2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scobrae2`.
pub static SCOBRAE2_DESC: RomSetDesc = RomSetDesc {
    shortname: "scobrae2",
    parent: Some("scobra"),
    bios: None,
    description: "Super Cobra (encrypted)",
    year: "1981",
    manufacturer: "Konami",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCOBRAE2_REGIONS,
};

static SCOBRAB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_2c.bin",
        size: 0x800,
        crc32: 0xAEDDF391,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_2e.bin",
        size: 0x800,
        crc32: 0x72B57EB7,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2e.bin",
        size: 0x1000,
        crc32: 0xA270E44D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2f.bin",
        size: 0x1000,
        crc32: 0xBDD70346,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2h.bin",
        size: 0x1000,
        crc32: 0xDCA5EC31,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2j.bin",
        size: 0x1000,
        crc32: 0x0D8F6B6E,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2l.bin",
        size: 0x1000,
        crc32: 0x6F80F3A9,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SCOBRAB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr1275.5c",
        size: 0x800,
        crc32: 0xDEEB0DD3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1276.5d",
        size: 0x800,
        crc32: 0x872C1A74,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1277.5e",
        size: 0x800,
        crc32: 0xCCD7A110,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCOBRAB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr1274.5h",
        size: 0x800,
        crc32: 0x64D113B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1273.5f",
        size: 0x800,
        crc32: 0xA96316D3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCOBRAB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x9B87F90D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCOBRAB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRAB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRAB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCOBRAB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCOBRAB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scobrab`.
pub static SCOBRAB_DESC: RomSetDesc = RomSetDesc {
    shortname: "scobrab",
    parent: Some("scobra"),
    bios: None,
    description: "Super Cobra (bootleg, set 1)",
    year: "1981",
    manufacturer: "bootleg (Karateco)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCOBRAB_REGIONS,
};

static SCOBRAG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2c_32.bin",
        size: 0x1000,
        crc32: 0x04FFAB61,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2e_32.bin",
        size: 0x1000,
        crc32: 0xF82A52DE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2f_32.bin",
        size: 0x1000,
        crc32: 0x9DEE81CC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2h_32.bin",
        size: 0x1000,
        crc32: 0x99DEE0C6,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2j_32.bin",
        size: 0x1000,
        crc32: 0xDB7FB865,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2l_32.bin",
        size: 0x1000,
        crc32: 0x6493D2D3,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SCOBRAG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "c5_16.bin",
        size: 0x800,
        crc32: 0xD4346959,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d5_16.bin",
        size: 0x800,
        crc32: 0xCC025D95,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e5_16.bin",
        size: 0x800,
        crc32: 0x1628C53F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCOBRAG_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "h5_16.bin",
        size: 0x800,
        crc32: 0x64D113B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f5_16.bin",
        size: 0x800,
        crc32: 0xA96316D3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCOBRAG_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "super_cobra_288_6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCOBRAG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRAG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRAG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCOBRAG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCOBRAG_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scobrag`.
pub static SCOBRAG_DESC: RomSetDesc = RomSetDesc {
    shortname: "scobrag",
    parent: Some("scobra"),
    bios: None,
    description: "Super Cobra (bootleg, set 2)",
    year: "1981",
    manufacturer: "bootleg (A.V.G. by Zaccaria)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCOBRAG_REGIONS,
};

static SCOBRAGGI_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2c_b.bin",
        size: 0x1000,
        crc32: 0x04FFAB61,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2e_b.bin",
        size: 0x1000,
        crc32: 0x4E29D35F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2f_b.bin",
        size: 0x1000,
        crc32: 0x9DEE81CC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2h_b.bin",
        size: 0x1000,
        crc32: 0x99DEE0C6,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2j_b.bin",
        size: 0x1000,
        crc32: 0xDB7FB865,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2l_b.bin",
        size: 0x1000,
        crc32: 0x5825D73B,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SCOBRAGGI_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1_13_a.bin",
        size: 0x800,
        crc32: 0xD4346959,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2_13_a.bin",
        size: 0x800,
        crc32: 0xCC025D95,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3_13_a.bin",
        size: 0x800,
        crc32: 0x1628C53F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCOBRAGGI_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5h_b.bin",
        size: 0x800,
        crc32: 0x64D113B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5f_b.bin",
        size: 0x800,
        crc32: 0xA96316D3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCOBRAGGI_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6e_b.bin",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCOBRAGGI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRAGGI_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCOBRAGGI_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCOBRAGGI_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCOBRAGGI_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scobraggi`.
pub static SCOBRAGGI_DESC: RomSetDesc = RomSetDesc {
    shortname: "scobraggi",
    parent: Some("scobra"),
    bios: None,
    description: "Super Cobra (bootleg, set 3)",
    year: "1981",
    manufacturer: "bootleg (Cocamatic)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCOBRAGGI_REGIONS,
};

static SUPRHELI_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.2c", size: 0x1000, crc32: 0xB25141D8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "scobra2e.bin",
        size: 0x1000,
        crc32: 0xA270E44D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2f.bin",
        size: 0x1000,
        crc32: 0xBDD70346,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2h.bin",
        size: 0x1000,
        crc32: 0xDCA5EC31,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scobra2j.bin",
        size: 0x1000,
        crc32: 0x0D8F6B6E,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.2l",
        size: 0x1000,
        crc32: 0x10A474D9,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SUPRHELI_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr1275.5c",
        size: 0x800,
        crc32: 0xDEEB0DD3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1276.5d",
        size: 0x800,
        crc32: 0x872C1A74,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.9d",
        size: 0x800,
        crc32: 0x2B69B8F3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SUPRHELI_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr1274.5h",
        size: 0x800,
        crc32: 0x64D113B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr1273.5f",
        size: 0x800,
        crc32: 0xA96316D3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SUPRHELI_REG_3_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "k.6e", size: 0x20, crc32: 0xFD35C561, offset: 0x0, flags: RomFlags::NONE }];

static SUPRHELI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SUPRHELI_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SUPRHELI_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SUPRHELI_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SUPRHELI_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `suprheli`.
pub static SUPRHELI_DESC: RomSetDesc = RomSetDesc {
    shortname: "suprheli",
    parent: Some("scobra"),
    bios: None,
    description: "Super Heli (bootleg of Super Cobra)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SUPRHELI_REGIONS,
};

static MOONWAR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mw2.2c",
        size: 0x1000,
        crc32: 0x7C11B4D9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mw2.2e",
        size: 0x1000,
        crc32: 0x1B6362BE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mw2.2f",
        size: 0x1000,
        crc32: 0x4FD8BA4B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mw2.2h",
        size: 0x1000,
        crc32: 0x56879F0D,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MOONWAR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "moon_war_ii_ra20_5c.5c",
        size: 0x800,
        crc32: 0xC26231EB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon_war_ii_ra20_5d.5d",
        size: 0x800,
        crc32: 0xBB48A646,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MOONWAR_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "moon_war_ii_ra20_5f.5f",
        size: 0x800,
        crc32: 0xC5FA1AA0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon_war_ii_ra20_5h.5h",
        size: 0x800,
        crc32: 0xA6CCC652,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MOONWAR_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "moonwar_ii_color_6ea1.6e",
    size: 0x20,
    crc32: 0x99614C6C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONWAR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MOONWAR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MOONWAR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MOONWAR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONWAR_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `moonwar`.
pub static MOONWAR_DESC: RomSetDesc = RomSetDesc {
    shortname: "moonwar",
    parent: None,
    bios: None,
    description: "Moonwar",
    year: "1981",
    manufacturer: "Stern Electronics",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: MOONWAR_REGIONS,
};

static MOONWARA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "moon_war_ii_ra22_2c.2c",
        size: 0x1000,
        crc32: 0xBC20B734,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon_war_ii_ra22_2e.2e",
        size: 0x1000,
        crc32: 0xDB6FFEC2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon_war_ii_rxa22_2f.2f",
        size: 0x1000,
        crc32: 0x378931B8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon_war_ii_rxa22_2h.2h",
        size: 0x1000,
        crc32: 0x031DBC2C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MOONWARA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "moon_war_ii_ra20_5c.5c",
        size: 0x800,
        crc32: 0xC26231EB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon_war_ii_ra20_5d.5d",
        size: 0x800,
        crc32: 0xBB48A646,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MOONWARA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "moon_war_ii_ra20_5f.5f",
        size: 0x800,
        crc32: 0xC5FA1AA0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "moon_war_ii_ra20_5h.5h",
        size: 0x800,
        crc32: 0xA6CCC652,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MOONWARA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "moonwar_ii_color_6ea1.6e",
    size: 0x20,
    crc32: 0x99614C6C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONWARA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MOONWARA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MOONWARA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MOONWARA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONWARA_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `moonwara`.
pub static MOONWARA_DESC: RomSetDesc = RomSetDesc {
    shortname: "moonwara",
    parent: Some("moonwar"),
    bios: None,
    description: "Moonwar (older)",
    year: "1981",
    manufacturer: "Stern Electronics",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: MOONWARA_REGIONS,
};

static ARMORCAR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cpu.2c",
        size: 0x1000,
        crc32: 0x0D7BFDFB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu.2e",
        size: 0x1000,
        crc32: 0x76463213,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu.2f",
        size: 0x1000,
        crc32: 0x2CC6D5F0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu.2h",
        size: 0x1000,
        crc32: 0x61278DBB,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu.2j",
        size: 0x1000,
        crc32: 0xFB158D8C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static ARMORCAR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sound.5c",
        size: 0x800,
        crc32: 0x54EE7753,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sound.5d",
        size: 0x800,
        crc32: 0x5218FEC0,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ARMORCAR_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "cpu.5f", size: 0x800, crc32: 0x8A3DA4D1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "cpu.5h",
        size: 0x800,
        crc32: 0x85BDB113,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ARMORCAR_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x9B87F90D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ARMORCAR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ARMORCAR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ARMORCAR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ARMORCAR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ARMORCAR_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `armorcar`.
pub static ARMORCAR_DESC: RomSetDesc = RomSetDesc {
    shortname: "armorcar",
    parent: None,
    bios: None,
    description: "Armored Car (set 1)",
    year: "1981",
    manufacturer: "Stern Electronics",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ARMORCAR_REGIONS,
};

static ARMORCAR2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2c", size: 0x1000, crc32: 0xE393BD2F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2e", size: 0x1000, crc32: 0xB7D443AF, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "2g", size: 0x1000, crc32: 0xE67380A4, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "2h", size: 0x1000, crc32: 0x72AF7B37, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "2j", size: 0x1000, crc32: 0xE6B0DD7F, offset: 0x4000, flags: RomFlags::NONE },
];

static ARMORCAR2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sound.5c",
        size: 0x800,
        crc32: 0x54EE7753,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sound.5d",
        size: 0x800,
        crc32: 0x5218FEC0,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ARMORCAR2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "cpu.5f", size: 0x800, crc32: 0x8A3DA4D1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "cpu.5h",
        size: 0x800,
        crc32: 0x85BDB113,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ARMORCAR2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x9B87F90D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ARMORCAR2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ARMORCAR2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ARMORCAR2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ARMORCAR2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ARMORCAR2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `armorcar2`.
pub static ARMORCAR2_DESC: RomSetDesc = RomSetDesc {
    shortname: "armorcar2",
    parent: Some("armorcar"),
    bios: None,
    description: "Armored Car (set 2)",
    year: "1981",
    manufacturer: "Stern Electronics",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ARMORCAR2_REGIONS,
};

static TAZMANIA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2c.cpu",
        size: 0x1000,
        crc32: 0x932C5A06,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2e.cpu",
        size: 0x1000,
        crc32: 0xEF17CE65,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2f.cpu",
        size: 0x1000,
        crc32: 0x43C7C39D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2h.cpu",
        size: 0x1000,
        crc32: 0xBE829694,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2j.cpu",
        size: 0x1000,
        crc32: 0x6E197271,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2k.cpu",
        size: 0x1000,
        crc32: 0xA1EB453B,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static TAZMANIA_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rom0.snd",
    size: 0x800,
    crc32: 0xB8D741F1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TAZMANIA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f.cpu", size: 0x800, crc32: 0x2C5B612B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5h.cpu",
        size: 0x800,
        crc32: 0x3F5FF3AC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static TAZMANIA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colr6f.cpu",
    size: 0x20,
    crc32: 0xFCE333C7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TAZMANIA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TAZMANIA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TAZMANIA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TAZMANIA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TAZMANIA_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `tazmania`.
pub static TAZMANIA_DESC: RomSetDesc = RomSetDesc {
    shortname: "tazmania",
    parent: None,
    bios: None,
    description: "Tazz-Mania (set 1)",
    year: "1982",
    manufacturer: "Stern Electronics",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TAZMANIA_REGIONS,
};

static MIMONKEY_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mm1.2e",
        size: 0x1000,
        crc32: 0x9019F1B1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm2.2e",
        size: 0x1000,
        crc32: 0x043E97D6,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm3.2f",
        size: 0x1000,
        crc32: 0x1052726A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm4.2h",
        size: 0x1000,
        crc32: 0x7B3F35FF,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm5.2j",
        size: 0x1000,
        crc32: 0xB4E5C32D,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm6.2l",
        size: 0x1000,
        crc32: 0x409036C4,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm7.2m",
        size: 0x1000,
        crc32: 0x119C08FA,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm8.2p",
        size: 0x1000,
        crc32: 0xF7989F04,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static MIMONKEY_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mm13.11d",
        size: 0x1000,
        crc32: 0x2D14C527,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm14.10d",
        size: 0x1000,
        crc32: 0x35ED0F96,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MIMONKEY_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mm12.5h",
        size: 0x1000,
        crc32: 0xF73A8412,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm10.5h",
        size: 0x1000,
        crc32: 0x3828C9DB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm11.5f",
        size: 0x1000,
        crc32: 0x9E0E9289,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm9.5f",
        size: 0x1000,
        crc32: 0x92085B0C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MIMONKEY_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIMONKEY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MIMONKEY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MIMONKEY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MIMONKEY_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MIMONKEY_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mimonkey`.
pub static MIMONKEY_DESC: RomSetDesc = RomSetDesc {
    shortname: "mimonkey",
    parent: None,
    bios: None,
    description: "Mighty Monkey",
    year: "1982",
    manufacturer: "Universal Video Games",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MIMONKEY_REGIONS,
};

static MIMONSCO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "fra_1a",
        size: 0x1000,
        crc32: 0x8E7A7379,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fra_1b",
        size: 0x1000,
        crc32: 0xAB08CBFE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fra_2a",
        size: 0x1000,
        crc32: 0x2D4DA24D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fra_2b",
        size: 0x1000,
        crc32: 0x8D88FC7C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fra_3a",
        size: 0x1000,
        crc32: 0xB4E5C32D,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fra_3b",
        size: 0x1000,
        crc32: 0x409036C4,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fra_4a",
        size: 0x1000,
        crc32: 0x119C08FA,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fra_4b",
        size: 0x1000,
        crc32: 0xD700FD03,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static MIMONSCO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mmsound1",
        size: 0x1000,
        crc32: 0x2D14C527,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmsnd2a",
        size: 0x1000,
        crc32: 0x35ED0F96,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MIMONSCO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mmgfx1",
        size: 0x2000,
        crc32: 0x4AF47337,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmgfx2",
        size: 0x2000,
        crc32: 0xDEF47DA8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static MIMONSCO_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIMONSCO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MIMONSCO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MIMONSCO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MIMONSCO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MIMONSCO_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mimonsco`.
pub static MIMONSCO_DESC: RomSetDesc = RomSetDesc {
    shortname: "mimonsco",
    parent: Some("mimonkey"),
    bios: None,
    description: "Mighty Monkey (bootleg on Super Cobra hardware)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MIMONSCO_REGIONS,
};

static MIMONSCR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mm1", size: 0x1000, crc32: 0x0399A0C4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mm2",
        size: 0x1000,
        crc32: 0x2C5E971E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm3",
        size: 0x1000,
        crc32: 0x24CE1CE3,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm4",
        size: 0x1000,
        crc32: 0xC83FB639,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm5",
        size: 0x1000,
        crc32: 0xA9F12DFC,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm6",
        size: 0x1000,
        crc32: 0xE492A40C,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm7",
        size: 0x1000,
        crc32: 0x5339928D,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mm8",
        size: 0x1000,
        crc32: 0xEEE7A12E,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static MIMONSCR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mmsound1",
        size: 0x1000,
        crc32: 0x2D14C527,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmsnd2a",
        size: 0x1000,
        crc32: 0x35ED0F96,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MIMONSCR_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mmgfx1",
        size: 0x2000,
        crc32: 0x4AF47337,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmgfx2",
        size: 0x2000,
        crc32: 0xDEF47DA8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static MIMONSCR_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIMONSCR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MIMONSCR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MIMONSCR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MIMONSCR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MIMONSCR_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mimonscr`.
pub static MIMONSCR_DESC: RomSetDesc = RomSetDesc {
    shortname: "mimonscr",
    parent: Some("mimonkey"),
    bios: None,
    description: "Mighty Monkey (bootleg on Scramble hardware)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MIMONSCR_REGIONS,
};

static MIMONSCRA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.c2", size: 0x1000, crc32: 0xCFFF26F3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.e2",
        size: 0x1000,
        crc32: 0x1FCA805F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.f2",
        size: 0x1000,
        crc32: 0x24CE1CE3,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.h2",
        size: 0x1000,
        crc32: 0xC83FB639,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.j2",
        size: 0x1000,
        crc32: 0xA9F12DFC,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.l2",
        size: 0x1000,
        crc32: 0xE492A40C,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.m2",
        size: 0x1000,
        crc32: 0x5339928D,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.p2",
        size: 0x1000,
        crc32: 0x0B9915B8,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static MIMONSCRA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2732.c5",
        size: 0x1000,
        crc32: 0x5995F24B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2732.d5",
        size: 0x1000,
        crc32: 0x35ED0F96,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MIMONSCRA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "top.g5",
        size: 0x1000,
        crc32: 0xF73A8412,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bottom.g5",
        size: 0x1000,
        crc32: 0x3828C9DB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "top.f5",
        size: 0x1000,
        crc32: 0x9E0E9289,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bottom.f5",
        size: 0x1000,
        crc32: 0x92085B0C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MIMONSCRA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mb7051.e6",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIMONSCRA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MIMONSCRA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MIMONSCRA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MIMONSCRA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MIMONSCRA_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mimonscra`.
pub static MIMONSCRA_DESC: RomSetDesc = RomSetDesc {
    shortname: "mimonscra",
    parent: Some("mimonkey"),
    bios: None,
    description: "Mighty Monkey (Kaina Games, bootleg on Scramble hardware)",
    year: "1982",
    manufacturer: "bootleg (Kaina Games)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MIMONSCRA_REGIONS,
};

static ANTEATER_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ra1-2c",
        size: 0x1000,
        crc32: 0x58BC9393,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ra1-2e",
        size: 0x1000,
        crc32: 0x574FC6F6,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ra1-2f",
        size: 0x1000,
        crc32: 0x2F7C1FE5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ra1-2h",
        size: 0x1000,
        crc32: 0xAE8A5DA3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static ANTEATER_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ra4-5c", size: 0x800, crc32: 0x87300B4F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ra4-5d",
        size: 0x800,
        crc32: 0xAF4E5FFE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ANTEATER_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ra6-5f", size: 0x800, crc32: 0x4C3F8A08, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ra6-5h",
        size: 0x800,
        crc32: 0xB30C7C9F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ANTEATER_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colr6f.cpu",
    size: 0x20,
    crc32: 0xFCE333C7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ANTEATER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ANTEATER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ANTEATER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ANTEATER_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ANTEATER_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `anteater`.
pub static ANTEATER_DESC: RomSetDesc = RomSetDesc {
    shortname: "anteater",
    parent: None,
    bios: None,
    description: "Anteater",
    year: "1982",
    manufacturer: "Tago Electronics",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ANTEATER_REGIONS,
};

static ANTEATERUK_REG_0_ENTRIES: &[RomEntry] = &[];

static ANTEATERUK_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ra4-5c", size: 0x800, crc32: 0x87300B4F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ra4-5d",
        size: 0x800,
        crc32: 0xAF4E5FFE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ANTEATERUK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gfx_1.bin",
        size: 0x800,
        crc32: 0x1E2824B1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx_2.bin",
        size: 0x800,
        crc32: 0x784319B3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ANTEATERUK_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colr6f.cpu",
    size: 0x20,
    crc32: 0xFCE333C7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ANTEATERUK_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ant1.bin",
        size: 0x2000,
        crc32: 0x69DEBC90,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ant2.bin",
        size: 0x2000,
        crc32: 0xAB352805,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static ANTEATERUK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ANTEATERUK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ANTEATERUK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ANTEATERUK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ANTEATERUK_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ANTEATERUK_REG_4_ENTRIES,
    },
];

static ANTEATERUK_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x400,
        dst_region: "maincpu",
        dst_offset: 0x4600,
        len: 0xa00,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0xe00,
        dst_region: "maincpu",
        dst_offset: 0x6400,
        len: 0x1200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x7600,
        len: 0x500,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2500,
        dst_region: "maincpu",
        dst_offset: 0x8300,
        len: 0x1600,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3b00,
        dst_region: "maincpu",
        dst_offset: 0xa300,
        len: 0x500,
    },
];

/// ROM set descriptor for `anteateruk`.
pub static ANTEATERUK_DESC: RomSetDesc = RomSetDesc {
    shortname: "anteateruk",
    parent: Some("anteater"),
    bios: None,
    description: "The Anteater (UK)",
    year: "1982",
    manufacturer: "Tago Electronics (Free Enterprise Games license)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ANTEATERUK_REGIONS,
};

static ANTEATERG_REG_0_ENTRIES: &[RomEntry] = &[];

static ANTEATERG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ra4-5c", size: 0x800, crc32: 0x87300B4F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ra4-5d",
        size: 0x800,
        crc32: 0xAF4E5FFE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ANTEATERG_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gfx_1.bin",
        size: 0x800,
        crc32: 0x1E2824B1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx_2.bin",
        size: 0x800,
        crc32: 0x784319B3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ANTEATERG_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colr6f.cpu",
    size: 0x20,
    crc32: 0xFCE333C7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ANTEATERG_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prg_2.bin",
        size: 0x2000,
        crc32: 0x2BA793A8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prg_1.bin",
        size: 0x2000,
        crc32: 0x7A798AF5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static ANTEATERG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ANTEATERG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ANTEATERG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ANTEATERG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ANTEATERG_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ANTEATERG_REG_4_ENTRIES,
    },
];

static ANTEATERG_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x400,
        dst_region: "maincpu",
        dst_offset: 0x4600,
        len: 0xa00,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0xe00,
        dst_region: "maincpu",
        dst_offset: 0x6400,
        len: 0x1200,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x7600,
        len: 0x500,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2500,
        dst_region: "maincpu",
        dst_offset: 0x8300,
        len: 0x1600,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x3b00,
        dst_region: "maincpu",
        dst_offset: 0xa300,
        len: 0x500,
    },
];

/// ROM set descriptor for `anteaterg`.
pub static ANTEATERG_DESC: RomSetDesc = RomSetDesc {
    shortname: "anteaterg",
    parent: Some("anteater"),
    bios: None,
    description: "Ameisenbaer (German)",
    year: "1982",
    manufacturer: "Tago Electronics (TV-Tuning license from Free Enterprise Games)",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ANTEATERG_REGIONS,
};

static ANTEATERGG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "for1.bin",
        size: 0x800,
        crc32: 0xE28CD0BE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "for2.bin",
        size: 0x800,
        crc32: 0xBE8DE95C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "for3.bin",
        size: 0x800,
        crc32: 0x5D79F4D0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "for4.bin",
        size: 0x800,
        crc32: 0xB8D981A5,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "for5.bin",
        size: 0x800,
        crc32: 0xCDC89FDA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "for6.bin",
        size: 0x800,
        crc32: 0x8A80F838,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "for7.bin",
        size: 0x800,
        crc32: 0x41966DF4,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "for8.bin",
        size: 0x800,
        crc32: 0xDC58265C,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static ANTEATERGG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "forb.bin",
        size: 0x800,
        crc32: 0x1E2824B1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fora.bin",
        size: 0x800,
        crc32: 0x784319B3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ANTEATERGG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colr6f.cpu",
    size: 0x20,
    crc32: 0xFCE333C7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ANTEATERGG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ANTEATERGG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ANTEATERGG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ANTEATERGG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `anteatergg`.
pub static ANTEATERGG_DESC: RomSetDesc = RomSetDesc {
    shortname: "anteatergg",
    parent: Some("anteater"),
    bios: None,
    description: "Ameisenbaer (German bootleg on Galaxian hardware)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ANTEATERGG_REGIONS,
};

static CALIPSO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "calipso.2c",
        size: 0x1000,
        crc32: 0x0FCB703C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "calipso.2e",
        size: 0x1000,
        crc32: 0xC6622F14,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "calipso.2f",
        size: 0x1000,
        crc32: 0x7BACBABA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "calipso.2h",
        size: 0x1000,
        crc32: 0xA3A8111B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "calipso.2j",
        size: 0x1000,
        crc32: 0xFCBD7B9E,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "calipso.2l",
        size: 0x1000,
        crc32: 0xF7630CAB,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static CALIPSO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "calipso.5c",
        size: 0x800,
        crc32: 0x9CBC65AB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "calipso.5d",
        size: 0x800,
        crc32: 0xA225EE3B,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static CALIPSO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "calipso.5f",
        size: 0x2000,
        crc32: 0xFD4252E9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "calipso.5h",
        size: 0x2000,
        crc32: 0x1663A73A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static CALIPSO_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "calipso.clr",
    size: 0x20,
    crc32: 0x01165832,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CALIPSO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CALIPSO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CALIPSO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: CALIPSO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CALIPSO_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `calipso`.
pub static CALIPSO_DESC: RomSetDesc = RomSetDesc {
    shortname: "calipso",
    parent: None,
    bios: None,
    description: "Calipso",
    year: "1982",
    manufacturer: "Tago Electronics",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CALIPSO_REGIONS,
};

static LOSTTOMB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2c", size: 0x1000, crc32: 0xD6176D2C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2e", size: 0x1000, crc32: 0xA5F55F4A, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "2f", size: 0x1000, crc32: 0x0169FA3C, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry {
        name: "2h-easy",
        size: 0x1000,
        crc32: 0x054481B6,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "2j", size: 0x1000, crc32: 0x249EE040, offset: 0x4000, flags: RomFlags::NONE },
    RomEntry { name: "2l", size: 0x1000, crc32: 0xC7D2E608, offset: 0x5000, flags: RomFlags::NONE },
    RomEntry { name: "2m", size: 0x1000, crc32: 0xBC4BC5B1, offset: 0x6000, flags: RomFlags::NONE },
];

static LOSTTOMB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5c", size: 0x800, crc32: 0xB899BE2A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5d", size: 0x800, crc32: 0x6907AF31, offset: 0x800, flags: RomFlags::NONE },
];

static LOSTTOMB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f", size: 0x800, crc32: 0x61F137E7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5h", size: 0x800, crc32: 0x5581DE5F, offset: 0x800, flags: RomFlags::NONE },
];

static LOSTTOMB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ltprom",
    size: 0x20,
    crc32: 0x1108B816,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static LOSTTOMB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LOSTTOMB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LOSTTOMB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: LOSTTOMB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: LOSTTOMB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `losttomb`.
pub static LOSTTOMB_DESC: RomSetDesc = RomSetDesc {
    shortname: "losttomb",
    parent: None,
    bios: None,
    description: "Lost Tomb (easy)",
    year: "1982",
    manufacturer: "Stern Electronics",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LOSTTOMB_REGIONS,
};

static LOSTTOMBH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2c", size: 0x1000, crc32: 0xD6176D2C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2e", size: 0x1000, crc32: 0xA5F55F4A, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "2f", size: 0x1000, crc32: 0x0169FA3C, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry {
        name: "lthard",
        size: 0x1000,
        crc32: 0xE32CBF0E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "2j", size: 0x1000, crc32: 0x249EE040, offset: 0x4000, flags: RomFlags::NONE },
    RomEntry { name: "2l", size: 0x1000, crc32: 0xC7D2E608, offset: 0x5000, flags: RomFlags::NONE },
    RomEntry { name: "2m", size: 0x1000, crc32: 0xBC4BC5B1, offset: 0x6000, flags: RomFlags::NONE },
];

static LOSTTOMBH_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5c", size: 0x800, crc32: 0xB899BE2A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5d", size: 0x800, crc32: 0x6907AF31, offset: 0x800, flags: RomFlags::NONE },
];

static LOSTTOMBH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f", size: 0x800, crc32: 0x61F137E7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5h", size: 0x800, crc32: 0x5581DE5F, offset: 0x800, flags: RomFlags::NONE },
];

static LOSTTOMBH_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ltprom",
    size: 0x20,
    crc32: 0x1108B816,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static LOSTTOMBH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LOSTTOMBH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LOSTTOMBH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: LOSTTOMBH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: LOSTTOMBH_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `losttombh`.
pub static LOSTTOMBH_DESC: RomSetDesc = RomSetDesc {
    shortname: "losttombh",
    parent: Some("losttomb"),
    bios: None,
    description: "Lost Tomb (hard)",
    year: "1982",
    manufacturer: "Stern Electronics",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LOSTTOMBH_REGIONS,
};

static SPDCOIN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "spdcoin.2c",
        size: 0x1000,
        crc32: 0x65CF1E49,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "spdcoin.2e",
        size: 0x1000,
        crc32: 0x1EE59232,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SPDCOIN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "spdcoin.5c",
        size: 0x800,
        crc32: 0xB4CF64B7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "spdcoin.5d",
        size: 0x800,
        crc32: 0x92304DF0,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SPDCOIN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "spdcoin.5f",
        size: 0x800,
        crc32: 0xDD5F1DBC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "spdcoin.5h",
        size: 0x800,
        crc32: 0xAB1FE81B,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SPDCOIN_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spdcoin.clr",
    size: 0x20,
    crc32: 0x1A2CCC56,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SPDCOIN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SPDCOIN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SPDCOIN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SPDCOIN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SPDCOIN_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `spdcoin`.
pub static SPDCOIN_DESC: RomSetDesc = RomSetDesc {
    shortname: "spdcoin",
    parent: None,
    bios: None,
    description: "Speed Coin (prototype)",
    year: "1984",
    manufacturer: "Stern Electronics",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPDCOIN_REGIONS,
};

static SUPERBON_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2d.cpu",
        size: 0x1000,
        crc32: 0x60C0BA18,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2e.cpu",
        size: 0x1000,
        crc32: 0xDDCF44BF,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2f.cpu",
        size: 0x1000,
        crc32: 0xBB66C2D5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2h.cpu",
        size: 0x1000,
        crc32: 0x74F4F04D,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2j.cpu",
        size: 0x1000,
        crc32: 0x78EFFB08,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2l.cpu",
        size: 0x1000,
        crc32: 0xE9DCECBD,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2m.cpu",
        size: 0x1000,
        crc32: 0x3ED0337E,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static SUPERBON_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5c", size: 0x800, crc32: 0xB899BE2A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5d.snd",
        size: 0x800,
        crc32: 0x80640A04,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SUPERBON_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f.cpu", size: 0x800, crc32: 0x5B9D4686, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5h.cpu",
        size: 0x800,
        crc32: 0x58C29927,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SUPERBON_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x9B87F90D,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static SUPERBON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SUPERBON_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SUPERBON_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SUPERBON_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SUPERBON_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `superbon`.
pub static SUPERBON_DESC: RomSetDesc = RomSetDesc {
    shortname: "superbon",
    parent: None,
    bios: None,
    description: "Agent Super Bond (Super Cobra conversion, encrypted)",
    year: "1985",
    manufacturer: "Signatron USA",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SUPERBON_REGIONS,
};

static SUPERBONA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2c", size: 0x1000, crc32: 0x5A8F69B5, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2e", size: 0x1000, crc32: 0x5A126243, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "2f", size: 0x1000, crc32: 0xBB66C2D5, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "2h", size: 0x1000, crc32: 0x74F4F04D, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "2j", size: 0x1000, crc32: 0x78EFFB08, offset: 0x4000, flags: RomFlags::NONE },
    RomEntry { name: "2l", size: 0x1000, crc32: 0xE9DCECBD, offset: 0x5000, flags: RomFlags::NONE },
    RomEntry { name: "2m", size: 0x1000, crc32: 0x3ED0337E, offset: 0x6000, flags: RomFlags::NONE },
];

static SUPERBONA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5c", size: 0x800, crc32: 0xB899BE2A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5d", size: 0x800, crc32: 0xF2EBD14C, offset: 0x800, flags: RomFlags::NONE },
];

static SUPERBONA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f", size: 0x800, crc32: 0xD26F3FDC, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5h", size: 0x800, crc32: 0x08E093EE, offset: 0x800, flags: RomFlags::NONE },
];

static SUPERBONA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x9B87F90D,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static SUPERBONA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SUPERBONA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SUPERBONA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SUPERBONA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SUPERBONA_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `superbona`.
pub static SUPERBONA_DESC: RomSetDesc = RomSetDesc {
    shortname: "superbona",
    parent: Some("superbon"),
    bios: None,
    description: "Agent Super Bond (Super Cobra conversion, not encrypted)",
    year: "1984",
    manufacturer: "Video Village",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SUPERBONA_REGIONS,
};

static NAMENAYO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1.2d.2763",
        size: 0x2000,
        crc32: 0x9830B4BE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.2f.2763",
        size: 0x2000,
        crc32: 0xCFAEB2DE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static NAMENAYO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "s1.5c.2732",
        size: 0x1000,
        crc32: 0x31D4EBC1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2.5d.2732",
        size: 0x1000,
        crc32: 0x5E170BA9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static NAMENAYO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5.7d.2763",
        size: 0x2000,
        crc32: 0x97245EE5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.7f.2763",
        size: 0x2000,
        crc32: 0x7185C167,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.7h.2763",
        size: 0x2000,
        crc32: 0x942CA3C2,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.7j.2763",
        size: 0x2000,
        crc32: 0x68B5B6BB,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static NAMENAYO_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "10g.82s123",
        size: 0x20,
        crc32: 0xD8E44FA5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10h.82s123",
        size: 0x20,
        crc32: 0x1095E850,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static NAMENAYO_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "4.2j.2763",
    size: 0x2000,
    crc32: 0x4C3E8D42,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NAMENAYO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: NAMENAYO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NAMENAYO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: NAMENAYO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x40,
        fill_byte: 0x00,
        entries: NAMENAYO_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: NAMENAYO_REG_4_ENTRIES,
    },
];

static NAMENAYO_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x6000,
        len: 0x1000,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x5000,
        len: 0x1000,
    },
];

/// ROM set descriptor for `namenayo`.
pub static NAMENAYO_DESC: RomSetDesc = RomSetDesc {
    shortname: "namenayo",
    parent: None,
    bios: None,
    description: "Namennayo (Japan)",
    year: "1982",
    manufacturer: "Cat's",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NAMENAYO_REGIONS,
};

static SBHOEI_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "4764.4k",
        size: 0x2000,
        crc32: 0xD88F86CC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4764.4k",
        size: 0x2000,
        crc32: 0xD88F86CC,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "a.1k", size: 0x800, crc32: 0xA72175A4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "b.2k", size: 0x800, crc32: 0x133259BD, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "c.3k",
        size: 0x800,
        crc32: 0xD35B1434,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d.5k",
        size: 0x800,
        crc32: 0xFF2CBD5A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e.1j",
        size: 0x800,
        crc32: 0x6FA0993F,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f.2j",
        size: 0x800,
        crc32: 0xA90AC60A,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g.3j",
        size: 0x800,
        crc32: 0xB7CAF17F,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h.5j",
        size: 0x800,
        crc32: 0x1F8841D2,
        offset: 0x4800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i.1h",
        size: 0x800,
        crc32: 0xB24A7A88,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SBHOEI_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sound_h.ic3",
    size: 0x800,
    crc32: 0x21968996,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SBHOEI_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sound_h.ic1",
    size: 0x1000,
    crc32: 0x74383AAC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SBHOEI_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "b.15j", size: 0x800, crc32: 0xDF47D042, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "d.14j",
        size: 0x800,
        crc32: 0x5F08BD01,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f.13j",
        size: 0x800,
        crc32: 0xAC234FF4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a.15k",
        size: 0x800,
        crc32: 0x8E05141F,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c.14k",
        size: 0x800,
        crc32: 0xC15AC36F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e.13k",
        size: 0x800,
        crc32: 0xA7BB7C92,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static SBHOEI_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colrom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SBHOEI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SBHOEI_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "i8039",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: SBHOEI_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sbhoei_sound_rom",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SBHOEI_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: SBHOEI_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SBHOEI_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `sbhoei`.
pub static SBHOEI_DESC: RomSetDesc = RomSetDesc {
    shortname: "sbhoei",
    parent: None,
    bios: None,
    description: "Space Battle (Hoei, set 1)",
    year: "1980",
    manufacturer: "Hoei",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SBHOEI_REGIONS,
};

static SBHOEIA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "4764.4k",
        size: 0x2000,
        crc32: 0xD88F86CC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4764.4k",
        size: 0x2000,
        crc32: 0xD88F86CC,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2-a.1k",
        size: 0x800,
        crc32: 0xB07FA2DD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2-b.2k",
        size: 0x800,
        crc32: 0x42CE5B91,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2-c.3k",
        size: 0x800,
        crc32: 0x08FD6AF2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2-d.5k",
        size: 0x800,
        crc32: 0x62EA78EF,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2-e.1j",
        size: 0x800,
        crc32: 0x7553955A,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2-f.2j",
        size: 0x800,
        crc32: 0x54D7EF11,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2-g.3j",
        size: 0x800,
        crc32: 0x9609943B,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2-h.5j",
        size: 0x800,
        crc32: 0xBF237239,
        offset: 0x4800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i.1h",
        size: 0x800,
        crc32: 0xB24A7A88,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SBHOEIA_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sound_h.ic3",
    size: 0x800,
    crc32: 0x21968996,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SBHOEIA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sound_h.ic1",
    size: 0x1000,
    crc32: 0x74383AAC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SBHOEIA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "b.15j", size: 0x800, crc32: 0xDF47D042, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "d.14j",
        size: 0x800,
        crc32: 0x5F08BD01,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f.13j",
        size: 0x800,
        crc32: 0xAC234FF4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a.15k",
        size: 0x800,
        crc32: 0x8E05141F,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c.14k",
        size: 0x800,
        crc32: 0xC15AC36F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e.13k",
        size: 0x800,
        crc32: 0xA7BB7C92,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static SBHOEIA_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colrom.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SBHOEIA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SBHOEIA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "i8039",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: SBHOEIA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sbhoei_sound_rom",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SBHOEIA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: SBHOEIA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SBHOEIA_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `sbhoeia`.
pub static SBHOEIA_DESC: RomSetDesc = RomSetDesc {
    shortname: "sbhoeia",
    parent: Some("sbhoei"),
    bios: None,
    description: "Space Battle (Hoei, set 2)",
    year: "1980",
    manufacturer: "Hoei",
    driver_id: "galaxian_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SBHOEIA_REGIONS,
};

/// All static ROM set descriptors in this module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &SUPERGS_DESC,
    &FNTSPCIAN_DESC,
    &GALAXIAMV_DESC,
    &GALAXIANOLY_DESC,
    &MCWARS_DESC,
    &GALARTIC_DESC,
    &SGALWARS_DESC,
    &KAMIKAZP_DESC,
    &BLKHOLE_DESC,
    &ORBITRON_DESC,
    &LUCTODAY_DESC,
    &CHEWING_DESC,
    &CATACOMB_DESC,
    &OMEGAB_DESC,
    &HIGHROLL_DESC,
    &GUTTANGT_DESC,
    &GUTTANGTS3_DESC,
    &BMXSTUNTS_DESC,
    &VICTORYC_DESC,
    &VICTORYCB_DESC,
    &WAROFBUG_DESC,
    &WAROFBUGG_DESC,
    &WAROFBUGU_DESC,
    &SPACTRAI_DESC,
    &ROCKTCNVY_DESC,
    &REDUFO_DESC,
    &REDUFOB_DESC,
    &REDUFOB2_DESC,
    &REDUFOB3_DESC,
    &EXODUS_DESC,
    &TDPGAL_DESC,
    &TDPGALA_DESC,
    &SPACIAN2_DESC,
    &AZURIAN_DESC,
    &PISCES_DESC,
    &PISCESB_DESC,
    &OMNI_DESC,
    &SUPERSHP_DESC,
    &UNIWARS_DESC,
    &UNIWARSA_DESC,
    &MLTIWARS_DESC,
    &GTEIKOKU_DESC,
    &GTEIKOKUB_DESC,
    &GTEIKOKUB2_DESC,
    &GTEIKOKUB3_DESC,
    &SPACBATT_DESC,
    &SPACBAT2_DESC,
    &SPACEMPR_DESC,
    &SKYRAIDR_DESC,
    &GALEMP_DESC,
    &ASIDERAL_DESC,
    &PAJAROES_DESC,
    &VUELOESP_DESC,
    &STREAKNG_DESC,
    &STREAKNGA_DESC,
    &PACMANBL_DESC,
    &PACMANBLA_DESC,
    &PACMANBLB_DESC,
    &PACMANBLC_DESC,
    &PACMANBLCI_DESC,
    &PACMANBLCO_DESC,
    &KOMEMOKOS_DESC,
    &PACMANBLV_DESC,
    &PACMANBLVA_DESC,
    &CRAZYM_DESC,
    &GHOSTMUN_DESC,
    &PHOENXP2_DESC,
    &BATMAN2_DESC,
    &LADYBUGG_DESC,
    &LADYBUGG2_DESC,
    &ATLANTISB_DESC,
    &TENSPOT_DESC,
    &DEVILFSHG_DESC,
    &DEVILFSHGB_DESC,
    &ZIGZAGB_DESC,
    &ZIGZAGB2_DESC,
    &GMGALAX_DESC,
    &FOURPLAY_DESC,
    &VIDEIGHT_DESC,
    &MOONCRST_DESC,
    &MOONCRSTUK_DESC,
    &MOONCRSTUKU_DESC,
    &MOONCRSTU_DESC,
    &MOONCRSTUU_DESC,
    &MOONCRSTO_DESC,
    &MOONCRSTG_DESC,
    &MOONCRSTS_DESC,
    &EAGLE_DESC,
    &EAGLE2_DESC,
    &EAGLE3_DESC,
    &MOONCRSB_DESC,
    &MOONCRS2_DESC,
    &MOONCRS3_DESC,
    &MOONCRS4_DESC,
    &MOONCRS5_DESC,
    &FANTAZIA_DESC,
    &SPCTBIRD_DESC,
    &SMOONCRS_DESC,
    &METEORA_DESC,
    &MOONCRSTSO_DESC,
    &MOONCPTC_DESC,
    &MOUNCRST_DESC,
    &SIRIO2_DESC,
    &ATAQANDR_DESC,
    &MUTACION_DESC,
    &SSTARCRS_DESC,
    &MOONCMW_DESC,
    &STARFGMC_DESC,
    &SPCDRAG_DESC,
    &FLORITAS_DESC,
    &FLORITASM_DESC,
    &MOONCREG_DESC,
    &MOONCREG2_DESC,
    &MOONCRSL_DESC,
    &MOONCRECM_DESC,
    &STERA_DESC,
    &MOONCRGX_DESC,
    &MOONQSR_DESC,
    &MOONAL2_DESC,
    &MOONAL2B_DESC,
    &GALACTICA2_DESC,
    &THEPITM_DESC,
    &BONGO_DESC,
    &BONGOG_DESC,
    &CKONGG_DESC,
    &CKONGMC_DESC,
    &CKONGMC2_DESC,
    &CKONGGX_DESC,
    &CKONGCV_DESC,
    &CKONGIS_DESC,
    &BIGKONGGX_DESC,
    &BAGMANMC_DESC,
    &BAGMANM2_DESC,
    &BAGMANM3_DESC,
    &PORTER_DESC,
    &PORTERA_DESC,
    &SKYBASE_DESC,
    &KONG_DESC,
    &FANTASTC_DESC,
    &TIMEFGTR_DESC,
    &JUMPBUG_DESC,
    &JUMPBUGB_DESC,
    &JUMPBUGBRF_DESC,
    &JUMPBUGBC_DESC,
    &OLIBUG_DESC,
    &LEVERS_DESC,
    &CHECKMAN_DESC,
    &CHECKMANJ_DESC,
    &DINGO_DESC,
    &DINGOE_DESC,
    &MSHUTTLE_DESC,
    &MSHUTTLE2_DESC,
    &MSHUTTLEA_DESC,
    &MSHUTTLEJ_DESC,
    &MSHUTTLEJ2_DESC,
    &KINGBALL_DESC,
    &KINGBALLJ_DESC,
    &FROGGERMC_DESC,
    &FROGG_DESC,
    &FROGGEG_DESC,
    &FROGGERVD_DESC,
    &QUAAK_DESC,
    &FROGGERAM_DESC,
    &TURTLES_DESC,
    &TURPIN_DESC,
    &G_600_DESC,
    &TURPINS_DESC,
    &TURPINNV_DESC,
    &AMIDAR_DESC,
    &AMIDAR1_DESC,
    &AMIDARU_DESC,
    &AMIDARO_DESC,
    &AMIDARB_DESC,
    &AMIDARB2_DESC,
    &AMIDARC_DESC,
    &AMIGO_DESC,
    &AMIGO2_DESC,
    &AMIDARS_DESC,
    &MANDINGA_DESC,
    &MANDINGAEG_DESC,
    &MANDINGAG_DESC,
    &MANDINKA_DESC,
    &MANDINGARF_DESC,
    &MANDINGAC_DESC,
    &OLMANDINGO_DESC,
    &OLMANDINGC_DESC,
    &THEEND_DESC,
    &THEENDS_DESC,
    &THEENDSS_DESC,
    &TAKEOFF_DESC,
    &SCRAMBLES2_DESC,
    &EXPLORER_DESC,
    &NCENTURY_DESC,
    &SCRAMMR_DESC,
    &SCRAMBLEBUN_DESC,
    &ASTROAMB_DESC,
    &SEAINV_DESC,
    &ATLANTIS_DESC,
    &ATLANTIS2_DESC,
    &OZON1_DESC,
    &CKONGS_DESC,
    &JUNGSUB_DESC,
    &SCORPION_DESC,
    &SCORPIONA_DESC,
    &SCORPIONB_DESC,
    &SCORPIONMC_DESC,
    &ARACNIS_DESC,
    &ARACNISA_DESC,
    &SFX_DESC,
    &SKELAGON_DESC,
    &MONSTERZ_DESC,
    &MONSTERZA_DESC,
    &SCOBRA_DESC,
    &SCOBRASE_DESC,
    &SCOBRAS_DESC,
    &SCOBRAE_DESC,
    &SCOBRAE2_DESC,
    &SCOBRAB_DESC,
    &SCOBRAG_DESC,
    &SCOBRAGGI_DESC,
    &SUPRHELI_DESC,
    &MOONWAR_DESC,
    &MOONWARA_DESC,
    &ARMORCAR_DESC,
    &ARMORCAR2_DESC,
    &TAZMANIA_DESC,
    &MIMONKEY_DESC,
    &MIMONSCO_DESC,
    &MIMONSCR_DESC,
    &MIMONSCRA_DESC,
    &ANTEATER_DESC,
    &ANTEATERUK_DESC,
    &ANTEATERG_DESC,
    &ANTEATERGG_DESC,
    &CALIPSO_DESC,
    &LOSTTOMB_DESC,
    &LOSTTOMBH_DESC,
    &SPDCOIN_DESC,
    &SUPERBON_DESC,
    &SUPERBONA_DESC,
    &NAMENAYO_DESC,
    &SBHOEI_DESC,
    &SBHOEIA_DESC,
];

/// Per-set MAME hardware configuration and post-load ROM patch table.
pub static GAME_META: &[GameMeta] = &[
    GameMeta {
        shortname: "supergs",
        machine: "galaxian",
        input: "superg",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "fntspcian",
        machine: "galaxian",
        input: "superg",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "galaxiamv",
        machine: "galaxian",
        input: "galaxian",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "galaxianoly",
        machine: "galaxian",
        input: "galaxianbl",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "mcwars",
        machine: "galaxian",
        input: "superg",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "galartic",
        machine: "galartic",
        input: "galartic",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "sgalwars",
        machine: "galaxian",
        input: "galaxian",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "kamikazp",
        machine: "galaxian",
        input: "kamikazp",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "blkhole",
        machine: "galaxian",
        input: "blkhole",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "orbitron",
        machine: "galaxian",
        input: "orbitron",
        init: "init_galaxian",
        patches: ORBITRON_PATCHES,
    },
    GameMeta {
        shortname: "luctoday",
        machine: "galaxian",
        input: "luctoday",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "chewing",
        machine: "galaxian",
        input: "luctoday",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "catacomb",
        machine: "galaxian",
        input: "catacomb",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "omegab",
        machine: "galaxian",
        input: "omegab",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "highroll",
        machine: "highroll",
        input: "highroll",
        init: "init_highroll",
        patches: &[],
    },
    GameMeta {
        shortname: "guttangt",
        machine: "guttangt",
        input: "guttangt",
        init: "init_guttangt",
        patches: GUTTANGT_PATCHES,
    },
    GameMeta {
        shortname: "guttangts3",
        machine: "guttangts3",
        input: "guttangt",
        init: "init_guttangts3",
        patches: GUTTANGTS3_PATCHES,
    },
    GameMeta {
        shortname: "bmxstunts",
        machine: "bmxstunts",
        input: "bmxstunts",
        init: "init_bmxstunts",
        patches: &[],
    },
    GameMeta {
        shortname: "victoryc",
        machine: "victoryc",
        input: "victoryc",
        init: "init_victoryc",
        patches: &[],
    },
    GameMeta {
        shortname: "victorycb",
        machine: "victoryc",
        input: "victoryc",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "warofbug",
        machine: "galaxian",
        input: "warofbug",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "warofbugg",
        machine: "galaxian",
        input: "warofbug",
        init: "init_warofbugg",
        patches: &[],
    },
    GameMeta {
        shortname: "warofbugu",
        machine: "galaxian",
        input: "warofbug",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "spactrai",
        machine: "spactrai",
        input: "spactrai",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "rocktcnvy",
        machine: "spactrai",
        input: "spactrai",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "redufo",
        machine: "galaxian",
        input: "redufo",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "redufob",
        machine: "galaxian",
        input: "redufob",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "redufob2",
        machine: "galaxian",
        input: "redufob",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "redufob3",
        machine: "galaxian",
        input: "redufob3",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "exodus",
        machine: "galaxian",
        input: "redufo",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "tdpgal",
        machine: "galaxian",
        input: "tdpgal",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "tdpgala",
        machine: "galaxian",
        input: "tdpgal",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "spacian2",
        machine: "galaxian",
        input: "superg",
        init: "init_nolock",
        patches: &[],
    },
    GameMeta {
        shortname: "azurian",
        machine: "galaxian",
        input: "azurian",
        init: "init_azurian",
        patches: &[],
    },
    GameMeta {
        shortname: "pisces",
        machine: "pisces",
        input: "pisces",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "piscesb",
        machine: "pisces",
        input: "piscesb",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "omni",
        machine: "pisces",
        input: "piscesb",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "supershp",
        machine: "pisces",
        input: "piscesb",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "uniwars",
        machine: "pisces",
        input: "superg",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "uniwarsa",
        machine: "pisces",
        input: "superg",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "mltiwars",
        machine: "pisces",
        input: "superg",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "gteikoku",
        machine: "pisces",
        input: "superg",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "gteikokub",
        machine: "pisces",
        input: "gteikokub",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "gteikokub2",
        machine: "pisces",
        input: "gteikokub2",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "gteikokub3",
        machine: "pisces",
        input: "superg",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "spacbatt",
        machine: "pisces",
        input: "spacbatt",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "spacbat2",
        machine: "pisces",
        input: "spacbatt",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "spacempr",
        machine: "pisces",
        input: "spacempr",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "skyraidr",
        machine: "pisces",
        input: "superg",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "galemp",
        machine: "pisces",
        input: "superg",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "asideral",
        machine: "pisces",
        input: "asideral",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "pajaroes",
        machine: "pisces",
        input: "asideral",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "vueloesp",
        machine: "pisces",
        input: "asideral",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "streakng",
        machine: "pacmanbl",
        input: "streakng",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "streaknga",
        machine: "pacmanbl",
        input: "streakng",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "pacmanbl",
        machine: "pacmanbl",
        input: "pacmanbl",
        init: "init_pacmanbl",
        patches: &[],
    },
    GameMeta {
        shortname: "pacmanbla",
        machine: "pacmanbl",
        input: "pacmanbl",
        init: "init_pacmanbl",
        patches: PACMANBLA_PATCHES,
    },
    GameMeta {
        shortname: "pacmanblb",
        machine: "pacmanbl",
        input: "pacmanblb",
        init: "init_pacmanbl",
        patches: PACMANBLB_PATCHES,
    },
    GameMeta {
        shortname: "pacmanblc",
        machine: "pacmanbl",
        input: "pacmanbl",
        init: "init_pacmanbl",
        patches: &[],
    },
    GameMeta {
        shortname: "pacmanblci",
        machine: "pacmanbl",
        input: "pacmanbl",
        init: "init_pacmanbl",
        patches: PACMANBLCI_PATCHES,
    },
    GameMeta {
        shortname: "pacmanblco",
        machine: "pacmanbl",
        input: "pacmanbl",
        init: "init_pacmanbl",
        patches: &[],
    },
    GameMeta {
        shortname: "komemokos",
        machine: "pacmanbl",
        input: "pacmanbl",
        init: "init_pacmanbl",
        patches: KOMEMOKOS_PATCHES,
    },
    GameMeta {
        shortname: "pacmanblv",
        machine: "pacmanbl",
        input: "pacmanbl",
        init: "init_pacmanbl",
        patches: &[],
    },
    GameMeta {
        shortname: "pacmanblva",
        machine: "pacmanbl",
        input: "pacmanbl",
        init: "init_pacmanbl",
        patches: PACMANBLVA_PATCHES,
    },
    GameMeta {
        shortname: "crazym",
        machine: "galaxian",
        input: "pacmanblb",
        init: "init_crazym",
        patches: CRAZYM_PATCHES,
    },
    GameMeta {
        shortname: "ghostmun",
        machine: "pacmanbl",
        input: "streakng",
        init: "init_ghostmun",
        patches: &[],
    },
    GameMeta {
        shortname: "phoenxp2",
        machine: "pisces",
        input: "phoenxp2",
        init: "init_batman2",
        patches: &[],
    },
    GameMeta {
        shortname: "batman2",
        machine: "pisces",
        input: "batman2",
        init: "init_batman2",
        patches: &[],
    },
    GameMeta {
        shortname: "ladybugg",
        machine: "pisces",
        input: "ladybugg",
        init: "init_batman2",
        patches: LADYBUGG_PATCHES,
    },
    GameMeta {
        shortname: "ladybugg2",
        machine: "ladybugg2",
        input: "ladybugg",
        init: "init_ladybugg2",
        patches: LADYBUGG2_PATCHES,
    },
    GameMeta {
        shortname: "atlantisb",
        machine: "galaxian",
        input: "atlantib",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "tenspot",
        machine: "tenspot",
        input: "tenspot",
        init: "init_tenspot",
        patches: &[],
    },
    GameMeta {
        shortname: "devilfshg",
        machine: "devilfshg",
        input: "devilfshg",
        init: "init_devilfshg",
        patches: &[],
    },
    GameMeta {
        shortname: "devilfshgb",
        machine: "devilfshg",
        input: "devilfshg",
        init: "init_galaxian",
        patches: DEVILFSHGB_PATCHES,
    },
    GameMeta {
        shortname: "zigzagb",
        machine: "zigzag",
        input: "zigzag",
        init: "init_zigzag",
        patches: ZIGZAGB_PATCHES,
    },
    GameMeta {
        shortname: "zigzagb2",
        machine: "zigzag",
        input: "zigzag",
        init: "init_zigzag",
        patches: ZIGZAGB2_PATCHES,
    },
    GameMeta {
        shortname: "gmgalax",
        machine: "gmgalax",
        input: "gmgalax",
        init: "init_gmgalax",
        patches: GMGALAX_PATCHES,
    },
    GameMeta {
        shortname: "fourplay",
        machine: "fourplay",
        input: "galaxian",
        init: "init_fourplay",
        patches: &[],
    },
    GameMeta {
        shortname: "videight",
        machine: "videight",
        input: "warofbug",
        init: "init_videight",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncrst",
        machine: "mooncrst",
        input: "mooncrst",
        init: "init_mooncrst",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncrstuk",
        machine: "mooncrst",
        input: "mooncrst",
        init: "init_mooncrst",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncrstuku",
        machine: "mooncrst",
        input: "mooncrst",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncrstu",
        machine: "mooncrst",
        input: "mooncrst",
        init: "init_mooncrst",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncrstuu",
        machine: "mooncrst",
        input: "mooncrst",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncrsto",
        machine: "mooncrst",
        input: "mooncrsa",
        init: "init_mooncrst",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncrstg",
        machine: "mooncrst",
        input: "mooncrsg",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncrsts",
        machine: "mooncrst",
        input: "mooncrst",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "eagle",
        machine: "eagle",
        input: "mooncrsa",
        init: "init_mooncrsu",
        patches: EAGLE_PATCHES,
    },
    GameMeta {
        shortname: "eagle2",
        machine: "eagle",
        input: "eagle2",
        init: "init_mooncrsu",
        patches: EAGLE2_PATCHES,
    },
    GameMeta {
        shortname: "eagle3",
        machine: "eagle",
        input: "mooncrsa",
        init: "init_mooncrsu",
        patches: EAGLE3_PATCHES,
    },
    GameMeta {
        shortname: "mooncrsb",
        machine: "mooncrst",
        input: "mooncrsa",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncrs2",
        machine: "mooncrst",
        input: "mooncrsa",
        init: "init_mooncrsu",
        patches: MOONCRS2_PATCHES,
    },
    GameMeta {
        shortname: "mooncrs3",
        machine: "mooncrst",
        input: "mooncrst",
        init: "init_mooncrsu",
        patches: MOONCRS3_PATCHES,
    },
    GameMeta {
        shortname: "mooncrs4",
        machine: "mooncrst",
        input: "mooncrst",
        init: "init_mooncrsu",
        patches: MOONCRS4_PATCHES,
    },
    GameMeta {
        shortname: "mooncrs5",
        machine: "mooncrst",
        input: "mooncrst",
        init: "init_mooncrsu",
        patches: MOONCRS5_PATCHES,
    },
    GameMeta {
        shortname: "fantazia",
        machine: "mooncrst",
        input: "fantazia",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "spctbird",
        machine: "mooncrst",
        input: "eagle2",
        init: "init_mooncrsu",
        patches: SPCTBIRD_PATCHES,
    },
    GameMeta {
        shortname: "smooncrs",
        machine: "mooncrst",
        input: "smooncrs",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "meteora",
        machine: "mooncrst",
        input: "smooncrs",
        init: "init_mooncrsu",
        patches: METEORA_PATCHES,
    },
    GameMeta {
        shortname: "mooncrstso",
        machine: "mooncrst",
        input: "mooncptc",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncptc",
        machine: "mooncrst",
        input: "mooncptc",
        init: "init_mooncrsu",
        patches: MOONCPTC_PATCHES,
    },
    GameMeta {
        shortname: "mouncrst",
        machine: "mooncrst",
        input: "mooncrst",
        init: "init_mooncrsu",
        patches: MOUNCRST_PATCHES,
    },
    GameMeta {
        shortname: "sirio2",
        machine: "mooncrst",
        input: "mooncptc",
        init: "init_mooncrsu",
        patches: SIRIO2_PATCHES,
    },
    GameMeta {
        shortname: "ataqandr",
        machine: "mooncrst",
        input: "mooncptc",
        init: "init_mooncrsu",
        patches: ATAQANDR_PATCHES,
    },
    GameMeta {
        shortname: "mutacion",
        machine: "mooncrst",
        input: "mooncptc",
        init: "init_mooncrsu",
        patches: MUTACION_PATCHES,
    },
    GameMeta {
        shortname: "sstarcrs",
        machine: "mooncrst",
        input: "mooncrsg",
        init: "init_mooncrsu",
        patches: SSTARCRS_PATCHES,
    },
    GameMeta {
        shortname: "mooncmw",
        machine: "mooncrst",
        input: "mooncrsa",
        init: "init_mooncrsu",
        patches: MOONCMW_PATCHES,
    },
    GameMeta {
        shortname: "starfgmc",
        machine: "mooncrst",
        input: "mooncrsa",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "spcdrag",
        machine: "mooncrst",
        input: "smooncrs",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "floritas",
        machine: "mooncrst",
        input: "smooncrs",
        init: "init_mooncrsu",
        patches: FLORITAS_PATCHES,
    },
    GameMeta {
        shortname: "floritasm",
        machine: "mooncrst",
        input: "smooncrs",
        init: "init_mooncrsu",
        patches: FLORITASM_PATCHES,
    },
    GameMeta {
        shortname: "mooncreg",
        machine: "mooncrst",
        input: "mooncreg",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncreg2",
        machine: "mooncrst",
        input: "mooncrsl",
        init: "init_mooncrsu",
        patches: MOONCREG2_PATCHES,
    },
    GameMeta {
        shortname: "mooncrsl",
        machine: "mooncrst",
        input: "mooncrsl",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncrecm",
        machine: "mooncrst",
        input: "mooncrsl",
        init: "init_mooncrsu",
        patches: MOONCRECM_PATCHES,
    },
    GameMeta {
        shortname: "stera",
        machine: "mooncrst",
        input: "smooncrs",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "mooncrgx",
        machine: "galaxian",
        input: "mooncrgx",
        init: "init_mooncrgx",
        patches: MOONCRGX_PATCHES,
    },
    GameMeta {
        shortname: "moonqsr",
        machine: "moonqsr",
        input: "moonqsr",
        init: "init_moonqsr",
        patches: &[],
    },
    GameMeta {
        shortname: "moonal2",
        machine: "mooncrst",
        input: "moonal2",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "moonal2b",
        machine: "mooncrst",
        input: "moonal2",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "galactica2",
        machine: "mooncrst",
        input: "moonal2",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "thepitm",
        machine: "thepitm",
        input: "thepitm",
        init: "init_mooncrsu",
        patches: &[],
    },
    GameMeta {
        shortname: "bongo",
        machine: "bongo",
        input: "bongo",
        init: "init_kong",
        patches: &[],
    },
    GameMeta {
        shortname: "bongog",
        machine: "bongog",
        input: "bongo",
        init: "init_kong",
        patches: &[],
    },
    GameMeta {
        shortname: "ckongg",
        machine: "ckongg",
        input: "ckongg",
        init: "init_ckongs",
        patches: CKONGG_PATCHES,
    },
    GameMeta {
        shortname: "ckongmc",
        machine: "ckongmc",
        input: "ckongmc",
        init: "init_ckongs",
        patches: CKONGMC_PATCHES,
    },
    GameMeta {
        shortname: "ckongmc2",
        machine: "ckongmc",
        input: "ckongmc2",
        init: "init_ckongs",
        patches: &[],
    },
    GameMeta {
        shortname: "ckonggx",
        machine: "ckongg",
        input: "ckonggx",
        init: "init_ckonggx",
        patches: &[],
    },
    GameMeta {
        shortname: "ckongcv",
        machine: "ckongg",
        input: "ckonggx",
        init: "init_ckonggx",
        patches: &[],
    },
    GameMeta {
        shortname: "ckongis",
        machine: "ckongg",
        input: "ckonggx",
        init: "init_ckonggx",
        patches: &[],
    },
    GameMeta {
        shortname: "bigkonggx",
        machine: "bigkonggx",
        input: "ckongg",
        init: "init_bigkonggx",
        patches: &[],
    },
    GameMeta {
        shortname: "bagmanmc",
        machine: "bagmanmc",
        input: "bagmanmc",
        init: "init_bagmanmc",
        patches: BAGMANMC_PATCHES,
    },
    GameMeta {
        shortname: "bagmanm2",
        machine: "bagmanmc",
        input: "bagmanmc",
        init: "init_bagmanmc",
        patches: &[],
    },
    GameMeta {
        shortname: "bagmanm3",
        machine: "bagmanmc",
        input: "bagmanmc",
        init: "init_bagmanmc",
        patches: BAGMANM3_PATCHES,
    },
    GameMeta {
        shortname: "porter",
        machine: "porter",
        input: "porter",
        init: "init_pisces",
        patches: PORTER_PATCHES,
    },
    GameMeta {
        shortname: "portera",
        machine: "porter",
        input: "portera",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta {
        shortname: "skybase",
        machine: "skybase",
        input: "skybase",
        init: "init_pisces",
        patches: &[],
    },
    GameMeta { shortname: "kong", machine: "kong", input: "kong", init: "init_kong", patches: &[] },
    GameMeta {
        shortname: "fantastc",
        machine: "fantastc",
        input: "fantastc",
        init: "init_fantastc",
        patches: &[],
    },
    GameMeta {
        shortname: "timefgtr",
        machine: "timefgtr",
        input: "timefgtr",
        init: "init_timefgtr",
        patches: &[],
    },
    GameMeta {
        shortname: "jumpbug",
        machine: "jumpbug",
        input: "jumpbug",
        init: "init_jumpbug",
        patches: &[],
    },
    GameMeta {
        shortname: "jumpbugb",
        machine: "jumpbug",
        input: "jumpbug",
        init: "init_jumpbug",
        patches: &[],
    },
    GameMeta {
        shortname: "jumpbugbrf",
        machine: "jumpbugbrf",
        input: "jumpbug",
        init: "init_jumpbug",
        patches: &[],
    },
    GameMeta {
        shortname: "jumpbugbc",
        machine: "jumpbugbrf",
        input: "jumpbug",
        init: "init_jumpbugbc",
        patches: JUMPBUGBC_PATCHES,
    },
    GameMeta {
        shortname: "olibug",
        machine: "jumpbug",
        input: "jumpbug",
        init: "init_jumpbug",
        patches: OLIBUG_PATCHES,
    },
    GameMeta {
        shortname: "levers",
        machine: "jumpbug",
        input: "levers",
        init: "init_jumpbug",
        patches: &[],
    },
    GameMeta {
        shortname: "checkman",
        machine: "checkman",
        input: "checkman",
        init: "init_checkman",
        patches: &[],
    },
    GameMeta {
        shortname: "checkmanj",
        machine: "checkmaj",
        input: "checkmaj",
        init: "init_checkmaj",
        patches: &[],
    },
    GameMeta {
        shortname: "dingo",
        machine: "checkmaj",
        input: "dingo",
        init: "init_dingo",
        patches: &[],
    },
    GameMeta {
        shortname: "dingoe",
        machine: "checkman",
        input: "dingo",
        init: "init_dingoe",
        patches: &[],
    },
    GameMeta {
        shortname: "mshuttle",
        machine: "mshuttle",
        input: "mshuttle",
        init: "init_mshuttle",
        patches: &[],
    },
    GameMeta {
        shortname: "mshuttle2",
        machine: "mshuttle",
        input: "mshuttle",
        init: "init_mshuttle",
        patches: &[],
    },
    GameMeta {
        shortname: "mshuttlea",
        machine: "mshuttle",
        input: "mshuttle",
        init: "init_mshuttle",
        patches: &[],
    },
    GameMeta {
        shortname: "mshuttlej",
        machine: "mshuttle",
        input: "mshuttle",
        init: "init_mshuttlj",
        patches: &[],
    },
    GameMeta {
        shortname: "mshuttlej2",
        machine: "mshuttle",
        input: "mshuttle",
        init: "init_mshuttlj",
        patches: &[],
    },
    GameMeta {
        shortname: "kingball",
        machine: "kingball",
        input: "kingball",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "kingballj",
        machine: "kingball",
        input: "kingball",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "froggermc",
        machine: "froggermc",
        input: "froggermc",
        init: "init_froggermc",
        patches: &[],
    },
    GameMeta {
        shortname: "frogg",
        machine: "frogg",
        input: "frogg",
        init: "init_frogg",
        patches: &[],
    },
    GameMeta {
        shortname: "froggeg",
        machine: "frogg",
        input: "frogg",
        init: "init_frogg",
        patches: &[],
    },
    GameMeta {
        shortname: "froggervd",
        machine: "froggervd",
        input: "frogger",
        init: "init_quaak",
        patches: FROGGERVD_PATCHES,
    },
    GameMeta {
        shortname: "quaak",
        machine: "quaak",
        input: "frogger",
        init: "init_quaak",
        patches: &[],
    },
    GameMeta {
        shortname: "froggeram",
        machine: "froggeram",
        input: "froggeram",
        init: "init_quaak",
        patches: &[],
    },
    GameMeta {
        shortname: "turtles",
        machine: "turtles",
        input: "turtles",
        init: "init_turtles",
        patches: &[],
    },
    GameMeta {
        shortname: "turpin",
        machine: "turtles",
        input: "turpin",
        init: "init_turtles",
        patches: &[],
    },
    GameMeta {
        shortname: "600",
        machine: "turtles",
        input: "turtles",
        init: "init_turtles",
        patches: &[],
    },
    GameMeta {
        shortname: "turpins",
        machine: "turpins",
        input: "turtles",
        init: "init_turtles",
        patches: &[],
    },
    GameMeta {
        shortname: "turpinnv",
        machine: "turpinnv",
        input: "turtles",
        init: "init_turtles",
        patches: &[],
    },
    GameMeta {
        shortname: "amidar",
        machine: "turtles",
        input: "amidaru",
        init: "init_turtles",
        patches: &[],
    },
    GameMeta {
        shortname: "amidar1",
        machine: "turtles",
        input: "amidar",
        init: "init_turtles",
        patches: &[],
    },
    GameMeta {
        shortname: "amidaru",
        machine: "turtles",
        input: "amidaru",
        init: "init_turtles",
        patches: &[],
    },
    GameMeta {
        shortname: "amidaro",
        machine: "turtles",
        input: "amidaro",
        init: "init_turtles",
        patches: &[],
    },
    GameMeta {
        shortname: "amidarb",
        machine: "turtles",
        input: "amidaru",
        init: "init_turtles",
        patches: &[],
    },
    GameMeta {
        shortname: "amidarb2",
        machine: "mandingarf",
        input: "olmandingo",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "amidarc",
        machine: "thepitm",
        input: "mandingarf",
        init: "init_turtles",
        patches: AMIDARC_PATCHES,
    },
    GameMeta {
        shortname: "amigo",
        machine: "turtles",
        input: "amidaru",
        init: "init_turtles",
        patches: &[],
    },
    GameMeta {
        shortname: "amigo2",
        machine: "amigo2",
        input: "amidaru",
        init: "init_turtles",
        patches: &[],
    },
    GameMeta {
        shortname: "amidars",
        machine: "scramble",
        input: "amidars",
        init: "init_scramble",
        patches: &[],
    },
    GameMeta {
        shortname: "mandinga",
        machine: "scramble",
        input: "amidars",
        init: "init_mandinga",
        patches: &[],
    },
    GameMeta {
        shortname: "mandingaeg",
        machine: "scramble",
        input: "amidars",
        init: "init_mandingaeg",
        patches: &[],
    },
    GameMeta {
        shortname: "mandingag",
        machine: "scramble",
        input: "amidars",
        init: "init_mandingaeg",
        patches: &[],
    },
    GameMeta {
        shortname: "mandinka",
        machine: "mandinka",
        input: "amidar",
        init: "init_scramble",
        patches: &[],
    },
    GameMeta {
        shortname: "mandingarf",
        machine: "mandingarf",
        input: "mandingarf",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "mandingac",
        machine: "mandingarf",
        input: "mandingarf",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "olmandingo",
        machine: "mandingarf",
        input: "olmandingo",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "olmandingc",
        machine: "mandingarf",
        input: "olmandingo",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "theend",
        machine: "theend",
        input: "theend",
        init: "init_theend",
        patches: &[],
    },
    GameMeta {
        shortname: "theends",
        machine: "theend",
        input: "theend",
        init: "init_theend",
        patches: &[],
    },
    GameMeta {
        shortname: "theendss",
        machine: "theend",
        input: "theend",
        init: "init_theend",
        patches: &[],
    },
    GameMeta {
        shortname: "takeoff",
        machine: "takeoff",
        input: "takeoff",
        init: "init_explorer",
        patches: &[],
    },
    GameMeta {
        shortname: "scrambles2",
        machine: "scramble",
        input: "scramble",
        init: "init_scramble",
        patches: &[],
    },
    GameMeta {
        shortname: "explorer",
        machine: "explorer",
        input: "explorer",
        init: "init_explorer",
        patches: &[],
    },
    GameMeta {
        shortname: "ncentury",
        machine: "scrammr",
        input: "scramble",
        init: "init_scramble",
        patches: &[],
    },
    GameMeta {
        shortname: "scrammr",
        machine: "scrammr",
        input: "scramble",
        init: "init_scramble",
        patches: &[],
    },
    GameMeta {
        shortname: "scramblebun",
        machine: "scrammr",
        input: "scramble",
        init: "init_scramble",
        patches: &[],
    },
    GameMeta {
        shortname: "astroamb",
        machine: "astroamb",
        input: "astroamb",
        init: "init_scramble",
        patches: ASTROAMB_PATCHES,
    },
    GameMeta {
        shortname: "seainv",
        machine: "astroamb",
        input: "astroamb",
        init: "init_scramble",
        patches: &[],
    },
    GameMeta {
        shortname: "atlantis",
        machine: "theend",
        input: "atlantis",
        init: "init_atlantis",
        patches: &[],
    },
    GameMeta {
        shortname: "atlantis2",
        machine: "theend",
        input: "atlantis",
        init: "init_atlantis",
        patches: &[],
    },
    GameMeta {
        shortname: "ozon1",
        machine: "ozon1",
        input: "ozon1",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "ckongs",
        machine: "ckongs",
        input: "ckongs",
        init: "init_ckongs",
        patches: &[],
    },
    GameMeta {
        shortname: "jungsub",
        machine: "jungsub",
        input: "jungsub",
        init: "init_jungsub",
        patches: &[],
    },
    GameMeta {
        shortname: "scorpion",
        machine: "scorpion",
        input: "scorpion",
        init: "init_scorpion",
        patches: SCORPION_PATCHES,
    },
    GameMeta {
        shortname: "scorpiona",
        machine: "scorpion",
        input: "scorpion",
        init: "init_scorpion",
        patches: &[],
    },
    GameMeta {
        shortname: "scorpionb",
        machine: "scorpion",
        input: "scorpion",
        init: "init_scorpion",
        patches: SCORPIONB_PATCHES,
    },
    GameMeta {
        shortname: "scorpionmc",
        machine: "scorpnmc",
        input: "scorpnmc",
        init: "init_batman2",
        patches: &[],
    },
    GameMeta {
        shortname: "aracnis",
        machine: "scorpnmc",
        input: "aracnis",
        init: "init_batman2",
        patches: &[],
    },
    GameMeta {
        shortname: "aracnisa",
        machine: "scorpnmc",
        input: "aracnis",
        init: "init_batman2",
        patches: ARACNISA_PATCHES,
    },
    GameMeta {
        shortname: "sfx",
        machine: "sfx",
        input: "sfx",
        init: "init_sfx",
        patches: SFX_PATCHES,
    },
    GameMeta {
        shortname: "skelagon",
        machine: "sfx",
        input: "sfx",
        init: "init_sfx",
        patches: SKELAGON_PATCHES,
    },
    GameMeta {
        shortname: "monsterz",
        machine: "monsterz",
        input: "monsterz",
        init: "init_monsterz",
        patches: &[],
    },
    GameMeta {
        shortname: "monsterza",
        machine: "monsterz",
        input: "monsterz",
        init: "init_monsterz",
        patches: &[],
    },
    GameMeta {
        shortname: "scobra",
        machine: "scobra",
        input: "scobra",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "scobrase",
        machine: "scobra",
        input: "scobra",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "scobras",
        machine: "scobra",
        input: "scobras",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "scobrae",
        machine: "scobra",
        input: "scobras",
        init: "init_scobrae",
        patches: &[],
    },
    GameMeta {
        shortname: "scobrae2",
        machine: "scobra",
        input: "scobras",
        init: "init_scobrae",
        patches: &[],
    },
    GameMeta {
        shortname: "scobrab",
        machine: "scobra",
        input: "scobras",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "scobrag",
        machine: "scobra",
        input: "scobras",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "scobraggi",
        machine: "scobra",
        input: "scobras",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "suprheli",
        machine: "scobra",
        input: "scobras",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "moonwar",
        machine: "moonwar",
        input: "moonwar",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "moonwara",
        machine: "moonwar",
        input: "moonwara",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "armorcar",
        machine: "scobra",
        input: "armorcar",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "armorcar2",
        machine: "scobra",
        input: "armorcar2",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "tazmania",
        machine: "scobra",
        input: "tazmania",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "mimonkey",
        machine: "mimonkey",
        input: "mimonkey",
        init: "init_mimonkey",
        patches: &[],
    },
    GameMeta {
        shortname: "mimonsco",
        machine: "mimonkey",
        input: "mimonsco",
        init: "init_mimonkeyb",
        patches: &[],
    },
    GameMeta {
        shortname: "mimonscr",
        machine: "mimonscr",
        input: "mimonkey",
        init: "init_mimonkeyb",
        patches: &[],
    },
    GameMeta {
        shortname: "mimonscra",
        machine: "mimonscr",
        input: "mimonkey",
        init: "init_mimonkeyb",
        patches: &[],
    },
    GameMeta {
        shortname: "anteater",
        machine: "anteater",
        input: "anteater",
        init: "init_anteater",
        patches: &[],
    },
    GameMeta {
        shortname: "anteateruk",
        machine: "anteateruk",
        input: "anteateruk",
        init: "init_anteateruk",
        patches: ANTEATERUK_PATCHES,
    },
    GameMeta {
        shortname: "anteaterg",
        machine: "anteaterg",
        input: "anteateruk",
        init: "init_anteateruk",
        patches: ANTEATERG_PATCHES,
    },
    GameMeta {
        shortname: "anteatergg",
        machine: "anteatergg",
        input: "anteatergg",
        init: "init_galaxian",
        patches: &[],
    },
    GameMeta {
        shortname: "calipso",
        machine: "scobra",
        input: "calipso",
        init: "init_calipso",
        patches: &[],
    },
    GameMeta {
        shortname: "losttomb",
        machine: "scobra",
        input: "losttomb",
        init: "init_losttomb",
        patches: &[],
    },
    GameMeta {
        shortname: "losttombh",
        machine: "scobra",
        input: "losttomb",
        init: "init_losttomb",
        patches: &[],
    },
    GameMeta {
        shortname: "spdcoin",
        machine: "scobra",
        input: "spdcoin",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "superbon",
        machine: "scobra",
        input: "superbon",
        init: "init_superbon",
        patches: &[],
    },
    GameMeta {
        shortname: "superbona",
        machine: "scobra",
        input: "superbon",
        init: "init_scobra",
        patches: &[],
    },
    GameMeta {
        shortname: "namenayo",
        machine: "namenayo",
        input: "namenayo",
        init: "init_namenayo",
        patches: NAMENAYO_PATCHES,
    },
    GameMeta {
        shortname: "sbhoei",
        machine: "sbhoei",
        input: "sbhoei",
        init: "init_sbhoei",
        patches: &[],
    },
    GameMeta {
        shortname: "sbhoeia",
        machine: "sbhoei",
        input: "sbhoei",
        init: "init_sbhoei",
        patches: &[],
    },
];

/// Looks up hardware metadata for a shortname.
#[must_use]
pub fn find_meta(shortname: &str) -> Option<&'static GameMeta> {
    GAME_META.iter().find(|m| m.shortname.eq_ignore_ascii_case(shortname))
}
