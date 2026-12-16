//! Static ROM set manifests for all 55 Jaleco MegaSystem 1 parent and clone sets.
//!
//! Derived from audited MAME `mame0289` (`src/mame/jaleco/megasys1.cpp`, BSD-3-Clause).
#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::DRIVER_ID;

static LOMAKAI_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "lom_30.rom",
        size: 0x20000,
        crc32: 0xBA6D65B8,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lom_20.rom",
        size: 0x20000,
        crc32: 0x56A00DC2,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static LOMAKAI_R1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lom_01.rom",
    size: 0x10000,
    crc32: 0x46E85E90,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static LOMAKAI_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lom_05.rom",
    size: 0x20000,
    crc32: 0xD04FC713,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static LOMAKAI_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lom_08.rom",
    size: 0x10000,
    crc32: 0xBDB15E67,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static LOMAKAI_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lom_06.rom",
    size: 0x20000,
    crc32: 0xF33B6EED,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static LOMAKAI_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "makaiden.9",
        size: 0x100,
        crc32: 0x3567065D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "makaiden.10",
        size: 0x100,
        crc32: 0xE6709C51,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static LOMAKAI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: LOMAKAI_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LOMAKAI_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: LOMAKAI_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LOMAKAI_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: LOMAKAI_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: LOMAKAI_R5_ENTRIES,
    },
];
static LOMAKAI_DESC: RomSetDesc = RomSetDesc {
    shortname: "lomakai",
    parent: None,
    bios: None,
    description: "Legend of Makai (World)",
    year: "1988",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1800,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LOMAKAI_REGIONS,
};

static MAKAIDEN_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "makaiden.3a",
        size: 0x20000,
        crc32: 0x87CF81D1,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "makaiden.2a",
        size: 0x20000,
        crc32: 0xD40E0FEA,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static MAKAIDEN_R1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lom_01.rom",
    size: 0x10000,
    crc32: 0x46E85E90,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MAKAIDEN_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lom_05.rom",
    size: 0x20000,
    crc32: 0xD04FC713,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MAKAIDEN_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "makaiden.8",
    size: 0x10000,
    crc32: 0xA7F623F9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MAKAIDEN_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lom_06.rom",
    size: 0x20000,
    crc32: 0xF33B6EED,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MAKAIDEN_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "makaiden.9",
        size: 0x100,
        crc32: 0x3567065D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "makaiden.10",
        size: 0x100,
        crc32: 0xE6709C51,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MAKAIDEN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: MAKAIDEN_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MAKAIDEN_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: MAKAIDEN_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MAKAIDEN_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: MAKAIDEN_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MAKAIDEN_R5_ENTRIES,
    },
];
static MAKAIDEN_DESC: RomSetDesc = RomSetDesc {
    shortname: "makaiden",
    parent: Some("lomakai"),
    bios: None,
    description: "Makai Densetsu (Japan)",
    year: "1988",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1800,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MAKAIDEN_REGIONS,
};

static P47_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47us3.bin",
        size: 0x20000,
        crc32: 0x022E58B8,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "p47us1.bin",
        size: 0x20000,
        crc32: 0xED926BD8,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static P47_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_9.bin",
        size: 0x10000,
        crc32: 0xFFCF318E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "p47j_19.bin",
        size: 0x10000,
        crc32: 0xADB8C12E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static P47_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_5.bin",
        size: 0x20000,
        crc32: 0xFE65B65C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_6.bin",
        size: 0x20000,
        crc32: 0xE191D2D2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_7.bin",
        size: 0x20000,
        crc32: 0xF77723B7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static P47_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_23.bin",
        size: 0x20000,
        crc32: 0x6E9BC864,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_23.bin",
        size: 0x20000,
        crc32: 0x6E9BC864,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_12.bin",
        size: 0x20000,
        crc32: 0x5268395F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static P47_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "p47us16.bin",
    size: 0x10000,
    crc32: 0x5A682C8F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static P47_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_27.bin",
        size: 0x20000,
        crc32: 0x9E2BDE8E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_18.bin",
        size: 0x20000,
        crc32: 0x29D8F676,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_26.bin",
        size: 0x20000,
        crc32: 0x4D07581A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_26.bin",
        size: 0x20000,
        crc32: 0x4D07581A,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static P47_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_20.bin",
        size: 0x20000,
        crc32: 0x2ED53624,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_21.bin",
        size: 0x20000,
        crc32: 0x6F56B56D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static P47_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_10.bin",
        size: 0x20000,
        crc32: 0xB9D79C1E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_11.bin",
        size: 0x20000,
        crc32: 0xFA0D1887,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static P47_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "p-47.14m",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static P47_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: P47_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: P47_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47_R5_ENTRIES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: P47_R6_ENTRIES },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: P47_R7_ENTRIES },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: P47_R8_ENTRIES },
];
static P47_DESC: RomSetDesc = RomSetDesc {
    shortname: "p47",
    parent: None,
    bios: None,
    description: "P-47: The Phantom Fighter (World)",
    year: "1988",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: P47_REGIONS,
};

static P47A_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jaleco_export_p-47_3.rom2",
        size: 0x20000,
        crc32: 0x022E58B8,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_export_p-47_1.rom1",
        size: 0x20000,
        crc32: 0xED926BD8,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static P47A_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jaleco_p-47_9.rom8",
        size: 0x10000,
        crc32: 0xFFCF318E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_p-47_19.rom7",
        size: 0x10000,
        crc32: 0xADB8C12E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static P47A_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hn62312ap_c42.rom4",
        size: 0x40000,
        crc32: 0x8A75E0C3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jaleco_p-47_7.rom3",
        size: 0x10000,
        crc32: 0xF3B1850A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static P47A_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jaleco_p-47_23.rom5",
        size: 0x20000,
        crc32: 0x6E9BC864,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jaleco_p-47_23.rom5",
        size: 0x20000,
        crc32: 0x6E9BC864,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jaleco_p-47_12.rom6",
        size: 0x20000,
        crc32: 0x5268395F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static P47A_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jaleco_p-47_16.rom12",
    size: 0x10000,
    crc32: 0x30E44375,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static P47A_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hn62312ap_c45.rom11",
        size: 0x40000,
        crc32: 0xA239BAF4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jaleco_p-47_26.rom13",
        size: 0x20000,
        crc32: 0x4D07581A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jaleco_p-47_26.rom13",
        size: 0x20000,
        crc32: 0x4D07581A,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static P47A_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hn62312ap_c44.rom9",
    size: 0x40000,
    crc32: 0xA5F6DA1F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static P47A_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hn62312ap_c43.rom10",
    size: 0x40000,
    crc32: 0x9149286B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static P47A_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "p-47.14m",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static P47A_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47A_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: P47A_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47A_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47A_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: P47A_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47A_R5_ENTRIES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: P47A_R6_ENTRIES },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: P47A_R7_ENTRIES },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: P47A_R8_ENTRIES },
];
static P47A_DESC: RomSetDesc = RomSetDesc {
    shortname: "p47a",
    parent: Some("p47"),
    bios: None,
    description: "P-47: The Freedom Fighter (World)",
    year: "1988",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: P47A_REGIONS,
};

static P47J_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_3.bin",
        size: 0x20000,
        crc32: 0x11C655E5,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "p47j_1.bin",
        size: 0x20000,
        crc32: 0x0A5998DE,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static P47J_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_9.bin",
        size: 0x10000,
        crc32: 0xFFCF318E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "p47j_19.bin",
        size: 0x10000,
        crc32: 0xADB8C12E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static P47J_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_5.bin",
        size: 0x20000,
        crc32: 0xFE65B65C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_6.bin",
        size: 0x20000,
        crc32: 0xE191D2D2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_7.bin",
        size: 0x20000,
        crc32: 0xF77723B7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static P47J_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_23.bin",
        size: 0x20000,
        crc32: 0x6E9BC864,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_23.bin",
        size: 0x20000,
        crc32: 0x6E9BC864,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_12.bin",
        size: 0x20000,
        crc32: 0x5268395F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static P47J_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "p47j_16.bin",
    size: 0x10000,
    crc32: 0x30E44375,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static P47J_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_27.bin",
        size: 0x20000,
        crc32: 0x9E2BDE8E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_18.bin",
        size: 0x20000,
        crc32: 0x29D8F676,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_26.bin",
        size: 0x20000,
        crc32: 0x4D07581A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_26.bin",
        size: 0x20000,
        crc32: 0x4D07581A,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static P47J_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_20.bin",
        size: 0x20000,
        crc32: 0x2ED53624,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_21.bin",
        size: 0x20000,
        crc32: 0x6F56B56D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static P47J_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_10.bin",
        size: 0x20000,
        crc32: 0xB9D79C1E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_11.bin",
        size: 0x20000,
        crc32: 0xFA0D1887,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static P47J_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "p-47.14m",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static P47J_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47J_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: P47J_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47J_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47J_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: P47J_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47J_R5_ENTRIES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: P47J_R6_ENTRIES },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: P47J_R7_ENTRIES },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: P47J_R8_ENTRIES },
];
static P47J_DESC: RomSetDesc = RomSetDesc {
    shortname: "p47j",
    parent: Some("p47"),
    bios: None,
    description: "P-47: The Freedom Fighter (Japan)",
    year: "1988",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: P47J_REGIONS,
};

static P47JE_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "export_p-47_3.rom2",
        size: 0x20000,
        crc32: 0x37185412,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "export_p-47_1.rom1",
        size: 0x20000,
        crc32: 0x3925DD4F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static P47JE_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_9.bin",
        size: 0x10000,
        crc32: 0xFFCF318E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "p47j_19.bin",
        size: 0x10000,
        crc32: 0xADB8C12E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static P47JE_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_5.bin",
        size: 0x20000,
        crc32: 0xFE65B65C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_6.bin",
        size: 0x20000,
        crc32: 0xE191D2D2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_7.bin",
        size: 0x20000,
        crc32: 0xF77723B7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static P47JE_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_23.bin",
        size: 0x20000,
        crc32: 0x6E9BC864,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_23.bin",
        size: 0x20000,
        crc32: 0x6E9BC864,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_12.bin",
        size: 0x20000,
        crc32: 0x5268395F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static P47JE_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "p47j_16.bin",
    size: 0x10000,
    crc32: 0x30E44375,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static P47JE_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_27.bin",
        size: 0x20000,
        crc32: 0x9E2BDE8E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_18.bin",
        size: 0x20000,
        crc32: 0x29D8F676,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "export_17.rom15",
        size: 0x20000,
        crc32: 0xB6C2E241,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_26.bin",
        size: 0x20000,
        crc32: 0x4D07581A,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static P47JE_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_20.bin",
        size: 0x20000,
        crc32: 0x2ED53624,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_21.bin",
        size: 0x20000,
        crc32: 0x6F56B56D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static P47JE_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p47j_10.bin",
        size: 0x20000,
        crc32: 0xB9D79C1E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p47j_11.bin",
        size: 0x20000,
        crc32: 0xFA0D1887,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static P47JE_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "p-47.14m",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static P47JE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47JE_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: P47JE_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47JE_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47JE_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: P47JE_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47JE_R5_ENTRIES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: P47JE_R6_ENTRIES },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: P47JE_R7_ENTRIES },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: P47JE_R8_ENTRIES },
];
static P47JE_DESC: RomSetDesc = RomSetDesc {
    shortname: "p47je",
    parent: Some("p47"),
    bios: None,
    description: "P-47: The Freedom Fighter (Japan, Export)",
    year: "1988",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: P47JE_REGIONS,
};

static P47BL_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "12.bin",
        size: 0x10000,
        crc32: 0xCC81ABD8,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "13.bin",
        size: 0x10000,
        crc32: 0xF3EA8A3E,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "10.bin",
        size: 0x10000,
        crc32: 0x8EBFF1D8,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "11.bin",
        size: 0x10000,
        crc32: 0x7E0033AF,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];
static P47BL_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "3.bin",
        size: 0x10000,
        crc32: 0x617906D6,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "2.bin",
        size: 0x10000,
        crc32: 0xCDE8F971,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static P47BL_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.bin",
    size: 0x10000,
    crc32: 0x5C38BF63,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static P47BL_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "20.bin",
        size: 0x10000,
        crc32: 0xC10EAC26,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "21.bin",
        size: 0x10000,
        crc32: 0x653F1115,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "19.bin",
        size: 0x10000,
        crc32: 0x5CBACE5D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.bin",
        size: 0x10000,
        crc32: 0xF3B1850A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static P47BL_R4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "14.bin",
        size: 0x10000,
        crc32: 0x74C1C930,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.bin",
        size: 0x10000,
        crc32: 0x74C1C930,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x10000,
        crc32: 0x1F470AE9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x10000,
        crc32: 0x1F470AE9,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.bin",
        size: 0x10000,
        crc32: 0x99AFBDF5,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.bin",
        size: 0x10000,
        crc32: 0x333F2164,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static P47BL_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "18.bin",
    size: 0x10000,
    crc32: 0x30E44375,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static P47BL_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "4.bin",
        size: 0x10000,
        crc32: 0xC94B1E7B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x10000,
        crc32: 0x0060F8D1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x10000,
        crc32: 0x46969C51,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x10000,
        crc32: 0xDF28C273,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x10000,
        crc32: 0xF206218A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x10000,
        crc32: 0xF206218A,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.bin",
        size: 0x10000,
        crc32: 0x96194148,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.bin",
        size: 0x10000,
        crc32: 0x96194148,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static P47BL_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s131n",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static P47BL_R8_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pal16l8.c131",
        size: 0x104,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "pal16l8.c159",
        size: 0x104,
        crc32: 0x00000000,
        offset: 0x200,
        flags: RomFlags::NO_DUMP,
    },
];
static P47BL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47BL_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: P47BL_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "extracpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: P47BL_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47BL_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47BL_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: P47BL_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: P47BL_R6_ENTRIES,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: P47BL_R7_ENTRIES },
    RomRegionDesc { name: "pld", total_size: 0x400, fill_byte: 0x00, entries: P47BL_R8_ENTRIES },
];
static P47BL_DESC: RomSetDesc = RomSetDesc {
    shortname: "p47bl",
    parent: Some("p47"),
    bios: None,
    description: "P-47: The Freedom Fighter (World, bootleg)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: P47BL_REGIONS,
};

static KICKOFF_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kioff03.rom",
        size: 0x10000,
        crc32: 0x3B01BE65,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kioff01.rom",
        size: 0x10000,
        crc32: 0xAE6E68A1,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static KICKOFF_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kioff09.rom",
        size: 0x10000,
        crc32: 0x1770E980,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kioff19.rom",
        size: 0x10000,
        crc32: 0x1B03BBE4,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static KICKOFF_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kioff05.rom",
        size: 0x20000,
        crc32: 0xE7232103,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kioff06.rom",
        size: 0x20000,
        crc32: 0xA0B3CB75,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kioff07.rom",
        size: 0x20000,
        crc32: 0xED649919,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static KICKOFF_R3_ENTRIES: &[RomEntry] = &[];
