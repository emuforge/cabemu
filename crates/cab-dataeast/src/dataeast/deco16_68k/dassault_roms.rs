//! Static ROM set descriptors for Data East Thunder Zone / Desert Assault (`dassault.cpp`).
//!
//! Covers all 6 sets from audited MAME `mame0289` (`src/mame/dataeast/dassault.cpp`,
//! `BSD-3-Clause`): `thndzone` (parent), `thndzonea`, `thndzone4`, `thndzonej`, `dassault`,
//! and `dassault4`.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::dassault::DRIVER_ID;

const DASSAULT_REFRESH_HZ: f64 = 7_000_000.0 / (442.0 * 274.0);

const DASSAULT_SCREEN: ScreenSpec = ScreenSpec {
    width: 320,
    height: 240,
    refresh_hz: DASSAULT_REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// --- Shared ROM tables ---

static AUDIO_GT: &[RomEntry] = &[RomEntry {
    name: "gt04.f18",
    size: 0x10000,
    crc32: 0x81c2_9ebf,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static AUDIO_GU: &[RomEntry] = &[RomEntry {
    name: "gu04.f18",
    size: 0x10000,
    crc32: 0x81c2_9ebf,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static AUDIO_GS: &[RomEntry] = &[RomEntry {
    name: "gs04.f18",
    size: 0x10000,
    crc32: 0x81c2_9ebf,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static CHARS_GT: &[RomEntry] = &[
    RomEntry {
        name: "gt05.h11",
        size: 0x10000,
        crc32: 0x0aae_996a,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt06.h12",
        size: 0x10000,
        crc32: 0x4efd_f03d,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
];

static CHARS_THNDZONE4: &[RomEntry] = &[
    RomEntry {
        name: "27512.j10",
        size: 0x10000,
        crc32: 0xab22_a078,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "27512.j12",
        size: 0x10000,
        crc32: 0x34fc_4428,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
];

static CHARS_GU: &[RomEntry] = &[
    RomEntry {
        name: "gu05.h11",
        size: 0x10000,
        crc32: 0x0aae_996a,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gu06.h12",
        size: 0x10000,
        crc32: 0x4efd_f03d,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
];

static CHARS_GS: &[RomEntry] = &[
    RomEntry {
        name: "gs05.h11",
        size: 0x10000,
        crc32: 0x0aae_996a,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs06.h12",
        size: 0x10000,
        crc32: 0x4efd_f03d,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
];

static TILES1_SHARED: &[RomEntry] = &[RomEntry {
    name: "maj-02.h14",
    size: 0x100000,
    crc32: 0x383b_bc37,
    offset: 0x000000,
    flags: RomFlags::NONE,
}];

static TILES2_SHARED: &[RomEntry] = &[
    RomEntry {
        name: "maj-01.c18",
        size: 0x100000,
        crc32: 0x9840_a204,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maj-00.c17",
        size: 0x100000,
        crc32: 0x87ea_8d16,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static SPRITES1_SHARED: &[RomEntry] = &[
    RomEntry {
        name: "maj-04.r1",
        size: 0x80000,
        crc32: 0x36e4_9b19,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maj-05.r2",
        size: 0x80000,
        crc32: 0x80fc_71cc,
        offset: 0x080000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maj-06.r3",
        size: 0x80000,
        crc32: 0x2e7a_684b,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maj-07.r5",
        size: 0x80000,
        crc32: 0x3acc_1f78,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maj-08.s6",
        size: 0x80000,
        crc32: 0x1958_a36d,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maj-09.s8",
        size: 0x80000,
        crc32: 0xc210_87a1,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maj-10.s9",
        size: 0x80000,
        crc32: 0xa02f_a641,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maj-11.s11",
        size: 0x80000,
        crc32: 0xdabe_9305,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
];

static SPRITES2_GT: &[RomEntry] = &[
    RomEntry {
        name: "gt12.n1",
        size: 0x20000,
        crc32: 0x9a86_a015,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt13.n2",
        size: 0x20000,
        crc32: 0xf470_9905,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt14.n3",
        size: 0x20000,
        crc32: 0x750f_c523,
        offset: 0x040000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt15.n5",
        size: 0x20000,
        crc32: 0xf14e_dd3d,
        offset: 0x040001,
        flags: RomFlags::SKIP_1,
    },
];

static SPRITES2_GS: &[RomEntry] = &[
    RomEntry {
        name: "gs12.n1",
        size: 0x20000,
        crc32: 0x9a86_a015,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs13.n2",
        size: 0x20000,
        crc32: 0xf470_9905,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs14.n3",
        size: 0x20000,
        crc32: 0x750f_c523,
        offset: 0x040000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs15.n5",
        size: 0x20000,
        crc32: 0xf14e_dd3d,
        offset: 0x040001,
        flags: RomFlags::SKIP_1,
    },
];

static OKI1_GT: &[RomEntry] = &[RomEntry {
    name: "gt07.h15",
    size: 0x20000,
    crc32: 0x750b_7e5d,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static OKI1_GS: &[RomEntry] = &[RomEntry {
    name: "gs07.h15",
    size: 0x20000,
    crc32: 0x750b_7e5d,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static OKI2_SHARED: &[RomEntry] = &[RomEntry {
    name: "maj-03.h16",
    size: 0x80000,
    crc32: 0x31dc_fac3,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static PROMS_SHARED: &[RomEntry] = &[
    RomEntry {
        name: "mb7128y.10m",
        size: 0x0800,
        crc32: 0xbde7_80a2,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mb7128y.16p",
        size: 0x0800,
        crc32: 0xc44d_2751,
        offset: 0x0800,
        flags: RomFlags::OPTIONAL,
    },
];

// --- thndzone (parent) ---

static THNDZONE_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "gz01-1.a15",
        size: 0x20000,
        crc32: 0x2025_0da6,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gz03-1.a17",
        size: 0x20000,
        crc32: 0x3595_fad0,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt00.a14",
        size: 0x20000,
        crc32: 0xb727_7175,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt02.a16",
        size: 0x20000,
        crc32: 0xcde3_1e35,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static THNDZONE_SUB: &[RomEntry] = &[
    RomEntry {
        name: "gz10-1.a12",
        size: 0x20000,
        crc32: 0x811d_86d7,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gz08-1.a9",
        size: 0x20000,
        crc32: 0x8f61_ab1e,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt11-1.a14",
        size: 0x20000,
        crc32: 0x80cb_23de,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt09-1.a11",
        size: 0x20000,
        crc32: 0x0a8f_a7e1,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static THNDZONE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0xFF, entries: THNDZONE_MAIN },
    RomRegionDesc { name: "sub", total_size: 0x80000, fill_byte: 0xFF, entries: THNDZONE_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_GT },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: CHARS_GT },
    RomRegionDesc { name: "tiles1", total_size: 0x120000, fill_byte: 0x00, entries: TILES1_SHARED },
    RomRegionDesc { name: "tiles2", total_size: 0x200000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES1_SHARED,
    },
    RomRegionDesc { name: "sprites2", total_size: 0x80000, fill_byte: 0x00, entries: SPRITES2_GT },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_GT },
    RomRegionDesc { name: "oki2", total_size: 0x80000, fill_byte: 0x00, entries: OKI2_SHARED },
    RomRegionDesc { name: "proms", total_size: 0x1000, fill_byte: 0x00, entries: PROMS_SHARED },
];

static THNDZONE_DESC: RomSetDesc = RomSetDesc {
    shortname: "thndzone",
    parent: None,
    bios: None,
    description: "Thunder Zone (World, Rev 1)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DASSAULT_SCREEN,
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THNDZONE_REGIONS,
};

// --- thndzonea ---

static THNDZONEA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "gz01.a15",
        size: 0x20000,
        crc32: 0x15e8_c328,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gz03.a17",
        size: 0x20000,
        crc32: 0xaab5_c86e,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt00.a14",
        size: 0x20000,
        crc32: 0xb727_7175,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt02.a16",
        size: 0x20000,
        crc32: 0xcde3_1e35,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static THNDZONEA_SUB: &[RomEntry] = &[
    RomEntry {
        name: "gz10.a12",
        size: 0x20000,
        crc32: 0x79f9_19e9,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gz08.a9",
        size: 0x20000,
        crc32: 0xd47d_7836,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt11-1.a14",
        size: 0x20000,
        crc32: 0x80cb_23de,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt09-1.a11",
        size: 0x20000,
        crc32: 0x0a8f_a7e1,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static THNDZONEA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: THNDZONEA_MAIN,
    },
    RomRegionDesc { name: "sub", total_size: 0x80000, fill_byte: 0xFF, entries: THNDZONEA_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_GT },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: CHARS_GT },
    RomRegionDesc { name: "tiles1", total_size: 0x120000, fill_byte: 0x00, entries: TILES1_SHARED },
    RomRegionDesc { name: "tiles2", total_size: 0x200000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES1_SHARED,
    },
    RomRegionDesc { name: "sprites2", total_size: 0x80000, fill_byte: 0x00, entries: SPRITES2_GT },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_GT },
    RomRegionDesc { name: "oki2", total_size: 0x80000, fill_byte: 0x00, entries: OKI2_SHARED },
    RomRegionDesc { name: "proms", total_size: 0x1000, fill_byte: 0x00, entries: PROMS_SHARED },
];

static THNDZONEA_DESC: RomSetDesc = RomSetDesc {
    shortname: "thndzonea",
    parent: Some("thndzone"),
    bios: None,
    description: "Thunder Zone (World)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DASSAULT_SCREEN,
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THNDZONEA_REGIONS,
};

// --- thndzone4 ---

static THNDZONE4_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "27c010.a15",
        size: 0x20000,
        crc32: 0x30f2_1608,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "27c010.a17",
        size: 0x20000,
        crc32: 0x6088_6a33,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt00.a14",
        size: 0x20000,
        crc32: 0xb727_7175,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gt02.a16",
        size: 0x20000,
        crc32: 0xcde3_1e35,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static THNDZONE4_SUB: &[RomEntry] = &[
    RomEntry {
        name: "d27c010.a12",
        size: 0x20000,
        crc32: 0x9935_6cba,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "d27c010.a9",
        size: 0x20000,
        crc32: 0x8bf1_14e7,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "d27c010.a14",
        size: 0x20000,
        crc32: 0x3d96_d47e,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "d27c010.a11",
        size: 0x20000,
        crc32: 0x2ab9_b63f,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static THNDZONE4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: THNDZONE4_MAIN,
    },
    RomRegionDesc { name: "sub", total_size: 0x80000, fill_byte: 0xFF, entries: THNDZONE4_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_GU },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: CHARS_THNDZONE4 },
    RomRegionDesc { name: "tiles1", total_size: 0x120000, fill_byte: 0x00, entries: TILES1_SHARED },
    RomRegionDesc { name: "tiles2", total_size: 0x200000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES1_SHARED,
    },
    RomRegionDesc { name: "sprites2", total_size: 0x80000, fill_byte: 0x00, entries: SPRITES2_GT },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_GS },
    RomRegionDesc { name: "oki2", total_size: 0x80000, fill_byte: 0x00, entries: OKI2_SHARED },
    RomRegionDesc { name: "proms", total_size: 0x1000, fill_byte: 0x00, entries: PROMS_SHARED },
];

static THNDZONE4_DESC: RomSetDesc = RomSetDesc {
    shortname: "thndzone4",
    parent: Some("thndzone"),
    bios: None,
    description: "Thunder Zone (World 4 Players)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DASSAULT_SCREEN,
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THNDZONE4_REGIONS,
};

// --- thndzonej ---

static THNDZONEJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "gu01.a15",
        size: 0x20000,
        crc32: 0xeb28_f8e8,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gu03.a17",
        size: 0x20000,
        crc32: 0x9ad2_b431,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gu00.a14",
        size: 0x20000,
        crc32: 0xfca9_e84f,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gu02.a16",
        size: 0x20000,
        crc32: 0xb602_6bae,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static THNDZONEJ_SUB: &[RomEntry] = &[
    RomEntry {
        name: "gu10.a12",
        size: 0x20000,
        crc32: 0x8042_e87d,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gu08.a9",
        size: 0x20000,
        crc32: 0xc889_5bfa,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gu11.a14",
        size: 0x20000,
        crc32: 0xc0d6_eb82,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gu09.a11",
        size: 0x20000,
        crc32: 0x42de_13a7,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static THNDZONEJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: THNDZONEJ_MAIN,
    },
    RomRegionDesc { name: "sub", total_size: 0x80000, fill_byte: 0xFF, entries: THNDZONEJ_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_GU },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: CHARS_GU },
    RomRegionDesc { name: "tiles1", total_size: 0x120000, fill_byte: 0x00, entries: TILES1_SHARED },
    RomRegionDesc { name: "tiles2", total_size: 0x200000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES1_SHARED,
    },
    RomRegionDesc { name: "sprites2", total_size: 0x80000, fill_byte: 0x00, entries: SPRITES2_GT },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_GS },
    RomRegionDesc { name: "oki2", total_size: 0x80000, fill_byte: 0x00, entries: OKI2_SHARED },
    RomRegionDesc { name: "proms", total_size: 0x1000, fill_byte: 0x00, entries: PROMS_SHARED },
];

static THNDZONEJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "thndzonej",
    parent: Some("thndzone"),
    bios: None,
    description: "Thunder Zone (Japan)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DASSAULT_SCREEN,
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THNDZONEJ_REGIONS,
};

// --- dassault ---

static DASSAULT_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "01.a15",
        size: 0x20000,
        crc32: 0x14f1_7ea7,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "03.a17",
        size: 0x20000,
        crc32: 0xbed1_b90c,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs00.a14",
        size: 0x20000,
        crc32: 0xb727_7175,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs02.a16",
        size: 0x20000,
        crc32: 0xcde3_1e35,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static DASSAULT_SUB: &[RomEntry] = &[
    RomEntry {
        name: "hc10-1.a12",
        size: 0x20000,
        crc32: 0xac5a_c770,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hc08-1.a9",
        size: 0x20000,
        crc32: 0x864d_ca56,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs11.a14",
        size: 0x20000,
        crc32: 0x80cb_23de,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs09.a11",
        size: 0x20000,
        crc32: 0x0a8f_a7e1,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static DASSAULT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0xFF, entries: DASSAULT_MAIN },
    RomRegionDesc { name: "sub", total_size: 0x80000, fill_byte: 0xFF, entries: DASSAULT_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_GS },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: CHARS_GS },
    RomRegionDesc { name: "tiles1", total_size: 0x120000, fill_byte: 0x00, entries: TILES1_SHARED },
    RomRegionDesc { name: "tiles2", total_size: 0x200000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES1_SHARED,
    },
    RomRegionDesc { name: "sprites2", total_size: 0x80000, fill_byte: 0x00, entries: SPRITES2_GS },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_GS },
    RomRegionDesc { name: "oki2", total_size: 0x80000, fill_byte: 0x00, entries: OKI2_SHARED },
    RomRegionDesc { name: "proms", total_size: 0x1000, fill_byte: 0x00, entries: PROMS_SHARED },
];

static DASSAULT_DESC: RomSetDesc = RomSetDesc {
    shortname: "dassault",
    parent: Some("thndzone"),
    bios: None,
    description: "Desert Assault (US)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DASSAULT_SCREEN,
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DASSAULT_REGIONS,
};

// --- dassault4 ---

static DASSAULT4_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "gs01.a15",
        size: 0x20000,
        crc32: 0x8613_634d,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs03.a17",
        size: 0x20000,
        crc32: 0xea86_0bd4,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs00.a14",
        size: 0x20000,
        crc32: 0xb727_7175,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs02.a16",
        size: 0x20000,
        crc32: 0xcde3_1e35,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static DASSAULT4_SUB: &[RomEntry] = &[
    RomEntry {
        name: "gs10.a12",
        size: 0x20000,
        crc32: 0x285f_72a3,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs08.a9",
        size: 0x20000,
        crc32: 0x1669_1ede,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs11.a14",
        size: 0x20000,
        crc32: 0x80cb_23de,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gs09.a11",
        size: 0x20000,
        crc32: 0x0a8f_a7e1,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static DASSAULT4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: DASSAULT4_MAIN,
    },
    RomRegionDesc { name: "sub", total_size: 0x80000, fill_byte: 0xFF, entries: DASSAULT4_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_GS },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: CHARS_GS },
    RomRegionDesc { name: "tiles1", total_size: 0x120000, fill_byte: 0x00, entries: TILES1_SHARED },
    RomRegionDesc { name: "tiles2", total_size: 0x200000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES1_SHARED,
    },
    RomRegionDesc { name: "sprites2", total_size: 0x80000, fill_byte: 0x00, entries: SPRITES2_GS },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_GS },
    RomRegionDesc { name: "oki2", total_size: 0x80000, fill_byte: 0x00, entries: OKI2_SHARED },
    RomRegionDesc { name: "proms", total_size: 0x1000, fill_byte: 0x00, entries: PROMS_SHARED },
];

static DASSAULT4_DESC: RomSetDesc = RomSetDesc {
    shortname: "dassault4",
    parent: Some("thndzone"),
    bios: None,
    description: "Desert Assault (US 4 Players)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DASSAULT_SCREEN,
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DASSAULT4_REGIONS,
};

/// Static ROM set descriptors for the Thunder Zone / Desert Assault board family (6 sets).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &THNDZONE_DESC,
    &THNDZONEA_DESC,
    &THNDZONE4_DESC,
    &THNDZONEJ_DESC,
    &DASSAULT_DESC,
    &DASSAULT4_DESC,
];