static KICKOFF_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "kioff16.rom",
    size: 0x20000,
    crc32: 0x22C46314,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static KICKOFF_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kioff27.rom",
        size: 0x20000,
        crc32: 0xCA221AE2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kioff18.rom",
        size: 0x20000,
        crc32: 0xD7909ADA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kioff17.rom",
        size: 0x20000,
        crc32: 0xF171559E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kioff26.rom",
        size: 0x20000,
        crc32: 0x2A90DF1B,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static KICKOFF_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kioff20.rom",
        size: 0x20000,
        crc32: 0x5C28BD2D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kioff21.rom",
        size: 0x20000,
        crc32: 0x195940CF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static KICKOFF_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "kioff10.rom",
    size: 0x20000,
    crc32: 0xFD739FEC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static KICKOFF_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "kick.14m",
    size: 0x200,
    crc32: 0x85B30AC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static KICKOFF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: KICKOFF_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: KICKOFF_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: KICKOFF_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: KICKOFF_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: KICKOFF_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: KICKOFF_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: KICKOFF_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: KICKOFF_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: KICKOFF_R8_ENTRIES,
    },
];
static KICKOFF_DESC: RomSetDesc = RomSetDesc {
    shortname: "kickoff",
    parent: None,
    bios: None,
    description: "Kick Off: Jaleco Cup (Japan)",
    year: "1988",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: false,
    regions: KICKOFF_REGIONS,
};

static KICKOFFB_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "k-14.1b",
        size: 0x10000,
        crc32: 0xB728C1AF,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "k-13.1a",
        size: 0x10000,
        crc32: 0x93A8483F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static KICKOFFB_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "k-4.3k",
        size: 0x10000,
        crc32: 0xAE816738,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "k-3.3h",
        size: 0x10000,
        crc32: 0xB3D6C452,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static KICKOFFB_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "k-18.2p",
        size: 0x10000,
        crc32: 0xE3EB2F5B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-19.3p",
        size: 0x10000,
        crc32: 0xB0DFDD52,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-17.1p",
        size: 0x10000,
        crc32: 0xCEAAC281,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-20.4p",
        size: 0x10000,
        crc32: 0xC79BC519,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f-23.6p",
        size: 0x10000,
        crc32: 0xE865E811,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f-24.7p",
        size: 0x10000,
        crc32: 0x57E5D4D0,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static KICKOFFB_R3_ENTRIES: &[RomEntry] = &[];
static KICKOFFB_R4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "k-16.16h",
        size: 0x10000,
        crc32: 0xD3E9EB63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-15.15h",
        size: 0x10000,
        crc32: 0x304BEF85,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static KICKOFFB_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "k-7.17g",
        size: 0x10000,
        crc32: 0xB27D1691,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-10.18g",
        size: 0x10000,
        crc32: 0xC02CFDAA,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-8.17h",
        size: 0x10000,
        crc32: 0x9BE1949A,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-11.18h",
        size: 0x10000,
        crc32: 0xD4A6EA48,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-5.16g",
        size: 0x10000,
        crc32: 0xF7232C58,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-6.16h",
        size: 0x10000,
        crc32: 0x6BC0F046,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-9.17k",
        size: 0x10000,
        crc32: 0x063AD48D,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k-12.18k",
        size: 0x10000,
        crc32: 0xA79BB2DC,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static KICKOFFB_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "k-1.1h",
    size: 0x10000,
    crc32: 0x4E09F403,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static KICKOFFB_R7_ENTRIES: &[RomEntry] = &[];
static KICKOFFB_R8_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pal16l8b-2cn.12k",
        size: 0x104,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "pal16l8b-2cn.12p",
        size: 0x104,
        crc32: 0x00000000,
        offset: 0x104,
        flags: RomFlags::NO_DUMP,
    },
];
static KICKOFFB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: KICKOFFB_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: KICKOFFB_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: KICKOFFB_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: KICKOFFB_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: KICKOFFB_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: KICKOFFB_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: KICKOFFB_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0xFF,
        entries: KICKOFFB_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x208,
        fill_byte: 0x00,
        entries: KICKOFFB_R8_ENTRIES,
    },
];
static KICKOFFB_DESC: RomSetDesc = RomSetDesc {
    shortname: "kickoffb",
    parent: Some("kickoff"),
    bios: None,
    description: "Kick Off: World Cup (bootleg)",
    year: "1988",
    manufacturer: "bootleg (Comodo)",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: false,
    regions: KICKOFFB_REGIONS,
};

static TSHINGEN_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "shing_02.rom",
        size: 0x20000,
        crc32: 0xD9AB5B78,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "shing_01.rom",
        size: 0x20000,
        crc32: 0xA9D2DE20,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static TSHINGEN_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "takeda5.bin",
        size: 0x10000,
        crc32: 0xFBDC51C0,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "takeda6.bin",
        size: 0x10000,
        crc32: 0x8FA65B69,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static TSHINGEN_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "takeda11.bin",
        size: 0x20000,
        crc32: 0xBF0B40A6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "shing_12.rom",
        size: 0x20000,
        crc32: 0x5E4ADEDB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TSHINGEN_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "shing_15.rom",
        size: 0x20000,
        crc32: 0x9DB18233,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda16.bin",
        size: 0x20000,
        crc32: 0xCEDA9DD6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda17.bin",
        size: 0x20000,
        crc32: 0x3D4371DC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static TSHINGEN_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "shing_19.rom",
    size: 0x10000,
    crc32: 0x97282D9D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TSHINGEN_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "shing_20.rom",
        size: 0x20000,
        crc32: 0x7F6F8384,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda21.bin",
        size: 0x20000,
        crc32: 0x12FB006B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda22.bin",
        size: 0x20000,
        crc32: 0xB165B6AE,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda23.bin",
        size: 0x20000,
        crc32: 0x37CB9214,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static TSHINGEN_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "takeda9.bin",
        size: 0x20000,
        crc32: 0xDB7F3F4F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda10.bin",
        size: 0x20000,
        crc32: 0xC9959D71,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TSHINGEN_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "shing_07.rom",
        size: 0x20000,
        crc32: 0xC37ECBDC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "shing_08.rom",
        size: 0x20000,
        crc32: 0x36D56C8C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TSHINGEN_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ts.14m",
    size: 0x200,
    crc32: 0x85B30AC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TSHINGEN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TSHINGEN_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TSHINGEN_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TSHINGEN_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TSHINGEN_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TSHINGEN_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TSHINGEN_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TSHINGEN_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TSHINGEN_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: TSHINGEN_R8_ENTRIES,
    },
];
static TSHINGEN_DESC: RomSetDesc = RomSetDesc {
    shortname: "tshingen",
    parent: None,
    bios: None,
    description: "Shingen Samurai-Fighter (Japan, English)",
    year: "1988",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TSHINGEN_REGIONS,
};

static TSHINGENA_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "takeda2.bin",
        size: 0x20000,
        crc32: 0x6DDFC9F3,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "takeda1.bin",
        size: 0x20000,
        crc32: 0x1AFC6B7D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static TSHINGENA_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "takeda5.bin",
        size: 0x10000,
        crc32: 0xFBDC51C0,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "takeda6.bin",
        size: 0x10000,
        crc32: 0x8FA65B69,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static TSHINGENA_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "takeda11.bin",
        size: 0x20000,
        crc32: 0xBF0B40A6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda12.bin",
        size: 0x20000,
        crc32: 0x07987D89,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TSHINGENA_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "takeda15.bin",
        size: 0x20000,
        crc32: 0x4C316B79,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda16.bin",
        size: 0x20000,
        crc32: 0xCEDA9DD6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda17.bin",
        size: 0x20000,
        crc32: 0x3D4371DC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static TSHINGENA_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "takeda19.bin",
    size: 0x10000,
    crc32: 0x2CA2420D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TSHINGENA_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "takeda20.bin",
        size: 0x20000,
        crc32: 0x1BFD636F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda21.bin",
        size: 0x20000,
        crc32: 0x12FB006B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda22.bin",
        size: 0x20000,
        crc32: 0xB165B6AE,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda23.bin",
        size: 0x20000,
        crc32: 0x37CB9214,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static TSHINGENA_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "takeda9.bin",
        size: 0x20000,
        crc32: 0xDB7F3F4F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "takeda10.bin",
        size: 0x20000,
        crc32: 0xC9959D71,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TSHINGENA_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "shing_07.rom",
        size: 0x20000,
        crc32: 0xC37ECBDC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "shing_08.rom",
        size: 0x20000,
        crc32: 0x36D56C8C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TSHINGENA_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ts.14m",
    size: 0x200,
    crc32: 0x85B30AC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TSHINGENA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TSHINGENA_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TSHINGENA_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TSHINGENA_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TSHINGENA_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TSHINGENA_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TSHINGENA_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TSHINGENA_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TSHINGENA_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: TSHINGENA_R8_ENTRIES,
    },
];
static TSHINGENA_DESC: RomSetDesc = RomSetDesc {
    shortname: "tshingena",
    parent: Some("tshingen"),
    bios: None,
    description: "Takeda Shingen (Japan, Japanese)",
    year: "1988",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TSHINGENA_REGIONS,
};

static KAZAN_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kazan.2",
        size: 0x20000,
        crc32: 0x072AA3D6,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kazan.1",
        size: 0x20000,
        crc32: 0xB9801E2D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "iga_03.bin",
        size: 0x10000,
        crc32: 0xDE5937AD,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "iga_04.bin",
        size: 0x10000,
        crc32: 0xAFAF0480,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static KAZAN_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "iga_05.bin",
        size: 0x10000,
        crc32: 0x13580868,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "iga_06.bin",
        size: 0x10000,
        crc32: 0x7904D5DD,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static KAZAN_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kazan.11",
        size: 0x20000,
        crc32: 0x08E54137,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kazan.12",
        size: 0x20000,
        crc32: 0xE89D58BD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static KAZAN_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kazan.15",
        size: 0x20000,
        crc32: 0x48B28AA9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kazan.16",
        size: 0x20000,
        crc32: 0x07EAB526,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kazan.17",
        size: 0x20000,
        crc32: 0x617269EA,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kazan.18",
        size: 0x20000,
        crc32: 0x52FC1B4B,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static KAZAN_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "kazan.19",
    size: 0x10000,
    crc32: 0xB3A9A4AE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static KAZAN_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kazan.20",
        size: 0x20000,
        crc32: 0xEE5819D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kazan.21",
        size: 0x20000,
        crc32: 0xABF14D39,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kazan.22",
        size: 0x20000,
        crc32: 0x646933C4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kazan.23",
        size: 0x20000,
        crc32: 0x0B531AEE,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static KAZAN_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kazan.9",
        size: 0x20000,
        crc32: 0x5C28BD2D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kazan.10",
        size: 0x10000,
        crc32: 0xCD6C7978,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static KAZAN_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kazan.7",
        size: 0x20000,
        crc32: 0x42F228F8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kazan.8",
        size: 0x20000,
        crc32: 0xEBD1C883,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static KAZAN_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "kazan.14m",
    size: 0x200,
    crc32: 0x85B30AC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static KAZAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: KAZAN_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: KAZAN_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: KAZAN_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: KAZAN_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: KAZAN_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: KAZAN_R5_ENTRIES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: KAZAN_R6_ENTRIES },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: KAZAN_R7_ENTRIES },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: KAZAN_R8_ENTRIES },
];
static KAZAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "kazan",
    parent: None,
    bios: None,
    description: "Ninja Kazan (World)",
    year: "1988",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KAZAN_REGIONS,
};

static IGANINJU_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "iga_02.bin",
        size: 0x20000,
        crc32: 0xBD00C280,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "iga_01.bin",
        size: 0x20000,
        crc32: 0xFA416A9E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "iga_03.bin",
        size: 0x10000,
        crc32: 0xDE5937AD,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "iga_04.bin",
        size: 0x10000,
        crc32: 0xAFAF0480,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static IGANINJU_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "iga_05.bin",
        size: 0x10000,
        crc32: 0x13580868,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "iga_06.bin",
        size: 0x10000,
        crc32: 0x7904D5DD,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static IGANINJU_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "iga_14.bin",
    size: 0x40000,
    crc32: 0xC707D513,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static IGANINJU_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "iga_18.bin",
    size: 0x80000,
    crc32: 0x6C727519,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static IGANINJU_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "iga_19.bin",
    size: 0x20000,
    crc32: 0x98A7E998,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static IGANINJU_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "iga_23.bin",
    size: 0x80000,
    crc32: 0xFB58C5F4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static IGANINJU_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "iga_10.bin",
    size: 0x40000,
    crc32: 0x67A89E0D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static IGANINJU_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "iga_08.bin",
    size: 0x40000,
    crc32: 0x857DBF60,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static IGANINJU_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "iga.14m",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static IGANINJU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: IGANINJU_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: IGANINJU_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: IGANINJU_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: IGANINJU_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: IGANINJU_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: IGANINJU_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: IGANINJU_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: IGANINJU_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: IGANINJU_R8_ENTRIES,
    },
];
static IGANINJU_DESC: RomSetDesc = RomSetDesc {
    shortname: "iganinju",
    parent: Some("kazan"),
    bios: None,
    description: "Iga Ninjyutsuden (Japan)",
    year: "1988",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: IGANINJU_REGIONS,
};

static IGANINJUB_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "19.a12",
        size: 0x10000,
        crc32: 0x6B4C16AC,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "23.13",
        size: 0x10000,
        crc32: 0x03BFDA29,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "20.a13",
        size: 0x10000,
        crc32: 0xFA0705FB,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "24.12",
        size: 0x10000,
        crc32: 0x2DE40303,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "c",
        size: 0x10000,
        crc32: 0xDE5937AD,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "b",
        size: 0x10000,
        crc32: 0xAFAF0480,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static IGANINJUB_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5.9.c",
        size: 0x10000,
        crc32: 0x13580868,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "4.6.c",
        size: 0x10000,
        crc32: 0x7904D5DD,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static IGANINJUB_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "15.20",
        size: 0x10000,
        crc32: 0xE2583BCD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.a21",
        size: 0x10000,
        crc32: 0x2F9FD524,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.19",
        size: 0x10000,
        crc32: 0xEC835D5C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17",
        size: 0x10000,
        crc32: 0x24751B73,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static IGANINJUB_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "25.a12",
        size: 0x10000,
        crc32: 0xC41A4C20,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a.a15",
        size: 0x10000,
        crc32: 0x69B3716B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d",
        size: 0x10000,
        crc32: 0x71941062,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e",
        size: 0x10000,
        crc32: 0x89C4D42B,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.a17",
        size: 0x10000,
        crc32: 0x5589325D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "21.a16",
        size: 0x10000,
        crc32: 0x5C42BE93,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f",
        size: 0x10000,
        crc32: 0xA7A2AEA7,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h",
        size: 0x10000,
        crc32: 0xD609E379,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static IGANINJUB_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "18.18",
    size: 0x10000,
    crc32: 0xB3A9A4AE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static IGANINJUB_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7.2.q",
        size: 0x10000,
        crc32: 0xDB4E04C7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.1.r",
        size: 0x10000,
        crc32: 0x1B7A0C3F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.5.q",
        size: 0x10000,
        crc32: 0x0F8E66D6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.4.r",
        size: 0x10000,
        crc32: 0x37F6277F,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.p",
        size: 0x10000,
        crc32: 0x41D7CCAF,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.p",
        size: 0x10000,
        crc32: 0x3178FAC1,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.8.q",
        size: 0x10000,
        crc32: 0xB8BDC11D,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.7.r",
        size: 0x10000,
        crc32: 0x78449E50,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static IGANINJUB_R6_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.a", size: 0x10000, crc32: 0x64F13DA0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.a",
        size: 0x10000,
        crc32: 0xD33A8268,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.a",
        size: 0x10000,
        crc32: 0xE7268807,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static IGANINJUB_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "kazan.14m",
    size: 0x200,
    crc32: 0x85B30AC4,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static IGANINJUB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: IGANINJUB_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: IGANINJUB_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: IGANINJUB_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: IGANINJUB_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: IGANINJUB_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: IGANINJUB_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: IGANINJUB_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: IGANINJUB_R7_ENTRIES,
    },
];
static IGANINJUB_DESC: RomSetDesc = RomSetDesc {
    shortname: "iganinjub",
    parent: Some("kazan"),
    bios: None,
    description: "Iga Ninjyutsuden (Japan, bootleg)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: IGANINJUB_REGIONS,
};

static ASTYANAX_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan2.bin",
        size: 0x20000,
        crc32: 0x1B598DCC,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "astyan1.bin",
        size: 0x20000,
        crc32: 0x1A1AD3CF,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "astyan3.bin",
        size: 0x10000,
        crc32: 0x097B53A6,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "astyan4.bin",
        size: 0x10000,
        crc32: 0x1E1CBDB2,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static ASTYANAX_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan5.bin",
        size: 0x10000,
        crc32: 0x11C74045,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "astyan6.bin",
        size: 0x10000,
        crc32: 0xEECD4B16,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static ASTYANAX_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan11.bin",
        size: 0x20000,
        crc32: 0x5593FEC9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan12.bin",
        size: 0x20000,
        crc32: 0xE8B313EC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan13.bin",
        size: 0x20000,
        crc32: 0x5F3496C6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan14.bin",
        size: 0x20000,
        crc32: 0x29A09EC2,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ASTYANAX_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan15.bin",
        size: 0x20000,
        crc32: 0x0D316615,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan16.bin",
        size: 0x20000,
        crc32: 0xBA96E8D9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan17.bin",
        size: 0x20000,
        crc32: 0xBE60BA06,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan18.bin",
        size: 0x20000,
        crc32: 0x3668DA3D,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ASTYANAX_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "astyan19.bin",
    size: 0x20000,
    crc32: 0x98158623,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ASTYANAX_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan20.bin",
        size: 0x20000,
        crc32: 0xC1AD9AA0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan21.bin",
        size: 0x20000,
        crc32: 0x0BF498EE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan22.bin",
        size: 0x20000,
        crc32: 0x5F04D9B1,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan23.bin",
        size: 0x20000,
        crc32: 0x7BD4D1E7,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ASTYANAX_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan9.bin",
        size: 0x20000,
        crc32: 0xA10B3F17,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan10.bin",
        size: 0x20000,
        crc32: 0x4F704E7A,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static ASTYANAX_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan7.bin",
        size: 0x20000,
        crc32: 0x319418CC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan8.bin",
        size: 0x20000,
        crc32: 0x5E5D2A22,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static ASTYANAX_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rd.14m",
    size: 0x200,
    crc32: 0x85B30AC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ASTYANAX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ASTYANAX_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ASTYANAX_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ASTYANAX_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ASTYANAX_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ASTYANAX_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ASTYANAX_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ASTYANAX_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ASTYANAX_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: ASTYANAX_R8_ENTRIES,
    },
];
static ASTYANAX_DESC: RomSetDesc = RomSetDesc {
    shortname: "astyanax",
    parent: None,
    bios: None,
    description: "The Astyanax (EPROM version)",
    year: "1989",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ASTYANAX_REGIONS,
};

static ASTYANAXA_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan2.bin",
        size: 0x20000,
        crc32: 0x1B598DCC,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "astyan1.bin",
        size: 0x20000,
        crc32: 0x1A1AD3CF,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "astyan3.bin",
        size: 0x10000,
        crc32: 0x097B53A6,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "astyan4.bin",
        size: 0x10000,
        crc32: 0x1E1CBDB2,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static ASTYANAXA_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan5.bin",
        size: 0x10000,
        crc32: 0x11C74045,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "astyan6.bin",
        size: 0x10000,
        crc32: 0xEECD4B16,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static ASTYANAXA_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "14.bin",
    size: 0x80000,
    crc32: 0x37388363,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ASTYANAXA_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "18.bin",
    size: 0x80000,
    crc32: 0x76932191,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ASTYANAXA_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "astyan19.bin",
    size: 0x20000,
    crc32: 0x98158623,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ASTYANAXA_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "23.bin",
    size: 0x80000,
    crc32: 0x9BD34A6B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ASTYANAXA_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "10.bin",
    size: 0x40000,
    crc32: 0xD888AB84,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ASTYANAXA_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "8.bin",
    size: 0x40000,
    crc32: 0x8D060FE9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ASTYANAXA_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rd.14m",
    size: 0x200,
    crc32: 0x85B30AC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ASTYANAXA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ASTYANAXA_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ASTYANAXA_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ASTYANAXA_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ASTYANAXA_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ASTYANAXA_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ASTYANAXA_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ASTYANAXA_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ASTYANAXA_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: ASTYANAXA_R8_ENTRIES,
    },
];
static ASTYANAXA_DESC: RomSetDesc = RomSetDesc {
    shortname: "astyanaxa",
    parent: Some("astyanax"),
    bios: None,
    description: "The Astyanax (mask ROM version)",
    year: "1989",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ASTYANAXA_REGIONS,
};

static LORDOFK_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "lokj02.bin",
        size: 0x20000,
        crc32: 0x0D7F9B4A,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lokj01.bin",
        size: 0x20000,
        crc32: 0xBED3CB93,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lokj03.bin",
        size: 0x20000,
        crc32: 0xD8702C91,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lokj04.bin",
        size: 0x20000,
        crc32: 0xECCBF8C9,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static LORDOFK_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan5.bin",
        size: 0x10000,
        crc32: 0x11C74045,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "astyan6.bin",
        size: 0x10000,
        crc32: 0xEECD4B16,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static LORDOFK_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan11.bin",
        size: 0x20000,
        crc32: 0x5593FEC9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan12.bin",
        size: 0x20000,
        crc32: 0xE8B313EC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan13.bin",
        size: 0x20000,
        crc32: 0x5F3496C6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan14.bin",
        size: 0x20000,
        crc32: 0x29A09EC2,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static LORDOFK_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan15.bin",
        size: 0x20000,
        crc32: 0x0D316615,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan16.bin",
        size: 0x20000,
        crc32: 0xBA96E8D9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan17.bin",
        size: 0x20000,
        crc32: 0xBE60BA06,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan18.bin",
        size: 0x20000,
        crc32: 0x3668DA3D,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static LORDOFK_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "astyan19.bin",
    size: 0x20000,
    crc32: 0x98158623,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static LORDOFK_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan20.bin",
        size: 0x20000,
        crc32: 0xC1AD9AA0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan21.bin",
        size: 0x20000,
        crc32: 0x0BF498EE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan22.bin",
        size: 0x20000,
        crc32: 0x5F04D9B1,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan23.bin",
        size: 0x20000,
        crc32: 0x7BD4D1E7,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static LORDOFK_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan9.bin",
        size: 0x20000,
        crc32: 0xA10B3F17,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan10.bin",
        size: 0x20000,
        crc32: 0x4F704E7A,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static LORDOFK_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astyan7.bin",
        size: 0x20000,
        crc32: 0x319418CC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astyan8.bin",
        size: 0x20000,
        crc32: 0x5E5D2A22,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static LORDOFK_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rd.14m",
    size: 0x200,
    crc32: 0x85B30AC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static LORDOFK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LORDOFK_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: LORDOFK_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LORDOFK_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LORDOFK_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: LORDOFK_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LORDOFK_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: LORDOFK_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: LORDOFK_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: LORDOFK_R8_ENTRIES,
    },
];
static LORDOFK_DESC: RomSetDesc = RomSetDesc {
    shortname: "lordofk",
    parent: Some("astyanax"),
    bios: None,
    description: "The Lord of King (Japan)",
    year: "1989",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LORDOFK_REGIONS,
};

static LORDOFKB_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maincpu.12",
        size: 0x10000,
        crc32: 0xF618B0E4,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "maincpu.a12",
        size: 0x10000,
        crc32: 0x36E4DE06,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "maincpu.13",
        size: 0x10000,
        crc32: 0xC0E1076F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "maincpu.a13",
        size: 0x10000,
        crc32: 0xB8CD3151,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "maincpu.f",
        size: 0x10000,
        crc32: 0x097B53A6,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "maincpu.e",
        size: 0x10000,
        crc32: 0x1E1CBDB2,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static LORDOFKB_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "soundcpu1",
        size: 0x10000,
        crc32: 0x11C74045,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "soundcpu0",
        size: 0x10000,
        crc32: 0xEECD4B16,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static LORDOFKB_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gfxc2.a20",
        size: 0x10000,
        crc32: 0xE8BE2851,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxc3.a21",
        size: 0x10000,
        crc32: 0xB7B80980,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxc1.a19",
        size: 0x10000,
        crc32: 0xB3363955,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxc4.bin",
        size: 0x10000,
        crc32: 0x805AC7A9,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxc5.a22",
        size: 0x10000,
        crc32: 0x4BB43E5E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxc6.lower",
        size: 0x10000,
        crc32: 0x3A412A0F,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxc6.upper",
        size: 0x10000,
        crc32: 0x92A5171E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static LORDOFKB_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gfxb6.a14",
        size: 0x10000,
        crc32: 0x52D29B73,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxb7.a15",
        size: 0x10000,
        crc32: 0x0B48E8E5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxb2.bin",
        size: 0x10000,
        crc32: 0xAF3AA84D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxb3.bin",
        size: 0x10000,
        crc32: 0x76DC6632,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxb9.a17",
        size: 0x10000,
        crc32: 0x07C27836,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxb8.a16",
        size: 0x10000,
        crc32: 0xE2C40977,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxb4.bin",
        size: 0x10000,
        crc32: 0xCDF45985,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxb5.bin",
        size: 0x10000,
        crc32: 0xD609E379,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static LORDOFKB_R4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "lower.18",
        size: 0x10000,
        crc32: 0x1C5DF501,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "upper.18",
        size: 0x10000,
        crc32: 0xC0943FFE,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static LORDOFKB_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gfxa2.bin",
        size: 0x10000,
        crc32: 0x8C82E91F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxa3.bin",
        size: 0x10000,
        crc32: 0x82183CB3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxa5.bin",
        size: 0x10000,
        crc32: 0xE747928B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxa6.bin",
        size: 0x10000,
        crc32: 0x5EA64444,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxa1.bin",
        size: 0x10000,
        crc32: 0x6B1572B4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxa4.bin",
        size: 0x10000,
        crc32: 0x88B5D7F8,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxa8.bin",
        size: 0x10000,
        crc32: 0x210EB169,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfxa9.bin",
        size: 0x10000,
        crc32: 0xF6D91D5B,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static LORDOFKB_R6_ENTRIES: &[RomEntry] = &[];
static LORDOFKB_R7_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "oki1", size: 0x10000, crc32: 0x6F18A8C9, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "oki2",
        size: 0x10000,
        crc32: 0x5A5BF82E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "oki3",
        size: 0x10000,
        crc32: 0x7A818ADA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "oki4",
        size: 0x10000,
        crc32: 0xF8F0A2DB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static LORDOFKB_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rd.bpr",
    size: 0x200,
    crc32: 0x85B30AC4,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static LORDOFKB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LORDOFKB_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: LORDOFKB_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LORDOFKB_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LORDOFKB_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: LORDOFKB_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LORDOFKB_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: LORDOFKB_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: LORDOFKB_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: LORDOFKB_R8_ENTRIES,
    },
];
static LORDOFKB_DESC: RomSetDesc = RomSetDesc {
    shortname: "lordofkb",
    parent: Some("astyanax"),
    bios: None,
    description: "The Lord of King (bootleg, not protected)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LORDOFKB_REGIONS,
};

static LORDOFKBP_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "load.d18",
        size: 0x10000,
        crc32: 0x36E4DE06,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "load.b18",
        size: 0x10000,
        crc32: 0xC0E1076F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "load.d17",
        size: 0x10000,
        crc32: 0xB8CD3151,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "load.dc",
        size: 0x10000,
        crc32: 0xCBB9728D,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "load.a10",
        size: 0x10000,
        crc32: 0x097B53A6,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "load.a15",
        size: 0x10000,
        crc32: 0x1E1CBDB2,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static LORDOFKBP_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "load.h15",
        size: 0x10000,
        crc32: 0x11C74045,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "load.i15",
        size: 0x10000,
        crc32: 0xEECD4B16,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static LORDOFKBP_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "68705r3p.dc",
    size: 0x1000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP,
}];
static LORDOFKBP_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "load.m17",
        size: 0x10000,
        crc32: 0xE8BE2851,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.m16",
        size: 0x10000,
        crc32: 0xB7B80980,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.m18",
        size: 0x10000,
        crc32: 0xB3363955,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.m14",
        size: 0x10000,
        crc32: 0x805AC7A9,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.m13",
        size: 0x10000,
        crc32: 0x4BB43E5E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.m11b",
        size: 0x10000,
        crc32: 0x3A412A0F,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.m11t",
        size: 0x10000,
        crc32: 0x92A5171E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static LORDOFKBP_R4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "load.b3",
        size: 0x10000,
        crc32: 0x52D29B73,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.b2",
        size: 0x10000,
        crc32: 0x0B48E8E5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.a8",
        size: 0x10000,
        crc32: 0xAF3AA84D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.a6",
        size: 0x10000,
        crc32: 0x76DC6632,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.d2",
        size: 0x10000,
        crc32: 0x07C27836,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.d3",
        size: 0x10000,
        crc32: 0xE2C40977,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.a4",
        size: 0x10000,
        crc32: 0xCDF45985,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static LORDOFKBP_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "load.g3b",
        size: 0x10000,
        crc32: 0x1C5DF501,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.g3t",
        size: 0x10000,
        crc32: 0xC0943FFE,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static LORDOFKBP_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "load.g2",
        size: 0x10000,
        crc32: 0x8C82E91F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.g1",
        size: 0x10000,
        crc32: 0x82183CB3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.h2",
        size: 0x10000,
        crc32: 0xE747928B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.h1",
        size: 0x10000,
        crc32: 0x5EA64444,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.g3",
        size: 0x10000,
        crc32: 0x6B1572B4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.h3",
        size: 0x10000,
        crc32: 0x88B5D7F8,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.i2",
        size: 0x10000,
        crc32: 0x210EB169,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.i1",
        size: 0x10000,
        crc32: 0xF6D91D5B,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static LORDOFKBP_R7_ENTRIES: &[RomEntry] = &[];
static LORDOFKBP_R8_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "load.h17",
        size: 0x10000,
        crc32: 0x6F18A8C9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.i17",
        size: 0x10000,
        crc32: 0x5A5BF82E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.j17",
        size: 0x10000,
        crc32: 0x7A818ADA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "load.k17",
        size: 0x10000,
        crc32: 0xF8F0A2DB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static LORDOFKBP_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rd.bpr",
    size: 0x200,
    crc32: 0x85B30AC4,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static LORDOFKBP_R10_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pal16l8acn.i7",
        size: 0x104,
        crc32: 0x4E9118F6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pal16l8acn.j7",
        size: 0x104,
        crc32: 0x4E9118F6,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static LORDOFKBP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LORDOFKBP_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: LORDOFKBP_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: LORDOFKBP_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LORDOFKBP_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: LORDOFKBP_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: LORDOFKBP_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LORDOFKBP_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: LORDOFKBP_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: LORDOFKBP_R8_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: LORDOFKBP_R9_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x400,
        fill_byte: 0x00,
        entries: LORDOFKBP_R10_ENTRIES,
    },
];
static LORDOFKBP_DESC: RomSetDesc = RomSetDesc {
    shortname: "lordofkbp",
    parent: Some("astyanax"),
    bios: None,
    description: "The Lord of King (bootleg, protected)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LORDOFKBP_REGIONS,
};

static HACHOO_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho02.rom",
        size: 0x20000,
        crc32: 0x49489C27,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hacho01.rom",
        size: 0x20000,
        crc32: 0x97FC9515,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static HACHOO_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho05.rom",
        size: 0x10000,
        crc32: 0x6271F74F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hacho06.rom",
        size: 0x10000,
        crc32: 0xDB9E743C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static HACHOO_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hacho14.rom",
    size: 0x80000,
    crc32: 0x10188483,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HACHOO_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho15.rom",
        size: 0x20000,
        crc32: 0xE559347E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho16.rom",
        size: 0x20000,
        crc32: 0x105FD8B5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho17.rom",
        size: 0x20000,
        crc32: 0x77F46174,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho18.rom",
        size: 0x20000,
        crc32: 0x0BE21111,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static HACHOO_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hacho19.rom",
    size: 0x20000,
    crc32: 0x33BC9DE3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HACHOO_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho20.rom",
        size: 0x20000,
        crc32: 0x2AE2011E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho21.rom",
        size: 0x20000,
        crc32: 0x6DCFB8D5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho22.rom",
        size: 0x20000,
        crc32: 0xCCABF0E0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho23.rom",
        size: 0x20000,
        crc32: 0xFF5F77AA,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static HACHOO_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho09.rom",
        size: 0x20000,
        crc32: 0xE9F35C90,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho10.rom",
        size: 0x20000,
        crc32: 0x1AEAA188,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static HACHOO_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho07.rom",
        size: 0x20000,
        crc32: 0x06E6CA7F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho08.rom",
        size: 0x20000,
        crc32: 0x888A6DF1,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static HACHOO_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ht.14m",
    size: 0x200,
    crc32: 0x85302B15,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HACHOO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HACHOO_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: HACHOO_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HACHOO_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HACHOO_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: HACHOO_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HACHOO_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: HACHOO_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: HACHOO_R7_ENTRIES,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: HACHOO_R8_ENTRIES },
];
static HACHOO_DESC: RomSetDesc = RomSetDesc {
    shortname: "hachoo",
    parent: None,
    bios: None,
    description: "Hachoo! (World, set 1)",
    year: "1989",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HACHOO_REGIONS,
};

static HACHOOA_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom-2",
        size: 0x20000,
        crc32: 0x3EA2F1CD,
        offset: 0x0,
        flags: RomFlags::SKIP_1.with(RomFlags::BAD_DUMP),
    },
    RomEntry {
        name: "rom-1",
        size: 0x20000,
        crc32: 0x3CDFFA03,
        offset: 0x1,
        flags: RomFlags::SKIP_1.with(RomFlags::BAD_DUMP),
    },
];
static HACHOOA_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho05.rom",
        size: 0x10000,
        crc32: 0x6271F74F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hacho06.rom",
        size: 0x10000,
        crc32: 0xDB9E743C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static HACHOOA_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hacho14.rom",
    size: 0x80000,
    crc32: 0x10188483,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HACHOOA_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho15.rom",
        size: 0x20000,
        crc32: 0xE559347E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho16.rom",
        size: 0x20000,
        crc32: 0x105FD8B5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho17.rom",
        size: 0x20000,
        crc32: 0x77F46174,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho18.rom",
        size: 0x20000,
        crc32: 0x0BE21111,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static HACHOOA_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hacho19.rom",
    size: 0x20000,
    crc32: 0x33BC9DE3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HACHOOA_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho20.rom",
        size: 0x20000,
        crc32: 0x2AE2011E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho21.rom",
        size: 0x20000,
        crc32: 0x6DCFB8D5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho22.rom",
        size: 0x20000,
        crc32: 0xCCABF0E0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho23.rom",
        size: 0x20000,
        crc32: 0xFF5F77AA,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static HACHOOA_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho09.rom",
        size: 0x20000,
        crc32: 0xE9F35C90,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho10.rom",
        size: 0x20000,
        crc32: 0x1AEAA188,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static HACHOOA_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho07.rom",
        size: 0x20000,
        crc32: 0x06E6CA7F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho08.rom",
        size: 0x20000,
        crc32: 0x888A6DF1,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static HACHOOA_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ht.14m",
    size: 0x200,
    crc32: 0x85302B15,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HACHOOA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HACHOOA_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: HACHOOA_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HACHOOA_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HACHOOA_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: HACHOOA_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HACHOOA_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: HACHOOA_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: HACHOOA_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: HACHOOA_R8_ENTRIES,
    },
];
static HACHOOA_DESC: RomSetDesc = RomSetDesc {
    shortname: "hachooa",
    parent: Some("hachoo"),
    bios: None,
    description: "Hachoo! (World, set 2)",
    year: "1989",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HACHOOA_REGIONS,
};

static HACHOOJ_R0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "02", size: 0x20000, crc32: 0xDF5FE8F8, offset: 0x0, flags: RomFlags::SKIP_1 },
    RomEntry { name: "01", size: 0x20000, crc32: 0xADC13EB9, offset: 0x1, flags: RomFlags::SKIP_1 },
];
static HACHOOJ_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho05.rom",
        size: 0x10000,
        crc32: 0x6271F74F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hacho06.rom",
        size: 0x10000,
        crc32: 0xDB9E743C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static HACHOOJ_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hacho14.rom",
    size: 0x80000,
    crc32: 0x10188483,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HACHOOJ_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho15.rom",
        size: 0x20000,
        crc32: 0xE559347E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho16.rom",
        size: 0x20000,
        crc32: 0x105FD8B5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho17.rom",
        size: 0x20000,
        crc32: 0x77F46174,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho18.rom",
        size: 0x20000,
        crc32: 0x0BE21111,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static HACHOOJ_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hacho19.rom",
    size: 0x20000,
    crc32: 0x33BC9DE3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HACHOOJ_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho20.rom",
        size: 0x20000,
        crc32: 0x2AE2011E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho21.rom",
        size: 0x20000,
        crc32: 0x6DCFB8D5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho22.rom",
        size: 0x20000,
        crc32: 0xCCABF0E0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho23.rom",
        size: 0x20000,
        crc32: 0xFF5F77AA,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static HACHOOJ_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho09.rom",
        size: 0x20000,
        crc32: 0xE9F35C90,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho10.rom",
        size: 0x20000,
        crc32: 0x1AEAA188,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static HACHOOJ_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hacho07.rom",
        size: 0x20000,
        crc32: 0x06E6CA7F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hacho08.rom",
        size: 0x20000,
        crc32: 0x888A6DF1,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static HACHOOJ_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ht.14m",
    size: 0x200,
    crc32: 0x85302B15,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HACHOOJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HACHOOJ_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: HACHOOJ_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HACHOOJ_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HACHOOJ_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: HACHOOJ_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HACHOOJ_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: HACHOOJ_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: HACHOOJ_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: HACHOOJ_R8_ENTRIES,
    },
];
static HACHOOJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "hachooj",
    parent: Some("hachoo"),
    bios: None,
    description: "Hachoo! (Japan)",
    year: "1989",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HACHOOJ_REGIONS,
};

static JITSUPRO_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jp_2.bin",
        size: 0x20000,
        crc32: 0x5D842FF2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jp_1.bin",
        size: 0x20000,
        crc32: 0x0056EDEC,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static JITSUPRO_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jp_5.bin",
        size: 0x10000,
        crc32: 0x84454E9E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jp_6.bin",
        size: 0x10000,
        crc32: 0x1FA9B75B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static JITSUPRO_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jp_14.bin",
    size: 0x80000,
    crc32: 0xDB112ABF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static JITSUPRO_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jp_18.bin",
    size: 0x80000,
    crc32: 0x3ED855E3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static JITSUPRO_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jp_19.bin",
    size: 0x20000,
    crc32: 0xFF59111F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static JITSUPRO_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jp_23.bin",
    size: 0x80000,
    crc32: 0x275F48BD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static JITSUPRO_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jp_10.bin",
    size: 0x40000,
    crc32: 0x178E43C0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static JITSUPRO_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jp_8.bin",
    size: 0x40000,
    crc32: 0xECA67632,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static JITSUPRO_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bs.14m",
    size: 0x200,
    crc32: 0x85B30AC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static JITSUPRO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: JITSUPRO_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: JITSUPRO_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: JITSUPRO_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: JITSUPRO_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: JITSUPRO_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: JITSUPRO_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: JITSUPRO_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: JITSUPRO_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: JITSUPRO_R8_ENTRIES,
    },
];
static JITSUPRO_DESC: RomSetDesc = RomSetDesc {
    shortname: "jitsupro",
    parent: None,
    bios: None,
    description: "Jitsuryoku!! Pro Yakyuu (Japan)",
    year: "1989",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: JITSUPRO_REGIONS,
};

static PLUSALPH_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pa-rom2.bin",
        size: 0x20000,
        crc32: 0x33244799,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pa-rom1.bin",
        size: 0x20000,
        crc32: 0xA32FDCAE,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pa-rom3.bin",
        size: 0x10000,
        crc32: 0x1B739835,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pa-rom4.bin",
        size: 0x10000,
        crc32: 0xFF760E80,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static PLUSALPH_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pa-rom5.bin",
        size: 0x10000,
        crc32: 0xDDC2739B,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pa-rom6.bin",
        size: 0x10000,
        crc32: 0xF6F8A167,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static PLUSALPH_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pa-rom11.bin",
        size: 0x20000,
        crc32: 0xEB709AE7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa-rom12.bin",
        size: 0x20000,
        crc32: 0xCACBC350,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa-rom13.bin",
        size: 0x20000,
        crc32: 0xFAD093DD,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa-rom14.bin",
        size: 0x20000,
        crc32: 0xD3676CD1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static PLUSALPH_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pa-rom15.bin",
        size: 0x20000,
        crc32: 0x8787735B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa-rom16.bin",
        size: 0x20000,
        crc32: 0xA06B813B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa-rom17.bin",
        size: 0x20000,
        crc32: 0xC6B38A4B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static PLUSALPH_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pa-rom19.bin",
    size: 0x10000,
    crc32: 0x39EF193C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PLUSALPH_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pa-rom20.bin",
        size: 0x20000,
        crc32: 0x86C557A8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa-rom21.bin",
        size: 0x20000,
        crc32: 0x81140A88,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa-rom22.bin",
        size: 0x20000,
        crc32: 0x97E39886,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa-rom23.bin",
        size: 0x20000,
        crc32: 0x0383FB65,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static PLUSALPH_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pa-rom9.bin",
        size: 0x20000,
        crc32: 0x065364BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa-rom10.bin",
        size: 0x20000,
        crc32: 0x395DF3B2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static PLUSALPH_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pa-rom7.bin",
        size: 0x20000,
        crc32: 0x9F5D800E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa-rom8.bin",
        size: 0x20000,
        crc32: 0xAE007750,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static PLUSALPH_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.14m",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PLUSALPH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PLUSALPH_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: PLUSALPH_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PLUSALPH_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PLUSALPH_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: PLUSALPH_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PLUSALPH_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: PLUSALPH_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: PLUSALPH_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PLUSALPH_R8_ENTRIES,
    },
];
static PLUSALPH_DESC: RomSetDesc = RomSetDesc {
    shortname: "plusalph",
    parent: None,
    bios: None,
    description: "Plus Alpha",
    year: "1989",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PLUSALPH_REGIONS,
};

static STDRAGON_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jsd-02.bin",
        size: 0x20000,
        crc32: 0xCC29AB19,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jsd-01.bin",
        size: 0x20000,
        crc32: 0x67429A57,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static STDRAGON_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jsd-05.bin",
        size: 0x10000,
        crc32: 0x8C04FEAA,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jsd-06.bin",
        size: 0x10000,
        crc32: 0x0BB62F3A,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static STDRAGON_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jsd-11.bin",
        size: 0x20000,
        crc32: 0x2783B7B1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-12.bin",
        size: 0x20000,
        crc32: 0x89466AB7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-13.bin",
        size: 0x20000,
        crc32: 0x9896AE82,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-14.bin",
        size: 0x20000,
        crc32: 0x7E8DA371,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static STDRAGON_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jsd-15.bin",
        size: 0x20000,
        crc32: 0xE296BF59,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-16.bin",
        size: 0x20000,
        crc32: 0xD8919C06,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-17.bin",
        size: 0x20000,
        crc32: 0x4F7AD563,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-18.bin",
        size: 0x20000,
        crc32: 0x1F4DA822,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static STDRAGON_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jsd-19.bin",
    size: 0x10000,
    crc32: 0x25CE807D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STDRAGON_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jsd-20.bin",
        size: 0x20000,
        crc32: 0x2C6E93BB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-21.bin",
        size: 0x20000,
        crc32: 0x864BCC61,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-22.bin",
        size: 0x20000,
        crc32: 0x44FE2547,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-23.bin",
        size: 0x20000,
        crc32: 0x6B010E1A,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static STDRAGON_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jsd-09.bin",
        size: 0x20000,
        crc32: 0xE366BC5A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-10.bin",
        size: 0x20000,
        crc32: 0x4A8F4FE6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static STDRAGON_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jsd-07.bin",
        size: 0x20000,
        crc32: 0x6A48E979,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-08.bin",
        size: 0x20000,
        crc32: 0x40704962,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static STDRAGON_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.14m",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STDRAGON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STDRAGON_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: STDRAGON_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STDRAGON_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STDRAGON_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: STDRAGON_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STDRAGON_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: STDRAGON_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: STDRAGON_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: STDRAGON_R8_ENTRIES,
    },
];
static STDRAGON_DESC: RomSetDesc = RomSetDesc {
    shortname: "stdragon",
    parent: None,
    bios: None,
    description: "Saint Dragon (set 1)",
    year: "1989",
    manufacturer: "Jaleco / NMK",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STDRAGON_REGIONS,
};

static STDRAGONA_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jsda-02.bin",
        size: 0x20000,
        crc32: 0xD65D4154,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jsda-01.bin",
        size: 0x20000,
        crc32: 0xC40C8EE1,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static STDRAGONA_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jsd-05.bin",
        size: 0x10000,
        crc32: 0x8C04FEAA,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jsd-06.bin",
        size: 0x10000,
        crc32: 0x0BB62F3A,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static STDRAGONA_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e71-14.bin",
    size: 0x80000,
    crc32: 0x8E26FF92,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STDRAGONA_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e72-18.bin",
    size: 0x80000,
    crc32: 0x0B234711,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STDRAGONA_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jsd-19.bin",
    size: 0x10000,
    crc32: 0x25CE807D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STDRAGONA_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e73-23.bin",
    size: 0x80000,
    crc32: 0x00CA3E04,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STDRAGONA_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jsd-09.bin",
        size: 0x20000,
        crc32: 0xE366BC5A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-10.bin",
        size: 0x20000,
        crc32: 0x4A8F4FE6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static STDRAGONA_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jsd-07.bin",
        size: 0x20000,
        crc32: 0x6A48E979,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jsd-08.bin",
        size: 0x20000,
        crc32: 0x40704962,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static STDRAGONA_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.14m",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STDRAGONA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STDRAGONA_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: STDRAGONA_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STDRAGONA_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STDRAGONA_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: STDRAGONA_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STDRAGONA_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: STDRAGONA_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: STDRAGONA_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: STDRAGONA_R8_ENTRIES,
    },
];
static STDRAGONA_DESC: RomSetDesc = RomSetDesc {
    shortname: "stdragona",
    parent: Some("stdragon"),
    bios: None,
    description: "Saint Dragon (set 2)",
    year: "1989",
    manufacturer: "Jaleco / NMK",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STDRAGONA_REGIONS,
};

static STDRAGONB_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-4.bin",
        size: 0x10000,
        crc32: 0xC58FE5C2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a-2.bin",
        size: 0x10000,
        crc32: 0x46A7CDBB,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a-3.bin",
        size: 0x10000,
        crc32: 0xF6A268C4,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a-1.bin",
        size: 0x10000,
        crc32: 0x0FB439BD,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];
static STDRAGONB_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b-20.bin",
        size: 0x10000,
        crc32: 0x8C04FEAA,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "b-19.bin",
        size: 0x10000,
        crc32: 0x0BB62F3A,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static STDRAGONB_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-15.bin",
        size: 0x10000,
        crc32: 0x42F7D2CD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-16.bin",
        size: 0x10000,
        crc32: 0x4F519A97,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-14.bin",
        size: 0x10000,
        crc32: 0xD8BA8D4C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-18.bin",
        size: 0x10000,
        crc32: 0x5E35F269,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-19.bin",
        size: 0x10000,
        crc32: 0xB818DB20,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-17.bin",
        size: 0x10000,
        crc32: 0x0F6094F9,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-20.bin",
        size: 0x10000,
        crc32: 0xE8849B15,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static STDRAGONB_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-9.bin",
        size: 0x10000,
        crc32: 0x135C2E0E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-10.bin",
        size: 0x10000,
        crc32: 0x19CEC47A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-5.bin",
        size: 0x10000,
        crc32: 0xDA4CA7BF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-6.bin",
        size: 0x10000,
        crc32: 0x9D9B6470,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-12.bin",
        size: 0x10000,
        crc32: 0x22382B5F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-11.bin",
        size: 0x10000,
        crc32: 0x26C2494D,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-7.bin",
        size: 0x10000,
        crc32: 0xCEE3A6F7,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-8.bin",
        size: 0x10000,
        crc32: 0x883B99BB,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static STDRAGONB_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "a-13.bin",
    size: 0x8000,
    crc32: 0x9E487AA1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STDRAGONB_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-22.bin",
        size: 0x10000,
        crc32: 0xC7EE6D89,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-23.bin",
        size: 0x10000,
        crc32: 0x79552709,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-25.bin",
        size: 0x10000,
        crc32: 0xD8926711,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-26.bin",
        size: 0x10000,
        crc32: 0x41D76447,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-21.bin",
        size: 0x10000,
        crc32: 0x5AF84BD5,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-24.bin",
        size: 0x10000,
        crc32: 0x09AE3173,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-27.bin",
        size: 0x10000,
        crc32: 0xC9049E98,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-28.bin",
        size: 0x10000,
        crc32: 0xB4D12106,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static STDRAGONB_R6_ENTRIES: &[RomEntry] = &[];
static STDRAGONB_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-29.bin",
        size: 0x10000,
        crc32: 0x0049AA65,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-30.bin",
        size: 0x10000,
        crc32: 0x05BCE2C7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-17.bin",
        size: 0x10000,
        crc32: 0x3E4E34D3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-18.bin",
        size: 0x10000,
        crc32: 0x738A6643,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static STDRAGONB_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.14m",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STDRAGONB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STDRAGONB_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: STDRAGONB_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STDRAGONB_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STDRAGONB_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: STDRAGONB_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: STDRAGONB_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: STDRAGONB_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: STDRAGONB_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: STDRAGONB_R8_ENTRIES,
    },
];
static STDRAGONB_DESC: RomSetDesc = RomSetDesc {
    shortname: "stdragonb",
    parent: Some("stdragon"),
    bios: None,
    description: "Saint Dragon (bootleg)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STDRAGONB_REGIONS,
};

static RODLAND_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jaleco_rod_land_2.rom2",
        size: 0x20000,
        crc32: 0xC7E00593,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_rod_land_1.rom1",
        size: 0x20000,
        crc32: 0x2E748CA1,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_rod_land_3.rom3",
        size: 0x10000,
        crc32: 0x62FDF6D7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_rod_land_4.rom4",
        size: 0x10000,
        crc32: 0x44163C86,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static RODLAND_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jaleco_rod_land_5.rom5",
        size: 0x10000,
        crc32: 0xC1617C28,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_rod_land_6.rom6",
        size: 0x10000,
        crc32: 0x663392B2,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static RODLAND_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh534h31.rom14",
    size: 0x80000,
    crc32: 0x8201E1BB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLAND_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh534h32.rom18",
    size: 0x80000,
    crc32: 0xF3B30CA6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLAND_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh2311j0.rom19",
    size: 0x20000,
    crc32: 0x124D7E8F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLAND_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh534h33.rom23",
    size: 0x80000,
    crc32: 0x936DB174,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLAND_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh5321t5.rom10",
    size: 0x40000,
    crc32: 0xE1D1CD99,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLAND_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "s202000dr.rom8",
    size: 0x40000,
    crc32: 0x8A49D3A7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLAND_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ps89013a.14m",
    size: 0x200,
    crc32: 0x8914E72D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLAND_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLAND_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RODLAND_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLAND_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLAND_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RODLAND_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLAND_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: RODLAND_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: RODLAND_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: RODLAND_R8_ENTRIES,
    },
];
static RODLAND_DESC: RomSetDesc = RomSetDesc {
    shortname: "rodland",
    parent: None,
    bios: None,
    description: "Rod-Land (World, set 1)",
    year: "1990",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RODLAND_REGIONS,
};

static RODLANDA_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jaleco_rod_land_2.rom2",
        size: 0x20000,
        crc32: 0x797AD124,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_rod_land_1.rom1",
        size: 0x20000,
        crc32: 0x030B116F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_rod_land_3.rom3",
        size: 0x10000,
        crc32: 0x62FDF6D7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_rod_land_4.rom4",
        size: 0x10000,
        crc32: 0x44163C86,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static RODLANDA_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jaleco_rod_land_5.rom5",
        size: 0x10000,
        crc32: 0xC1617C28,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_rod_land_6.rom6",
        size: 0x10000,
        crc32: 0x663392B2,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static RODLANDA_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh534h31.rom14",
    size: 0x80000,
    crc32: 0x8201E1BB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDA_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh534h32.rom18",
    size: 0x80000,
    crc32: 0xF3B30CA6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDA_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh2311j0.rom19",
    size: 0x20000,
    crc32: 0x124D7E8F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDA_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh534h33.rom23",
    size: 0x80000,
    crc32: 0x936DB174,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDA_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh5321t5.rom10",
    size: 0x40000,
    crc32: 0xE1D1CD99,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDA_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "s202000dr.rom8",
    size: 0x40000,
    crc32: 0x8A49D3A7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDA_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ps89013a.14m",
    size: 0x200,
    crc32: 0x8914E72D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDA_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RODLANDA_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDA_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDA_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RODLANDA_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDA_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: RODLANDA_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: RODLANDA_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: RODLANDA_R8_ENTRIES,
    },
];
static RODLANDA_DESC: RomSetDesc = RomSetDesc {
    shortname: "rodlanda",
    parent: Some("rodland"),
    bios: None,
    description: "Rod-Land (World, set 2)",
    year: "1990",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RODLANDA_REGIONS,
};

static RODLANDJ_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jaleco_rod_land_2.rom2",
        size: 0x20000,
        crc32: 0xB1D2047E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_rod_land_1.rom1",
        size: 0x20000,
        crc32: 0x3C47C2A3,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_rod_land_3.rom3",
        size: 0x10000,
        crc32: 0xC5B1075F,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_rod_land_4.rom4",
        size: 0x10000,
        crc32: 0x9EC61048,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static RODLANDJ_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jaleco_rod_land_5.rom5",
        size: 0x10000,
        crc32: 0xC1617C28,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_rod_land_6.rom6",
        size: 0x10000,
        crc32: 0x663392B2,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static RODLANDJ_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh534h31.rom14",
    size: 0x80000,
    crc32: 0x8201E1BB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJ_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh534h32.rom18",
    size: 0x80000,
    crc32: 0xF3B30CA6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJ_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh2311j0.rom19",
    size: 0x20000,
    crc32: 0x124D7E8F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJ_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh534h33.rom23",
    size: 0x80000,
    crc32: 0x936DB174,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJ_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh5321t5.rom10",
    size: 0x40000,
    crc32: 0xE1D1CD99,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJ_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "s202000dr.rom8",
    size: 0x40000,
    crc32: 0x8A49D3A7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJ_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ps89013a.14m",
    size: 0x200,
    crc32: 0x8914E72D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDJ_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RODLANDJ_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDJ_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDJ_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RODLANDJ_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDJ_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: RODLANDJ_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: RODLANDJ_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: RODLANDJ_R8_ENTRIES,
    },
];
static RODLANDJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "rodlandj",
    parent: Some("rodland"),
    bios: None,
    description: "Rod-Land (Japan)",
    year: "1990",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RODLANDJ_REGIONS,
};

static RITTAM_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2.rom2",
        size: 0x20000,
        crc32: 0x93085AF2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "r+t_1.rom1",
        size: 0x20000,
        crc32: 0x20446C34,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static RITTAM_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jaleco_5.rom5",
        size: 0x10000,
        crc32: 0xEA6600EC,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jaleco_6.rom6",
        size: 0x10000,
        crc32: 0x51C3C0BC,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static RITTAM_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "11.rom11",
        size: 0x20000,
        crc32: 0xAD2BF897,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.rom12",
        size: 0x20000,
        crc32: 0xD0224ED6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.rom13",
        size: 0x20000,
        crc32: 0xB1D5D423,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.rom14",
        size: 0x20000,
        crc32: 0x20F8C361,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static RITTAM_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "15.rom15",
        size: 0x20000,
        crc32: 0x90BC97AC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.rom16",
        size: 0x20000,
        crc32: 0xE38750AA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "18.rom18",
        size: 0x20000,
        crc32: 0x57CCF24F,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static RITTAM_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "19.rom19",
    size: 0x20000,
    crc32: 0x6DAA1081,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RITTAM_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "r+t_20.rom20",
        size: 0x20000,
        crc32: 0x23BC2B0B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "21.rom21",
        size: 0x20000,
        crc32: 0x9D2B0EC4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.rom22",
        size: 0x20000,
        crc32: 0xBBA2E2CF,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "23.rom23",
        size: 0x20000,
        crc32: 0x05536A18,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static RITTAM_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jaleco_9.rom9",
        size: 0x20000,
        crc32: 0x065364BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jaleco_10.rom10",
        size: 0x20000,
        crc32: 0x395DF3B2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static RITTAM_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jaleco_7.rom7",
        size: 0x20000,
        crc32: 0x76FD879F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jaleco_8.rom8",
        size: 0x20000,
        crc32: 0xA771AB00,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static RITTAM_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ps89013a.14m",
    size: 0x200,
    crc32: 0x8914E72D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RITTAM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RITTAM_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RITTAM_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RITTAM_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RITTAM_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RITTAM_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RITTAM_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: RITTAM_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: RITTAM_R7_ENTRIES,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: RITTAM_R8_ENTRIES },
];
static RITTAM_DESC: RomSetDesc = RomSetDesc {
    shortname: "rittam",
    parent: Some("rodland"),
    bios: None,
    description: "R&T (Rod-Land prototype)",
    year: "1990",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RITTAM_REGIONS,
};

static RODLANDJB_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rl19.bin",
        size: 0x10000,
        crc32: 0x028DE21F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rl17.bin",
        size: 0x10000,
        crc32: 0x9C720046,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rl20.bin",
        size: 0x10000,
        crc32: 0x3F536D07,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rl18.bin",
        size: 0x10000,
        crc32: 0x5AA61717,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rl_3.bin",
        size: 0x10000,
        crc32: 0xC5B1075F,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rl_4.bin",
        size: 0x10000,
        crc32: 0x9EC61048,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static RODLANDJB_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rl02.bin",
        size: 0x10000,
        crc32: 0xD26EAE8F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rl01.bin",
        size: 0x10000,
        crc32: 0x04CF24BC,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static RODLANDJB_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh534h31.rom14",
    size: 0x80000,
    crc32: 0x8201E1BB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJB_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh534h32.rom18",
    size: 0x80000,
    crc32: 0xF3B30CA6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJB_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh2311j0.rom19",
    size: 0x20000,
    crc32: 0x124D7E8F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJB_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh534h33.rom23",
    size: 0x80000,
    crc32: 0x936DB174,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJB_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "lh5321t5.rom10",
    size: 0x40000,
    crc32: 0xE1D1CD99,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJB_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "s202000dr.rom8",
    size: 0x40000,
    crc32: 0x8A49D3A7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJB_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ps89013a.14m",
    size: 0x200,
    crc32: 0x8914E72D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDJB_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RODLANDJB_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDJB_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDJB_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RODLANDJB_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDJB_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: RODLANDJB_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: RODLANDJB_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: RODLANDJB_R8_ENTRIES,
    },
];
static RODLANDJB_DESC: RomSetDesc = RomSetDesc {
    shortname: "rodlandjb",
    parent: Some("rodland"),
    bios: None,
    description: "Rod-Land (Japan bootleg with unencrypted program)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RODLANDJB_REGIONS,
};

static RODLANDJB2_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "19.bin",
        size: 0x10000,
        crc32: 0x028DE21F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "17.bin",
        size: 0x10000,
        crc32: 0x9C720046,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "20.bin",
        size: 0x10000,
        crc32: 0x3F536D07,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "18.bin",
        size: 0x10000,
        crc32: 0x5AA61717,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "12.bin",
        size: 0x10000,
        crc32: 0xC5B1075F,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "11.bin",
        size: 0x10000,
        crc32: 0x9EC61048,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static RODLANDJB2_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2.bin",
        size: 0x10000,
        crc32: 0xD26EAE8F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "1.bin",
        size: 0x10000,
        crc32: 0x04CF24BC,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static RODLANDJB2_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "27.bin",
        size: 0x10000,
        crc32: 0x673A5986,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "28.bin",
        size: 0x10000,
        crc32: 0x523A731D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "26.bin",
        size: 0x10000,
        crc32: 0x4D0A5C97,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "29b.bin",
        size: 0x10000,
        crc32: 0x2279CB76,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "30.bin",
        size: 0x10000,
        crc32: 0xB155F39E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "29a.bin",
        size: 0x10000,
        crc32: 0x9FD628F1,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "31a.bin",
        size: 0x10000,
        crc32: 0xA9BC5B84,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "31b.bin",
        size: 0x10000,
        crc32: 0xFB2FAA69,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static RODLANDJB2_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "21.bin",
        size: 0x10000,
        crc32: 0x32FC0BC6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.bin",
        size: 0x10000,
        crc32: 0x0969DAA9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x10000,
        crc32: 0x1203CDF6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.bin",
        size: 0x10000,
        crc32: 0xD53E094B,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "24.bin",
        size: 0x10000,
        crc32: 0xB04343E6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "23.bin",
        size: 0x10000,
        crc32: 0x70AA7E2C,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x10000,
        crc32: 0x38AC846E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.bin",
        size: 0x10000,
        crc32: 0x5E31F0B2,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static RODLANDJB2_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "25.bin",
    size: 0x10000,
    crc32: 0x4CA57CB6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJB2_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "4.bin",
        size: 0x10000,
        crc32: 0xCFCF9F97,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x10000,
        crc32: 0x38C05D15,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x10000,
        crc32: 0xE117CB72,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x10000,
        crc32: 0x2F9B40C3,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x10000,
        crc32: 0xF6A88EFD,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x10000,
        crc32: 0x90A78AF1,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.bin",
        size: 0x10000,
        crc32: 0x427A0908,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x10000,
        crc32: 0x53CC2C11,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static RODLANDJB2_R6_ENTRIES: &[RomEntry] = &[];
static RODLANDJB2_R7_ENTRIES: &[RomEntry] = &[];
static RODLANDJB2_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ps89013a.14m",
    size: 0x200,
    crc32: 0x8914E72D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RODLANDJB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDJB2_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RODLANDJB2_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDJB2_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDJB2_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: RODLANDJB2_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: RODLANDJB2_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: RODLANDJB2_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: RODLANDJB2_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: RODLANDJB2_R8_ENTRIES,
    },
];
static RODLANDJB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "rodlandjb2",
    parent: Some("rodland"),
    bios: None,
    description: "Rod-Land (Japan bootleg with unencrypted program and GFX)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RODLANDJB2_REGIONS,
};

static PHANTASM_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "phntsm02.bin",
        size: 0x20000,
        crc32: 0xD96A3584,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "phntsm01.bin",
        size: 0x20000,
        crc32: 0xA54B4B87,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "phntsm03.bin",
        size: 0x10000,
        crc32: 0x1D96CE20,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "phntsm04.bin",
        size: 0x10000,
        crc32: 0xDC0C4994,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static PHANTASM_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "phntsm05.bin",
        size: 0x10000,
        crc32: 0x3B169B4A,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "phntsm06.bin",
        size: 0x10000,
        crc32: 0xDF2DFB2E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static PHANTASM_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spirit12.rom",
    size: 0x80000,
    crc32: 0x728335D4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PHANTASM_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spirit11.rom",
    size: 0x80000,
    crc32: 0x7896F6B0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PHANTASM_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spirit09.rom",
    size: 0x20000,
    crc32: 0x0C37EDF7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PHANTASM_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spirit10.rom",
    size: 0x80000,
    crc32: 0x2B1180B3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PHANTASM_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spirit14.rom",
    size: 0x40000,
    crc32: 0x13BE9979,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PHANTASM_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spirit13.rom",
    size: 0x40000,
    crc32: 0x05BC04D9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PHANTASM_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ph.14m",
    size: 0x200,
    crc32: 0x8359650A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PHANTASM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PHANTASM_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: PHANTASM_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PHANTASM_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PHANTASM_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: PHANTASM_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PHANTASM_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: PHANTASM_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: PHANTASM_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PHANTASM_R8_ENTRIES,
    },
];
static PHANTASM_DESC: RomSetDesc = RomSetDesc {
    shortname: "phantasm",
    parent: Some("avspirit"),
    bios: None,
    description: "Phantasm (Japan)",
    year: "1990",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PHANTASM_REGIONS,
};

static EDFP_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2.rom2.27c010",
        size: 0x20000,
        crc32: 0x358A6AC3,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "1.rom1.27c010",
        size: 0x20000,
        crc32: 0xF30CFB25,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "4.rom4.27512",
        size: 0x10000,
        crc32: 0x41E1A014,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "3.rom3.27512",
        size: 0x10000,
        crc32: 0xF0357BA2,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
];
static EDFP_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5.rom5.27512",
        size: 0x10000,
        crc32: 0x505D09FF,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6.rom6.27512",
        size: 0x10000,
        crc32: 0x13C14471,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static EDFP_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "11.rom11.27c010",
        size: 0x20000,
        crc32: 0xCFBA8249,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.rom12.27c010",
        size: 0x20000,
        crc32: 0xC2027F34,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.rom13.27c010",
        size: 0x20000,
        crc32: 0xD4B87D60,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.rom14.27c010",
        size: 0x20000,
        crc32: 0x9814FE96,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static EDFP_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "15.rom15.27c010",
        size: 0x20000,
        crc32: 0xA91C027D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.rom16.27c010",
        size: 0x20000,
        crc32: 0x2CAECBC7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.rom17.27c010",
        size: 0x20000,
        crc32: 0x3947EFE8,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "18.rom18.27c010",
        size: 0x20000,
        crc32: 0x2DE832CB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static EDFP_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "19.rom19.27c010",
    size: 0x20000,
    crc32: 0x96E38983,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFP_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "20.rom20.27c010",
        size: 0x20000,
        crc32: 0xE6956A01,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "21.rom21.27c010",
        size: 0x20000,
        crc32: 0x8E19AE9A,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.rom22.27c010",
        size: 0x20000,
        crc32: 0xB5BE39F3,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "23.rom23.27c010",
        size: 0x20000,
        crc32: 0x01304689,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static EDFP_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "9.rom9.27c010",
        size: 0x20000,
        crc32: 0x7182F27C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.rom10.27c010",
        size: 0x20000,
        crc32: 0xF780D92F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static EDFP_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7.rom7.27c010",
        size: 0x20000,
        crc32: 0xB9D79C1E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.rom8.27c010",
        size: 0x20000,
        crc32: 0xFA0D1887,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static EDFP_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rd.14m",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFP_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: EDFP_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFP_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFP_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EDFP_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFP_R5_ENTRIES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: EDFP_R6_ENTRIES },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: EDFP_R7_ENTRIES },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: EDFP_R8_ENTRIES },
];
static EDFP_DESC: RomSetDesc = RomSetDesc {
    shortname: "edfp",
    parent: Some("edf"),
    bios: None,
    description: "E.D.F.: Earth Defense Force (Japan, prototype)",
    year: "1991",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EDFP_REGIONS,
};

static INYOURFA_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "02.27c1001",
        size: 0x20000,
        crc32: 0xAE77E5B7,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "01.27c1001",
        size: 0x20000,
        crc32: 0xE5EA92EF,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "03.27c512",
        size: 0x10000,
        crc32: 0xA1EFE9BE,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "04.27c512",
        size: 0x10000,
        crc32: 0xF786CF3E,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static INYOURFA_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "05.27c512",
        size: 0x10000,
        crc32: 0x1737ED64,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "06.27c512",
        size: 0x10000,
        crc32: 0x9F12BCB9,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static INYOURFA_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "11.27c1001",
        size: 0x20000,
        crc32: 0x451A1428,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.27c1001",
        size: 0x20000,
        crc32: 0x9EAD7432,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.27c1001",
        size: 0x20000,
        crc32: 0x7E39842A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.27c1001",
        size: 0x20000,
        crc32: 0xA91A3569,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static INYOURFA_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "15.27c1001",
        size: 0x20000,
        crc32: 0x420081B6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.27c1001",
        size: 0x20000,
        crc32: 0x87B1A582,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.27c1001",
        size: 0x20000,
        crc32: 0x00857146,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "", size: 0x20000, crc32: 0x00000000, offset: 0x60000, flags: RomFlags::FILL },
];
static INYOURFA_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "19.27c1001",
    size: 0x20000,
    crc32: 0xB82C94EC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static INYOURFA_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "20.27c1001",
        size: 0x20000,
        crc32: 0x4A322D18,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "21.27c1001",
        size: 0x20000,
        crc32: 0x7BB4B35D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.27c1001",
        size: 0x20000,
        crc32: 0x1DC040D2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "23.27c1001",
        size: 0x20000,
        crc32: 0x50478530,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static INYOURFA_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "09.27c1001",
        size: 0x20000,
        crc32: 0x27F4BFB4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.27c1001",
        size: 0x20000,
        crc32: 0xCF5430FF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static INYOURFA_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "07.27c1001",
        size: 0x20000,
        crc32: 0xDC254C7C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08.27c1001",
        size: 0x20000,
        crc32: 0xCADD4731,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static INYOURFA_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.14m",
    size: 0x200,
    crc32: 0x21390E3A,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static INYOURFA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: INYOURFA_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: INYOURFA_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: INYOURFA_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: INYOURFA_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: INYOURFA_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: INYOURFA_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: INYOURFA_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: INYOURFA_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: INYOURFA_R8_ENTRIES,
    },
];
static INYOURFA_DESC: RomSetDesc = RomSetDesc {
    shortname: "inyourfa",
    parent: None,
    bios: None,
    description: "In Your Face (North America, prototype)",
    year: "1991",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: INYOURFA_REGIONS,
};

static SOLDAM_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2ver1j.bin",
        size: 0x20000,
        crc32: 0x45444B07,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "1euro.bin",
        size: 0x20000,
        crc32: 0x9F9DA28A,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "3ver1.bin",
        size: 0x10000,
        crc32: 0xC5382A07,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "4ver1.bin",
        size: 0x10000,
        crc32: 0x1DF7816F,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static SOLDAM_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5ver1.bin",
        size: 0x10000,
        crc32: 0xD1019A67,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6ver1.bin",
        size: 0x10000,
        crc32: 0x3ED219B4,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static SOLDAM_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "14ver1.bin",
    size: 0x80000,
    crc32: 0x73C90610,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAM_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "18ver1.bin",
    size: 0x80000,
    crc32: 0xE91A1AFD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAM_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "19ver1.bin",
    size: 0x20000,
    crc32: 0x38465DA1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAM_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "23ver1.bin",
    size: 0x80000,
    crc32: 0x0CA09432,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAM_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "10ver1.bin",
    size: 0x40000,
    crc32: 0x8D5613BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAM_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "8ver1.bin",
    size: 0x40000,
    crc32: 0xFCD36019,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAM_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91023.14m",
    size: 0x200,
    crc32: 0x8914E72D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SOLDAM_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SOLDAM_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SOLDAM_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SOLDAM_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SOLDAM_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SOLDAM_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SOLDAM_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SOLDAM_R7_ENTRIES,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: SOLDAM_R8_ENTRIES },
];
static SOLDAM_DESC: RomSetDesc = RomSetDesc {
    shortname: "soldam",
    parent: None,
    bios: None,
    description: "Soldam",
    year: "1992",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SOLDAM_REGIONS,
};

static SOLDAMJ_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "soldam2.bin",
        size: 0x20000,
        crc32: 0xC73D29E4,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "soldam1.bin",
        size: 0x20000,
        crc32: 0xE7CB0C20,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "3ver1.bin",
        size: 0x10000,
        crc32: 0xC5382A07,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "4ver1.bin",
        size: 0x10000,
        crc32: 0x1DF7816F,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static SOLDAMJ_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5ver1.bin",
        size: 0x10000,
        crc32: 0xD1019A67,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6ver1.bin",
        size: 0x10000,
        crc32: 0x3ED219B4,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static SOLDAMJ_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "soldam14.bin",
    size: 0x80000,
    crc32: 0x26CEA54A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAMJ_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "soldam18.bin",
    size: 0x80000,
    crc32: 0x7D8E4712,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAMJ_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "19ver1.bin",
    size: 0x20000,
    crc32: 0x38465DA1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAMJ_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "23ver1.bin",
    size: 0x80000,
    crc32: 0x0CA09432,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAMJ_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "10ver1.bin",
    size: 0x40000,
    crc32: 0x8D5613BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAMJ_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "8ver1.bin",
    size: 0x40000,
    crc32: 0xFCD36019,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAMJ_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91023.14m",
    size: 0x200,
    crc32: 0x8914E72D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLDAMJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SOLDAMJ_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SOLDAMJ_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SOLDAMJ_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SOLDAMJ_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SOLDAMJ_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SOLDAMJ_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SOLDAMJ_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SOLDAMJ_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: SOLDAMJ_R8_ENTRIES,
    },
];
static SOLDAMJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "soldamj",
    parent: Some("soldam"),
    bios: None,
    description: "Soldam (Japan)",
    year: "1992",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1913,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SOLDAMJ_REGIONS,
};

static AVSPIRIT_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "spirit05.rom",
        size: 0x40000,
        crc32: 0xB26A341A,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "spirit06.rom",
        size: 0x40000,
        crc32: 0x609F71FE,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static AVSPIRIT_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "spirit01.rom",
        size: 0x20000,
        crc32: 0xD02EC045,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "spirit02.rom",
        size: 0x20000,
        crc32: 0x30213390,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static AVSPIRIT_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "avspirit.mcu",
    size: 0x4000,
    crc32: 0xD9B2EB1A,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AVSPIRIT_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spirit12.rom",
    size: 0x80000,
    crc32: 0x728335D4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AVSPIRIT_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spirit11.rom",
    size: 0x80000,
    crc32: 0x7896F6B0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AVSPIRIT_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spirit09.rom",
    size: 0x20000,
    crc32: 0x0C37EDF7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AVSPIRIT_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spirit10.rom",
    size: 0x80000,
    crc32: 0x2B1180B3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AVSPIRIT_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spirit14.rom",
    size: 0x40000,
    crc32: 0x13BE9979,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AVSPIRIT_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "spirit13.rom",
    size: 0x40000,
    crc32: 0x05BC04D9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AVSPIRIT_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ph.bin",
    size: 0x200,
    crc32: 0x8359650A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AVSPIRIT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AVSPIRIT_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: AVSPIRIT_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "iomcu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: AVSPIRIT_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AVSPIRIT_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AVSPIRIT_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: AVSPIRIT_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AVSPIRIT_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: AVSPIRIT_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: AVSPIRIT_R8_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: AVSPIRIT_R9_ENTRIES,
    },
];
static AVSPIRIT_DESC: RomSetDesc = RomSetDesc {
    shortname: "avspirit",
    parent: None,
    bios: None,
    description: "Avenging Spirit",
    year: "1991",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AVSPIRIT_REGIONS,
};

static MONKELF_R0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6", size: 0x40000, crc32: 0x40B80914, offset: 0x0, flags: RomFlags::SKIP_1 },
    RomEntry { name: "5", size: 0x40000, crc32: 0x6C45465D, offset: 0x1, flags: RomFlags::SKIP_1 },
];
static MONKELF_R1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "4", size: 0x20000, crc32: 0xD02EC045, offset: 0x0, flags: RomFlags::SKIP_1 },
    RomEntry { name: "3", size: 0x20000, crc32: 0x30213390, offset: 0x1, flags: RomFlags::SKIP_1 },
];
static MONKELF_R2_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "8", size: 0x80000, crc32: 0x728335D4, offset: 0x0, flags: RomFlags::NONE }];
static MONKELF_R3_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "9", size: 0x80000, crc32: 0x7896F6B0, offset: 0x0, flags: RomFlags::NONE }];
static MONKELF_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "10",
    size: 0x20000,
    crc32: 0x0C37EDF7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MONKELF_R5_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "7", size: 0x80000, crc32: 0x2B1180B3, offset: 0x0, flags: RomFlags::NONE }];
static MONKELF_R6_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "1", size: 0x40000, crc32: 0x13BE9979, offset: 0x0, flags: RomFlags::NONE }];
static MONKELF_R7_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "2", size: 0x40000, crc32: 0x05BC04D9, offset: 0x0, flags: RomFlags::NONE }];
static MONKELF_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s147",
    size: 0x200,
    crc32: 0x547ECCC0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MONKELF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MONKELF_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: MONKELF_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MONKELF_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MONKELF_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: MONKELF_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MONKELF_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: MONKELF_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: MONKELF_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MONKELF_R8_ENTRIES,
    },
];
static MONKELF_DESC: RomSetDesc = RomSetDesc {
    shortname: "monkelf",
    parent: Some("avspirit"),
    bios: None,
    description: "Monky Elf (Korean bootleg of Avenging Spirit)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MONKELF_REGIONS,
};

static EDF_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "edf5.b5",
        size: 0x40000,
        crc32: 0x105094D1,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "edf_06.rom",
        size: 0x40000,
        crc32: 0x94DA2F0C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static EDF_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "edf1.f5",
        size: 0x20000,
        crc32: 0x2290EA19,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "edf2.f3",
        size: 0x20000,
        crc32: 0xCE93643E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static EDF_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf.mcu",
    size: 0x4000,
    crc32: 0x1503026D,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static EDF_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m04.rom",
    size: 0x80000,
    crc32: 0x6744F406,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDF_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m05.rom",
    size: 0x80000,
    crc32: 0x6F47E456,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDF_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_09.rom",
    size: 0x20000,
    crc32: 0x96E38983,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDF_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m03.rom",
    size: 0x80000,
    crc32: 0xEF469449,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDF_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m02.rom",
    size: 0x40000,
    crc32: 0xFC4281D2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDF_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m01.rom",
    size: 0x40000,
    crc32: 0x9149286B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDF_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rd.20n",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDF_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: EDF_R1_ENTRIES,
    },
    RomRegionDesc { name: "iomcu", total_size: 0x4000, fill_byte: 0x00, entries: EDF_R2_ENTRIES },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDF_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDF_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EDF_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDF_R6_ENTRIES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: EDF_R7_ENTRIES },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: EDF_R8_ENTRIES },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: EDF_R9_ENTRIES },
];
static EDF_DESC: RomSetDesc = RomSetDesc {
    shortname: "edf",
    parent: None,
    bios: None,
    description: "E.D.F.: Earth Defense Force (set 1)",
    year: "1991",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EDF_REGIONS,
};

static EDFA_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5.b5",
        size: 0x40000,
        crc32: 0x6EDD3C53,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6.b3",
        size: 0x40000,
        crc32: 0x4D8BFA8F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static EDFA_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "edf1.f5",
        size: 0x20000,
        crc32: 0x2290EA19,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "edf2.f3",
        size: 0x20000,
        crc32: 0xCE93643E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static EDFA_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf.mcu",
    size: 0x4000,
    crc32: 0x1503026D,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static EDFA_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m04.rom",
    size: 0x80000,
    crc32: 0x6744F406,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFA_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m05.rom",
    size: 0x80000,
    crc32: 0x6F47E456,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFA_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_09.rom",
    size: 0x20000,
    crc32: 0x96E38983,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFA_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m03.rom",
    size: 0x80000,
    crc32: 0xEF469449,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFA_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m02.rom",
    size: 0x40000,
    crc32: 0xFC4281D2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFA_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m01.rom",
    size: 0x40000,
    crc32: 0x9149286B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFA_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rd.20n",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFA_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: EDFA_R1_ENTRIES,
    },
    RomRegionDesc { name: "iomcu", total_size: 0x4000, fill_byte: 0x00, entries: EDFA_R2_ENTRIES },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFA_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFA_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EDFA_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFA_R6_ENTRIES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: EDFA_R7_ENTRIES },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: EDFA_R8_ENTRIES },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: EDFA_R9_ENTRIES },
];
static EDFA_DESC: RomSetDesc = RomSetDesc {
    shortname: "edfa",
    parent: Some("edf"),
    bios: None,
    description: "E.D.F.: Earth Defense Force (set 2)",
    year: "1991",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EDFA_REGIONS,
};

static EDFB_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "edf_5_ver1.b5",
        size: 0x40000,
        crc32: 0x1A5958A9,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "edf_6_ver1.b3",
        size: 0x40000,
        crc32: 0xB1987203,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static EDFB_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "edf1.f5",
        size: 0x20000,
        crc32: 0x2290EA19,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "edf2.f3",
        size: 0x20000,
        crc32: 0xCE93643E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static EDFB_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf.mcu",
    size: 0x4000,
    crc32: 0x1503026D,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static EDFB_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m04.rom",
    size: 0x80000,
    crc32: 0x6744F406,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFB_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m05.rom",
    size: 0x80000,
    crc32: 0x6F47E456,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFB_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_09.rom",
    size: 0x20000,
    crc32: 0x96E38983,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFB_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m03.rom",
    size: 0x80000,
    crc32: 0xEF469449,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFB_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m02.rom",
    size: 0x40000,
    crc32: 0xFC4281D2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFB_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m01.rom",
    size: 0x40000,
    crc32: 0x9149286B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFB_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rd.20n",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFB_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: EDFB_R1_ENTRIES,
    },
    RomRegionDesc { name: "iomcu", total_size: 0x4000, fill_byte: 0x00, entries: EDFB_R2_ENTRIES },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFB_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFB_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EDFB_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFB_R6_ENTRIES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: EDFB_R7_ENTRIES },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: EDFB_R8_ENTRIES },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: EDFB_R9_ENTRIES },
];
static EDFB_DESC: RomSetDesc = RomSetDesc {
    shortname: "edfb",
    parent: Some("edf"),
    bios: None,
    description: "E.D.F.: Earth Defense Force (set 3)",
    year: "1991",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EDFB_REGIONS,
};

static EDFU_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "edf5.b5",
        size: 0x40000,
        crc32: 0x105094D1,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "edf6.b3",
        size: 0x40000,
        crc32: 0x4797DE97,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static EDFU_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "edf1.f5",
        size: 0x20000,
        crc32: 0x2290EA19,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "edf2.f3",
        size: 0x20000,
        crc32: 0xCE93643E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static EDFU_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf.mcu",
    size: 0x4000,
    crc32: 0x1503026D,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static EDFU_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m04.rom",
    size: 0x80000,
    crc32: 0x6744F406,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFU_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m05.rom",
    size: 0x80000,
    crc32: 0x6F47E456,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFU_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_09.rom",
    size: 0x20000,
    crc32: 0x96E38983,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFU_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m03.rom",
    size: 0x80000,
    crc32: 0xEF469449,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFU_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m02.rom",
    size: 0x40000,
    crc32: 0xFC4281D2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFU_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "edf_m01.rom",
    size: 0x40000,
    crc32: 0x9149286B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFU_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rd.20n",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFU_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: EDFU_R1_ENTRIES,
    },
    RomRegionDesc { name: "iomcu", total_size: 0x4000, fill_byte: 0x00, entries: EDFU_R2_ENTRIES },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFU_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFU_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EDFU_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFU_R6_ENTRIES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: EDFU_R7_ENTRIES },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: EDFU_R8_ENTRIES },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: EDFU_R9_ENTRIES },
];
static EDFU_DESC: RomSetDesc = RomSetDesc {
    shortname: "edfu",
    parent: Some("edf"),
    bios: None,
    description: "E.D.F.: Earth Defense Force (North America)",
    year: "1991",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EDFU_REGIONS,
};

static EDFBL_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "02.bin",
        size: 0x40000,
        crc32: 0x19A0DFA0,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "01.bin",
        size: 0x40000,
        crc32: 0xFC893AD0,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static EDFBL_R1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pic",
    size: 0x2000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP,
}];
static EDFBL_R2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "07.bin",
        size: 0x40000,
        crc32: 0x4495C228,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "06.bin",
        size: 0x40000,
        crc32: 0x3E37F226,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static EDFBL_R3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "03.bin",
        size: 0x40000,
        crc32: 0xEEA24345,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "04.bin",
        size: 0x40000,
        crc32: 0x2CFE9439,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static EDFBL_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "05.bin",
    size: 0x20000,
    crc32: 0x96E38983,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFBL_R5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "09.bin",
        size: 0x40000,
        crc32: 0xE89D27C0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08.bin",
        size: 0x40000,
        crc32: 0x603AC969,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static EDFBL_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "12.bin",
    size: 0x10000,
    crc32: 0xE645F447,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFBL_R7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "11.bin",
        size: 0x40000,
        crc32: 0x5A8896CB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x40000,
        crc32: 0xBAA7C91B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static EDFBL_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rd.20n",
    size: 0x200,
    crc32: 0x1D877538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EDFBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFBL_R0_ENTRIES,
    },
    RomRegionDesc { name: "mcu", total_size: 0x2000, fill_byte: 0x00, entries: EDFBL_R1_ENTRIES },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFBL_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFBL_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EDFBL_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFBL_R5_ENTRIES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: EDFBL_R6_ENTRIES },
    RomRegionDesc {
        name: "okibanks",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EDFBL_R7_ENTRIES,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: EDFBL_R8_ENTRIES },
];
static EDFBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "edfbl",
    parent: Some("edf"),
    bios: None,
    description: "E.D.F.: Earth Defense Force (bootleg)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1800,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EDFBL_REGIONS,
};

static HAYAOSI1_R0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5", size: 0x40000, crc32: 0xEAF38FAB, offset: 0x0, flags: RomFlags::SKIP_1 },
    RomEntry { name: "6", size: 0x40000, crc32: 0x341F8057, offset: 0x1, flags: RomFlags::SKIP_1 },
];
static HAYAOSI1_R1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1", size: 0x20000, crc32: 0xB088B27E, offset: 0x0, flags: RomFlags::SKIP_1 },
    RomEntry { name: "2", size: 0x20000, crc32: 0xCEBC7B16, offset: 0x1, flags: RomFlags::SKIP_1 },
];
static HAYAOSI1_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mo-91044.mcu",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP,
}];
static HAYAOSI1_R3_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "7", size: 0x80000, crc32: 0x3629C455, offset: 0x0, flags: RomFlags::NONE }];
static HAYAOSI1_R4_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "8", size: 0x80000, crc32: 0x15F0B2A3, offset: 0x0, flags: RomFlags::NONE }];
static HAYAOSI1_R5_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "9", size: 0x20000, crc32: 0x64D5B95E, offset: 0x0, flags: RomFlags::NONE }];
static HAYAOSI1_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "10",
    size: 0x80000,
    crc32: 0x593E93D6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HAYAOSI1_R7_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "3", size: 0x40000, crc32: 0xF3F5787A, offset: 0x0, flags: RomFlags::NONE }];
static HAYAOSI1_R8_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "4", size: 0x40000, crc32: 0xAC3F9BD2, offset: 0x0, flags: RomFlags::NONE }];
static HAYAOSI1_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91044",
    size: 0x200,
    crc32: 0xC69423D6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HAYAOSI1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HAYAOSI1_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: HAYAOSI1_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "iomcu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: HAYAOSI1_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: HAYAOSI1_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: HAYAOSI1_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: HAYAOSI1_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: HAYAOSI1_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: HAYAOSI1_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: HAYAOSI1_R8_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: HAYAOSI1_R9_ENTRIES,
    },
];
static HAYAOSI1_DESC: RomSetDesc = RomSetDesc {
    shortname: "hayaosi1",
    parent: None,
    bios: None,
    description: "Hayaoshi Quiz Ouza Ketteisen: The King Of Quiz",
    year: "1993",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 3,
    buttons: 5,
    uses_pointer: false,
    uses_analog: false,
    regions: HAYAOSI1_REGIONS,
};

static SET_64STREET_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rb-91105_3_ver_e1.1.ic53",
        size: 0x40000,
        crc32: 0xED6C6942,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rb-91105_2_ver_e1.1.ic52",
        size: 0x40000,
        crc32: 0x0621ED1D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static SET_64STREET_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rb-91105_8.ic99",
        size: 0x10000,
        crc32: 0x632BE0C1,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rb-91105.7.ic98",
        size: 0x10000,
        crc32: 0x13595D01,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static SET_64STREET_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mo-91009.mcu",
    size: 0x4000,
    crc32: 0xC6F509AC,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SET_64STREET_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rb-91105_1_rev_a.ic17",
    size: 0x80000,
    crc32: 0x06222F90,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREET_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rb-91105_6_rev_a.ic67",
    size: 0x80000,
    crc32: 0x2BFCDC75,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREET_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rb-91105_9_rev_a.ic125",
    size: 0x20000,
    crc32: 0xA4A97DB4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREET_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rb-91105_5_rev_a.ic61",
        size: 0x80000,
        crc32: 0xA89A7020,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb-91105_4_rev_a.ic60",
        size: 0x80000,
        crc32: 0x98F83EF6,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static SET_64STREET_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rb-91105_11_rev_a.ic.132",
    size: 0x20000,
    crc32: 0xB0B8A65C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREET_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rb-91105_10_rev_a.ic131",
    size: 0x40000,
    crc32: 0xA3390561,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREET_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr91009.12",
    size: 0x200,
    crc32: 0xC69423D6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREET_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SET_64STREET_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SET_64STREET_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "iomcu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SET_64STREET_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SET_64STREET_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SET_64STREET_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SET_64STREET_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: SET_64STREET_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SET_64STREET_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SET_64STREET_R8_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: SET_64STREET_R9_ENTRIES,
    },
];
static SET_64STREET_DESC: RomSetDesc = RomSetDesc {
    shortname: "64street",
    parent: None,
    bios: None,
    description: "64th. Street: A Detective Story (World)",
    year: "1991",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SET_64STREET_REGIONS,
};

static SET_64STREETJ_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "91105-3.bin",
        size: 0x40000,
        crc32: 0xA211A83B,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "91105-2.bin",
        size: 0x40000,
        crc32: 0x27C1F436,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static SET_64STREETJ_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "64th_08.rom",
        size: 0x10000,
        crc32: 0x632BE0C1,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "64th_07.rom",
        size: 0x10000,
        crc32: 0x13595D01,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static SET_64STREETJ_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mo-91009.mcu",
    size: 0x4000,
    crc32: 0xC6F509AC,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SET_64STREETJ_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "64th_01.rom",
    size: 0x80000,
    crc32: 0x06222F90,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREETJ_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "64th_06.rom",
    size: 0x80000,
    crc32: 0x2BFCDC75,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREETJ_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "64th_09.rom",
    size: 0x20000,
    crc32: 0xA4A97DB4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREETJ_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "64th_05.rom",
        size: 0x80000,
        crc32: 0xA89A7020,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "64th_04.rom",
        size: 0x80000,
        crc32: 0x98F83EF6,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static SET_64STREETJ_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "64th_11.rom",
    size: 0x20000,
    crc32: 0xB0B8A65C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREETJ_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "64th_10.rom",
    size: 0x40000,
    crc32: 0xA3390561,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREETJ_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr91009.12",
    size: 0x200,
    crc32: 0xC69423D6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREETJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SET_64STREETJ_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SET_64STREETJ_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "iomcu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SET_64STREETJ_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SET_64STREETJ_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SET_64STREETJ_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SET_64STREETJ_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: SET_64STREETJ_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SET_64STREETJ_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SET_64STREETJ_R8_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: SET_64STREETJ_R9_ENTRIES,
    },
];
static SET_64STREETJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "64streetj",
    parent: Some("64street"),
    bios: None,
    description: "64th. Street: A Detective Story (Japan, set 1)",
    year: "1991",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SET_64STREETJ_REGIONS,
};

static SET_64STREETJA_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic53.bin",
        size: 0x40000,
        crc32: 0xC978D086,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic52.bin",
        size: 0x40000,
        crc32: 0xAF475852,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static SET_64STREETJA_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "64th_08.rom",
        size: 0x10000,
        crc32: 0x632BE0C1,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "64th_07.rom",
        size: 0x10000,
        crc32: 0x13595D01,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static SET_64STREETJA_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mo-91009.mcu",
    size: 0x4000,
    crc32: 0xC6F509AC,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SET_64STREETJA_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "64th_01.rom",
    size: 0x80000,
    crc32: 0x06222F90,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREETJA_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "64th_06.rom",
    size: 0x80000,
    crc32: 0x2BFCDC75,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREETJA_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "64th_09.rom",
    size: 0x20000,
    crc32: 0xA4A97DB4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREETJA_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "64th_05.rom",
        size: 0x80000,
        crc32: 0xA89A7020,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "64th_04.rom",
        size: 0x80000,
        crc32: 0x98F83EF6,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static SET_64STREETJA_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "64th_11.rom",
    size: 0x20000,
    crc32: 0xB0B8A65C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREETJA_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "64th_10.rom",
    size: 0x40000,
    crc32: 0xA3390561,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREETJA_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr91009.12",
    size: 0x200,
    crc32: 0xC69423D6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SET_64STREETJA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SET_64STREETJA_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SET_64STREETJA_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "iomcu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SET_64STREETJA_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SET_64STREETJA_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SET_64STREETJA_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SET_64STREETJA_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: SET_64STREETJA_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SET_64STREETJA_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SET_64STREETJA_R8_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: SET_64STREETJA_R9_ENTRIES,
    },
];
static SET_64STREETJA_DESC: RomSetDesc = RomSetDesc {
    shortname: "64streetja",
    parent: Some("64street"),
    bios: None,
    description: "64th. Street: A Detective Story (Japan, set 2)",
    year: "1991",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SET_64STREETJA_REGIONS,
};

static BIGSTRIK_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "91105v11.3",
        size: 0x20000,
        crc32: 0x5D6E08EC,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "91105v11.2",
        size: 0x20000,
        crc32: 0x2120F05B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static BIGSTRIK_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "91105v10.8",
        size: 0x10000,
        crc32: 0x7DD69ECE,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "91105v10.7",
        size: 0x10000,
        crc32: 0xBC2C1508,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static BIGSTRIK_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mo-91021.mcu",
    size: 0x4000,
    crc32: 0xDBDA258A,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static BIGSTRIK_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "91021-01.1",
    size: 0x80000,
    crc32: 0xF1945858,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BIGSTRIK_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "91021-03.6",
    size: 0x80000,
    crc32: 0xE88821E5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BIGSTRIK_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "91105v11.9",
    size: 0x20000,
    crc32: 0x7BE1C50C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BIGSTRIK_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "91021-02.5",
    size: 0x80000,
    crc32: 0x199819CA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BIGSTRIK_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "91105v10.11",
    size: 0x40000,
    crc32: 0x0EF8FD43,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BIGSTRIK_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "91105v10.10",
    size: 0x40000,
    crc32: 0xD273A92A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BIGSTRIK_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s131.12",
    size: 0x200,
    crc32: 0x4B00FCCF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BIGSTRIK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: BIGSTRIK_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: BIGSTRIK_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "iomcu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: BIGSTRIK_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: BIGSTRIK_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: BIGSTRIK_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: BIGSTRIK_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: BIGSTRIK_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BIGSTRIK_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BIGSTRIK_R8_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: BIGSTRIK_R9_ENTRIES,
    },
];
static BIGSTRIK_DESC: RomSetDesc = RomSetDesc {
    shortname: "bigstrik",
    parent: None,
    bios: None,
    description: "Big Striker",
    year: "1992",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BIGSTRIK_REGIONS,
};

static CHIMERAB_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prg3.bin",
        size: 0x40000,
        crc32: 0x70F1448F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "prg2.bin",
        size: 0x40000,
        crc32: 0x821DBB85,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static CHIMERAB_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prg8.bin",
        size: 0x10000,
        crc32: 0xA682B1CA,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "prg7.bin",
        size: 0x10000,
        crc32: 0x83B9982D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static CHIMERAB_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mo-91028.mcu",
    size: 0x4000,
    crc32: 0xA72E04A7,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static CHIMERAB_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "s1.bin",
    size: 0x80000,
    crc32: 0xE4C2AC77,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CHIMERAB_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "s2.bin",
    size: 0x80000,
    crc32: 0xFAFB37A5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CHIMERAB_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "scr3.bin",
    size: 0x20000,
    crc32: 0x5FE38A83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CHIMERAB_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b2.bin",
        size: 0x80000,
        crc32: 0x6E7F1778,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b1.bin",
        size: 0x80000,
        crc32: 0x29C0385E,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static CHIMERAB_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "voi11.bin",
    size: 0x40000,
    crc32: 0x14B3AFE6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CHIMERAB_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "voi10.bin",
    size: 0x40000,
    crc32: 0x67498914,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CHIMERAB_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91044",
    size: 0x200,
    crc32: 0xC69423D6,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static CHIMERAB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CHIMERAB_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: CHIMERAB_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "iomcu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: CHIMERAB_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CHIMERAB_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CHIMERAB_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: CHIMERAB_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: CHIMERAB_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: CHIMERAB_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: CHIMERAB_R8_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CHIMERAB_R9_ENTRIES,
    },
];
static CHIMERAB_DESC: RomSetDesc = RomSetDesc {
    shortname: "chimerab",
    parent: None,
    bios: None,
    description: "Chimera Beast (Japan, prototype, set 1)",
    year: "1993",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CHIMERAB_REGIONS,
};

static CHIMERABA_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "chim3.bin",
        size: 0x40000,
        crc32: 0xD3B83CA9,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "chim2.bin",
        size: 0x40000,
        crc32: 0x4E66E630,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static CHIMERABA_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prg8.bin",
        size: 0x10000,
        crc32: 0xA682B1CA,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "prg7.bin",
        size: 0x10000,
        crc32: 0x83B9982D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static CHIMERABA_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "chimerab.mcu",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP,
}];
static CHIMERABA_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "s1.bin",
    size: 0x80000,
    crc32: 0xE4C2AC77,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CHIMERABA_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "s2.bin",
    size: 0x80000,
    crc32: 0xFAFB37A5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CHIMERABA_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "scr3.bin",
    size: 0x20000,
    crc32: 0x5FE38A83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CHIMERABA_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b2.bin",
        size: 0x80000,
        crc32: 0x6E7F1778,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b1.bin",
        size: 0x80000,
        crc32: 0x29C0385E,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static CHIMERABA_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "voi11.bin",
    size: 0x40000,
    crc32: 0x14B3AFE6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CHIMERABA_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "voi10.bin",
    size: 0x40000,
    crc32: 0x67498914,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CHIMERABA_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91044",
    size: 0x200,
    crc32: 0xC69423D6,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static CHIMERABA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CHIMERABA_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: CHIMERABA_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "iomcu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: CHIMERABA_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CHIMERABA_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CHIMERABA_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: CHIMERABA_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: CHIMERABA_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: CHIMERABA_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: CHIMERABA_R8_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CHIMERABA_R9_ENTRIES,
    },
];
static CHIMERABA_DESC: RomSetDesc = RomSetDesc {
    shortname: "chimeraba",
    parent: Some("chimerab"),
    bios: None,
    description: "Chimera Beast (Japan, prototype, set 2)",
    year: "1993",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CHIMERABA_REGIONS,
};

static CYBATTLR_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cb_03.rom",
        size: 0x40000,
        crc32: 0xBEE20587,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cb_02.rom",
        size: 0x40000,
        crc32: 0x2ED14C50,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static CYBATTLR_R1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cb_08.rom",
        size: 0x10000,
        crc32: 0xBF7B3558,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cb_07.rom",
        size: 0x10000,
        crc32: 0x85D219D7,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static CYBATTLR_R2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mo-91028.mcu",
    size: 0x4000,
    crc32: 0xA72E04A7,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static CYBATTLR_R3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cb_m01.rom",
    size: 0x80000,
    crc32: 0x1109337F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CYBATTLR_R4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cb_m04.rom",
    size: 0x80000,
    crc32: 0x0C91798E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CYBATTLR_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cb_09.rom",
    size: 0x20000,
    crc32: 0x37B1F195,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CYBATTLR_R6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cb_m03.rom",
        size: 0x80000,
        crc32: 0x4CD49F58,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cb_m02.rom",
        size: 0x80000,
        crc32: 0x882825DB,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static CYBATTLR_R7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cb_11.rom",
    size: 0x40000,
    crc32: 0x59D62D1F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CYBATTLR_R8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cb_10.rom",
    size: 0x40000,
    crc32: 0x8AF95EED,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CYBATTLR_R9_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91028.12",
    size: 0x200,
    crc32: 0xCFE90082,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CYBATTLR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CYBATTLR_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: CYBATTLR_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "iomcu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: CYBATTLR_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CYBATTLR_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CYBATTLR_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll3",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: CYBATTLR_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: CYBATTLR_R6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: CYBATTLR_R7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: CYBATTLR_R8_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CYBATTLR_R9_ENTRIES,
    },
];
static CYBATTLR_DESC: RomSetDesc = RomSetDesc {
    shortname: "cybattlr",
    parent: None,
    bios: None,
    description: "Cybattler",
    year: "1993",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.2050,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CYBATTLR_REGIONS,
};

static PEEKABOO_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "peek a boo j ver 1.1 - 3.ic29",
        size: 0x20000,
        crc32: 0xF5F4CF33,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "peek a boo j ver 1.1 - 2.ic28",
        size: 0x20000,
        crc32: 0x7B3D430D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static PEEKABOO_R1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mo-92033.mcu",
    size: 0x4000,
    crc32: 0x9DFBA11B,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static PEEKABOO_R2_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "5", size: 0x80000, crc32: 0x34FA07BB, offset: 0x0, flags: RomFlags::NONE }];
static PEEKABOO_R3_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "4", size: 0x20000, crc32: 0xF037794B, offset: 0x0, flags: RomFlags::NONE }];
static PEEKABOO_R4_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "1", size: 0x80000, crc32: 0x5A444ECF, offset: 0x0, flags: RomFlags::NONE }];
static PEEKABOO_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "peeksamp.124",
    size: 0x100000,
    crc32: 0xE1206FA8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PEEKABOO_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "priority.69",
    size: 0x200,
    crc32: 0xB40BFF56,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PEEKABOO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: PEEKABOO_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PEEKABOO_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PEEKABOO_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PEEKABOO_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PEEKABOO_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PEEKABOO_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PEEKABOO_R6_ENTRIES,
    },
];
static PEEKABOO_DESC: RomSetDesc = RomSetDesc {
    shortname: "peekaboo",
    parent: None,
    bios: None,
    description: "Peek-a-Boo! (Japan, ver. 1.1)",
    year: "1993",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1800,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: true,
    uses_analog: false,
    regions: PEEKABOO_REGIONS,
};

static PEEKABOOU_R0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pb92127a_3_ver1.0.ic29",
        size: 0x20000,
        crc32: 0x4603176A,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pb92127a_2_ver1.0.ic28",
        size: 0x20000,
        crc32: 0x7BF4716B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static PEEKABOOU_R1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mo-92033.mcu",
    size: 0x4000,
    crc32: 0x9DFBA11B,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static PEEKABOOU_R2_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "5", size: 0x80000, crc32: 0x34FA07BB, offset: 0x0, flags: RomFlags::NONE }];
static PEEKABOOU_R3_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "4", size: 0x20000, crc32: 0xF037794B, offset: 0x0, flags: RomFlags::NONE }];
static PEEKABOOU_R4_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "1", size: 0x80000, crc32: 0x5A444ECF, offset: 0x0, flags: RomFlags::NONE }];
static PEEKABOOU_R5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "peeksamp.124",
    size: 0x100000,
    crc32: 0xE1206FA8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PEEKABOOU_R6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "priority.69",
    size: 0x200,
    crc32: 0xB40BFF56,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PEEKABOOU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: PEEKABOOU_R0_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PEEKABOOU_R1_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PEEKABOOU_R2_ENTRIES,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PEEKABOOU_R3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PEEKABOOU_R4_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PEEKABOOU_R5_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PEEKABOOU_R6_ENTRIES,
    },
];
static PEEKABOOU_DESC: RomSetDesc = RomSetDesc {
    shortname: "peekaboou",
    parent: Some("peekaboo"),
    bios: None,
    description: "Peek-a-Boo! (North America, ver 1.0)",
    year: "1993",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.1800,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: true,
    uses_analog: false,
    regions: PEEKABOOU_REGIONS,
};

/// All 55 static ROM set manifests for the Jaleco MegaSystem 1 family (21 parents, 34 clones).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &LOMAKAI_DESC,
    &MAKAIDEN_DESC,
    &P47_DESC,
    &P47A_DESC,
    &P47J_DESC,
    &P47JE_DESC,
    &P47BL_DESC,
    &KICKOFF_DESC,
    &KICKOFFB_DESC,
    &TSHINGEN_DESC,
    &TSHINGENA_DESC,
    &KAZAN_DESC,
    &IGANINJU_DESC,
    &IGANINJUB_DESC,
    &ASTYANAX_DESC,
    &ASTYANAXA_DESC,
    &LORDOFK_DESC,
    &LORDOFKB_DESC,
    &LORDOFKBP_DESC,
    &HACHOO_DESC,
    &HACHOOA_DESC,
    &HACHOOJ_DESC,
    &JITSUPRO_DESC,
    &PLUSALPH_DESC,
    &STDRAGON_DESC,
    &STDRAGONA_DESC,
    &STDRAGONB_DESC,
    &RODLAND_DESC,
    &RODLANDA_DESC,
    &RODLANDJ_DESC,
    &RITTAM_DESC,
    &RODLANDJB_DESC,
    &RODLANDJB2_DESC,
    &PHANTASM_DESC,
    &EDFP_DESC,
    &INYOURFA_DESC,
    &SOLDAM_DESC,
    &SOLDAMJ_DESC,
    &AVSPIRIT_DESC,
    &MONKELF_DESC,
    &EDF_DESC,
    &EDFA_DESC,
    &EDFB_DESC,
    &EDFU_DESC,
    &EDFBL_DESC,
    &HAYAOSI1_DESC,
    &SET_64STREET_DESC,
    &SET_64STREETJ_DESC,
    &SET_64STREETJA_DESC,
    &BIGSTRIK_DESC,
    &CHIMERAB_DESC,
    &CHIMERABA_DESC,
    &CYBATTLR_DESC,
    &PEEKABOO_DESC,
    &PEEKABOOU_DESC,
];
