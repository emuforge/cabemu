//! Static ROM set manifests for all Tecmo / Tehkan 8-bit Z80 arcade boards
//! parsed from audited MAME `mame0289` BSD-3-Clause driver sources.
#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

// ============================================================================
// tecmo.cpp -> driver_id "tecmo" (15 sets)
// ============================================================================

static RYGAR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5.5p", size: 0x8000, crc32: 0x062CD55D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "cpu_5m.bin",
        size: 0x4000,
        crc32: 0x7AC5191B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu_5j.bin",
        size: 0x8000,
        crc32: 0xED76D606,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static RYGAR_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_4h.bin",
    size: 0x2000,
    crc32: 0xE4A2FA87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGAR_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_8k.bin",
    size: 0x8000,
    crc32: 0x4D482FB6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGAR_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6k.bin",
        size: 0x8000,
        crc32: 0xABA6DB9E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6j.bin",
        size: 0x8000,
        crc32: 0xAE1F2ED6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6h.bin",
        size: 0x8000,
        crc32: 0x46D9E7DF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6g.bin",
        size: 0x8000,
        crc32: 0x45839C9A,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGAR_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6p.bin",
        size: 0x8000,
        crc32: 0x9EAE5F8E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6o.bin",
        size: 0x8000,
        crc32: 0x5A10A396,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6n.bin",
        size: 0x8000,
        crc32: 0x7B12CF3F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6l.bin",
        size: 0x8000,
        crc32: 0x3CEA7EAA,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGAR_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6f.bin",
        size: 0x8000,
        crc32: 0x9840EDD8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6e.bin",
        size: 0x8000,
        crc32: 0xFF65E074,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6c.bin",
        size: 0x8000,
        crc32: 0x89868C85,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6b.bin",
        size: 0x8000,
        crc32: 0x35389A7B,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGAR_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_1f.bin",
    size: 0x4000,
    crc32: 0x3CC98C5A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGAR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGAR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: RYGAR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: RYGAR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGAR_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGAR_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGAR_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: RYGAR_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `rygar` (Rygar (US set 1)).
pub static ROM_RYGAR: RomSetDesc = RomSetDesc {
    shortname: "rygar",
    parent: None,
    bios: None,
    description: "Rygar (US set 1)",
    year: "1986",
    manufacturer: "Tecmo",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RYGAR_REGIONS,
};

static RYGAR2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5p.bin",
        size: 0x8000,
        crc32: 0x151FFC0B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu_5m.bin",
        size: 0x4000,
        crc32: 0x7AC5191B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu_5j.bin",
        size: 0x8000,
        crc32: 0xED76D606,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static RYGAR2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_4h.bin",
    size: 0x2000,
    crc32: 0xE4A2FA87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGAR2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_8k.bin",
    size: 0x8000,
    crc32: 0x4D482FB6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGAR2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6k.bin",
        size: 0x8000,
        crc32: 0xABA6DB9E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6j.bin",
        size: 0x8000,
        crc32: 0xAE1F2ED6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6h.bin",
        size: 0x8000,
        crc32: 0x46D9E7DF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6g.bin",
        size: 0x8000,
        crc32: 0x45839C9A,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGAR2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6p.bin",
        size: 0x8000,
        crc32: 0x9EAE5F8E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6o.bin",
        size: 0x8000,
        crc32: 0x5A10A396,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6n.bin",
        size: 0x8000,
        crc32: 0x7B12CF3F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6l.bin",
        size: 0x8000,
        crc32: 0x3CEA7EAA,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGAR2_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6f.bin",
        size: 0x8000,
        crc32: 0x9840EDD8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6e.bin",
        size: 0x8000,
        crc32: 0xFF65E074,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6c.bin",
        size: 0x8000,
        crc32: 0x89868C85,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6b.bin",
        size: 0x8000,
        crc32: 0x35389A7B,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGAR2_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_1f.bin",
    size: 0x4000,
    crc32: 0x3CC98C5A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGAR2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGAR2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: RYGAR2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: RYGAR2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGAR2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGAR2_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGAR2_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: RYGAR2_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `rygar2` (Rygar (US set 2)).
pub static ROM_RYGAR2: RomSetDesc = RomSetDesc {
    shortname: "rygar2",
    parent: Some("rygar"),
    bios: None,
    description: "Rygar (US set 2)",
    year: "1986",
    manufacturer: "Tecmo",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RYGAR2_REGIONS,
};

static RYGAR3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cpu_5p.bin",
        size: 0x8000,
        crc32: 0xE79C054A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu_5m.bin",
        size: 0x4000,
        crc32: 0x7AC5191B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu_5j.bin",
        size: 0x8000,
        crc32: 0xED76D606,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static RYGAR3_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_4h.bin",
    size: 0x2000,
    crc32: 0xE4A2FA87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGAR3_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_8k.bin",
    size: 0x8000,
    crc32: 0x4D482FB6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGAR3_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6k.bin",
        size: 0x8000,
        crc32: 0xABA6DB9E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6j.bin",
        size: 0x8000,
        crc32: 0xAE1F2ED6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6h.bin",
        size: 0x8000,
        crc32: 0x46D9E7DF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6g.bin",
        size: 0x8000,
        crc32: 0x45839C9A,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGAR3_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6p.bin",
        size: 0x8000,
        crc32: 0x9EAE5F8E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6o.bin",
        size: 0x8000,
        crc32: 0x5A10A396,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6n.bin",
        size: 0x8000,
        crc32: 0x7B12CF3F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6l.bin",
        size: 0x8000,
        crc32: 0x3CEA7EAA,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGAR3_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6f.bin",
        size: 0x8000,
        crc32: 0x9840EDD8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6e.bin",
        size: 0x8000,
        crc32: 0xFF65E074,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6c.bin",
        size: 0x8000,
        crc32: 0x89868C85,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6b.bin",
        size: 0x8000,
        crc32: 0x35389A7B,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGAR3_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_1f.bin",
    size: 0x4000,
    crc32: 0x3CC98C5A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGAR3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGAR3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: RYGAR3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: RYGAR3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGAR3_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGAR3_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGAR3_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: RYGAR3_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `rygar3` (Rygar (US set 3 Old Version)).
pub static ROM_RYGAR3: RomSetDesc = RomSetDesc {
    shortname: "rygar3",
    parent: Some("rygar"),
    bios: None,
    description: "Rygar (US set 3 Old Version)",
    year: "1986",
    manufacturer: "Tecmo",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RYGAR3_REGIONS,
};

static RYGARJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cpuj_5p.bin",
        size: 0x8000,
        crc32: 0xB39698BA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpuj_5m.bin",
        size: 0x4000,
        crc32: 0x3F180979,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpuj_5j.bin",
        size: 0x8000,
        crc32: 0x69E44E8F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static RYGARJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_4h.bin",
    size: 0x2000,
    crc32: 0xE4A2FA87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGARJ_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpuj_8k.bin",
    size: 0x8000,
    crc32: 0x45047707,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGARJ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6k.bin",
        size: 0x8000,
        crc32: 0xABA6DB9E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6j.bin",
        size: 0x8000,
        crc32: 0xAE1F2ED6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6h.bin",
        size: 0x8000,
        crc32: 0x46D9E7DF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6g.bin",
        size: 0x8000,
        crc32: 0x45839C9A,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGARJ_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6p.bin",
        size: 0x8000,
        crc32: 0x9EAE5F8E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6o.bin",
        size: 0x8000,
        crc32: 0x5A10A396,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6n.bin",
        size: 0x8000,
        crc32: 0x7B12CF3F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6l.bin",
        size: 0x8000,
        crc32: 0x3CEA7EAA,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGARJ_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6f.bin",
        size: 0x8000,
        crc32: 0x9840EDD8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6e.bin",
        size: 0x8000,
        crc32: 0xFF65E074,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6c.bin",
        size: 0x8000,
        crc32: 0x89868C85,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6b.bin",
        size: 0x8000,
        crc32: 0x35389A7B,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGARJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_1f.bin",
    size: 0x4000,
    crc32: 0x3CC98C5A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGARJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGARJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: RYGARJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: RYGARJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGARJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGARJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGARJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: RYGARJ_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `rygarj` (Argus no Senshi (Japan set 1)).
pub static ROM_RYGARJ: RomSetDesc = RomSetDesc {
    shortname: "rygarj",
    parent: Some("rygar"),
    bios: None,
    description: "Argus no Senshi (Japan set 1)",
    year: "1986",
    manufacturer: "Tecmo",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RYGARJ_REGIONS,
};

static RYGARJ2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5.5p", size: 0x8000, crc32: 0xC5D9AF81, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "4.5m",
        size: 0x4000,
        crc32: 0xAF5D4A2A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpuj_5j.bin",
        size: 0x8000,
        crc32: 0x69E44E8F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static RYGARJ2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_4h.bin",
    size: 0x2000,
    crc32: 0xE4A2FA87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGARJ2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpuj_8k.bin",
    size: 0x8000,
    crc32: 0x45047707,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGARJ2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6k.bin",
        size: 0x8000,
        crc32: 0xABA6DB9E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6j.bin",
        size: 0x8000,
        crc32: 0xAE1F2ED6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6h.bin",
        size: 0x8000,
        crc32: 0x46D9E7DF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6g.bin",
        size: 0x8000,
        crc32: 0x45839C9A,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGARJ2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6p.bin",
        size: 0x8000,
        crc32: 0x9EAE5F8E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6o.bin",
        size: 0x8000,
        crc32: 0x5A10A396,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6n.bin",
        size: 0x8000,
        crc32: 0x7B12CF3F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6l.bin",
        size: 0x8000,
        crc32: 0x3CEA7EAA,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGARJ2_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_6f.bin",
        size: 0x8000,
        crc32: 0x9840EDD8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6e.bin",
        size: 0x8000,
        crc32: 0xFF65E074,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6c.bin",
        size: 0x8000,
        crc32: 0x89868C85,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_6b.bin",
        size: 0x8000,
        crc32: 0x35389A7B,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static RYGARJ2_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cpu_1f.bin",
    size: 0x4000,
    crc32: 0x3CC98C5A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static RYGARJ2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGARJ2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: RYGARJ2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: RYGARJ2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGARJ2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGARJ2_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: RYGARJ2_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: RYGARJ2_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `rygarj2` (Argus no Senshi (Japan set 2)).
pub static ROM_RYGARJ2: RomSetDesc = RomSetDesc {
    shortname: "rygarj2",
    parent: Some("rygar"),
    bios: None,
    description: "Argus no Senshi (Japan set 2)",
    year: "1986",
    manufacturer: "Tecmo",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RYGARJ2_REGIONS,
};

static GEMINI_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "4-5s", size: 0x10000, crc32: 0xCE71E27A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5-6s",
        size: 0x10000,
        crc32: 0x216784A9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static GEMINI_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gw03-5h.rom",
    size: 0x8000,
    crc32: 0x9BC79596,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GEMINI_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gw02-3h.rom",
    size: 0x8000,
    crc32: 0x7ACC8D35,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GEMINI_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gw06-1c.rom",
        size: 0x10000,
        crc32: 0x4EA51631,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw07-1d.rom",
        size: 0x10000,
        crc32: 0xDA42637E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw08-1f.rom",
        size: 0x10000,
        crc32: 0x0B4E8D70,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw09-1h.rom",
        size: 0x10000,
        crc32: 0xB65C5E4C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static GEMINI_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gw10-1n.rom",
        size: 0x10000,
        crc32: 0x5E84CD4F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw11-2na.rom",
        size: 0x10000,
        crc32: 0x08B458E1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw12-2nb.rom",
        size: 0x10000,
        crc32: 0x229C9714,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw13-3n.rom",
        size: 0x10000,
        crc32: 0xC5DFAF47,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static GEMINI_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gw14-1r.rom",
        size: 0x10000,
        crc32: 0x9C10E5B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw15-2ra.rom",
        size: 0x10000,
        crc32: 0x4CD18CFA,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw16-2rb.rom",
        size: 0x10000,
        crc32: 0xF911C7BE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw17-3r.rom",
        size: 0x10000,
        crc32: 0x79A9CE25,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static GEMINI_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gw01-6a.rom",
    size: 0x8000,
    crc32: 0xD78AFA05,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GEMINI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: GEMINI_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GEMINI_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: GEMINI_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: GEMINI_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: GEMINI_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: GEMINI_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: GEMINI_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `gemini` (Gemini Wing (World)).
pub static ROM_GEMINI: RomSetDesc = RomSetDesc {
    shortname: "gemini",
    parent: None,
    bios: None,
    description: "Gemini Wing (World)",
    year: "1987",
    manufacturer: "Tecmo",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.6295,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GEMINI_REGIONS,
};

static GEMINIJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gw04-5s.rom",
        size: 0x10000,
        crc32: 0xFF9DE855,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw05-6s.rom",
        size: 0x10000,
        crc32: 0x5A6947A9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static GEMINIJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gw03-5h.rom",
    size: 0x8000,
    crc32: 0x9BC79596,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GEMINIJ_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gw02-3h.rom",
    size: 0x8000,
    crc32: 0x7ACC8D35,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GEMINIJ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gw06-1c.rom",
        size: 0x10000,
        crc32: 0x4EA51631,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw07-1d.rom",
        size: 0x10000,
        crc32: 0xDA42637E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw08-1f.rom",
        size: 0x10000,
        crc32: 0x0B4E8D70,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw09-1h.rom",
        size: 0x10000,
        crc32: 0xB65C5E4C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static GEMINIJ_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gw10-1n.rom",
        size: 0x10000,
        crc32: 0x5E84CD4F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw11-2na.rom",
        size: 0x10000,
        crc32: 0x08B458E1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw12-2nb.rom",
        size: 0x10000,
        crc32: 0x229C9714,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw13-3n.rom",
        size: 0x10000,
        crc32: 0xC5DFAF47,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static GEMINIJ_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gw14-1r.rom",
        size: 0x10000,
        crc32: 0x9C10E5B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw15-2ra.rom",
        size: 0x10000,
        crc32: 0x4CD18CFA,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw16-2rb.rom",
        size: 0x10000,
        crc32: 0xF911C7BE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw17-3r.rom",
        size: 0x10000,
        crc32: 0x79A9CE25,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static GEMINIJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gw01-6a.rom",
    size: 0x8000,
    crc32: 0xD78AFA05,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GEMINIJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: GEMINIJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GEMINIJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: GEMINIJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: GEMINIJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: GEMINIJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: GEMINIJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: GEMINIJ_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `geminij` (Gemini Wing (Japan)).
pub static ROM_GEMINIJ: RomSetDesc = RomSetDesc {
    shortname: "geminij",
    parent: Some("gemini"),
    bios: None,
    description: "Gemini Wing (Japan)",
    year: "1987",
    manufacturer: "Tecmo",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.6295,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GEMINIJ_REGIONS,
};

static GEMINIB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g-2.6d",
        size: 0x10000,
        crc32: 0xCD79C5B3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw05-6s.rom",
        size: 0x10000,
        crc32: 0x5A6947A9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static GEMINIB_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gw03-5h.rom",
    size: 0x8000,
    crc32: 0x9BC79596,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GEMINIB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gw02-3h.rom",
    size: 0x8000,
    crc32: 0x7ACC8D35,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GEMINIB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gw06-1c.rom",
        size: 0x10000,
        crc32: 0x4EA51631,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw07-1d.rom",
        size: 0x10000,
        crc32: 0xDA42637E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw08-1f.rom",
        size: 0x10000,
        crc32: 0x0B4E8D70,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw09-1h.rom",
        size: 0x10000,
        crc32: 0xB65C5E4C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static GEMINIB_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gw10-1n.rom",
        size: 0x10000,
        crc32: 0x5E84CD4F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw11-2na.rom",
        size: 0x10000,
        crc32: 0x08B458E1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw12-2nb.rom",
        size: 0x10000,
        crc32: 0x229C9714,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw13-3n.rom",
        size: 0x10000,
        crc32: 0xC5DFAF47,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static GEMINIB_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gw14-1r.rom",
        size: 0x10000,
        crc32: 0x9C10E5B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw15-2ra.rom",
        size: 0x10000,
        crc32: 0x4CD18CFA,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw16-2rb.rom",
        size: 0x10000,
        crc32: 0xF911C7BE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gw17-3r.rom",
        size: 0x10000,
        crc32: 0x79A9CE25,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static GEMINIB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: GEMINIB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GEMINIB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: GEMINIB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: GEMINIB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: GEMINIB_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: GEMINIB_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `geminib` (Gemini Wing (bootleg)).
pub static ROM_GEMINIB: RomSetDesc = RomSetDesc {
    shortname: "geminib",
    parent: Some("gemini"),
    bios: None,
    description: "Gemini Wing (bootleg)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.6295,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GEMINIB_REGIONS,
};

static SILKWORM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "4.5s", size: 0x10000, crc32: 0xA5277CCE, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5.6s",
        size: 0x10000,
        crc32: 0xA6C7BB51,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static SILKWORM_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "3.5j",
    size: 0x8000,
    crc32: 0xB589F587,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SILKWORM_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "2.3j",
    size: 0x8000,
    crc32: 0xE80A1CD9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SILKWORM_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6.1c", size: 0x10000, crc32: 0x1138D159, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "7.1d",
        size: 0x10000,
        crc32: 0xD96214F7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.1f",
        size: 0x10000,
        crc32: 0x0494B38E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.1h",
        size: 0x10000,
        crc32: 0x8CE3CDF5,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORM_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "10.1p",
        size: 0x10000,
        crc32: 0x8C7138BB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.12p",
        size: 0x10000,
        crc32: 0x6C03C476,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.2p",
        size: 0x10000,
        crc32: 0xBB0F568F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.3p",
        size: 0x10000,
        crc32: 0x773AD0A4,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORM_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "14.1s",
        size: 0x10000,
        crc32: 0x409DF64B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.12s",
        size: 0x10000,
        crc32: 0x6E4052C9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.2s",
        size: 0x10000,
        crc32: 0x9292ED63,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.3s",
        size: 0x10000,
        crc32: 0x3FA4563D,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORM_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.6b",
    size: 0x8000,
    crc32: 0x5B553644,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SILKWORM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SILKWORM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SILKWORM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SILKWORM_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORM_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORM_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORM_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SILKWORM_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `silkworm` (Silk Worm (World)).
pub static ROM_SILKWORM: RomSetDesc = RomSetDesc {
    shortname: "silkworm",
    parent: None,
    bios: None,
    description: "Silk Worm (World)",
    year: "1988",
    manufacturer: "Tecmo",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SILKWORM_REGIONS,
};

static SILKWORMJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "silkwormj.4",
        size: 0x10000,
        crc32: 0x6DF3DF22,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.5",
        size: 0x10000,
        crc32: 0xA6C7BB51,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "silkwormj.3",
    size: 0x8000,
    crc32: 0xB79848D0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SILKWORMJ_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "silkworm.2",
    size: 0x8000,
    crc32: 0xE80A1CD9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SILKWORMJ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "silkworm.6",
        size: 0x10000,
        crc32: 0x1138D159,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.7",
        size: 0x10000,
        crc32: 0xD96214F7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.8",
        size: 0x10000,
        crc32: 0x0494B38E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.9",
        size: 0x10000,
        crc32: 0x8CE3CDF5,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMJ_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "silkworm.10",
        size: 0x10000,
        crc32: 0x8C7138BB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.11",
        size: 0x10000,
        crc32: 0x6C03C476,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.12",
        size: 0x10000,
        crc32: 0xBB0F568F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.13",
        size: 0x10000,
        crc32: 0x773AD0A4,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMJ_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "silkworm.14",
        size: 0x10000,
        crc32: 0x409DF64B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.15",
        size: 0x10000,
        crc32: 0x6E4052C9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.16",
        size: 0x10000,
        crc32: 0x9292ED63,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.17",
        size: 0x10000,
        crc32: 0x3FA4563D,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "silkworm.1",
    size: 0x8000,
    crc32: 0x5B553644,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SILKWORMJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SILKWORMJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SILKWORMJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SILKWORMJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORMJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORMJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORMJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SILKWORMJ_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `silkwormj` (Silk Worm (Japan)).
pub static ROM_SILKWORMJ: RomSetDesc = RomSetDesc {
    shortname: "silkwormj",
    parent: Some("silkworm"),
    bios: None,
    description: "Silk Worm (Japan)",
    year: "1988",
    manufacturer: "Tecmo",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SILKWORMJ_REGIONS,
};

static SILKWORMP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "silkworm_pr4ma.4",
        size: 0x10000,
        crc32: 0x5E2A39CC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.5",
        size: 0x10000,
        crc32: 0xA6C7BB51,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMP_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "silkworm_sound.3",
    size: 0x8000,
    crc32: 0xC67C5644,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SILKWORMP_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sw.2",
    size: 0x8000,
    crc32: 0x1ACC54BE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SILKWORMP_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "silkworm.6",
        size: 0x10000,
        crc32: 0x1138D159,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.7",
        size: 0x10000,
        crc32: 0xD96214F7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.8",
        size: 0x10000,
        crc32: 0x0494B38E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.9",
        size: 0x10000,
        crc32: 0x8CE3CDF5,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMP_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "silkworm.10",
        size: 0x10000,
        crc32: 0x8C7138BB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.11",
        size: 0x10000,
        crc32: 0x6C03C476,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.12",
        size: 0x10000,
        crc32: 0xBB0F568F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.13",
        size: 0x10000,
        crc32: 0x773AD0A4,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMP_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "silkworm.14",
        size: 0x10000,
        crc32: 0x409DF64B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.15",
        size: 0x10000,
        crc32: 0x6E4052C9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.16",
        size: 0x10000,
        crc32: 0x9292ED63,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.17",
        size: 0x10000,
        crc32: 0x3FA4563D,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SILKWORMP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SILKWORMP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SILKWORMP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORMP_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORMP_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORMP_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `silkwormp` (Silk Worm (prototype)).
pub static ROM_SILKWORMP: RomSetDesc = RomSetDesc {
    shortname: "silkwormp",
    parent: Some("silkworm"),
    bios: None,
    description: "Silk Worm (prototype)",
    year: "1988",
    manufacturer: "Tecmo",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SILKWORMP_REGIONS,
};

static SILKWORMB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "e3.4", size: 0x10000, crc32: 0x3D86FD58, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "silkworm.5",
        size: 0x10000,
        crc32: 0xA6C7BB51,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMB_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e2.3",
    size: 0x8000,
    crc32: 0xB7A3FB80,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SILKWORMB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "silkworm.2",
    size: 0x8000,
    crc32: 0xE80A1CD9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SILKWORMB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "silkworm.6",
        size: 0x10000,
        crc32: 0x1138D159,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.7",
        size: 0x10000,
        crc32: 0xD96214F7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.8",
        size: 0x10000,
        crc32: 0x0494B38E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.9",
        size: 0x10000,
        crc32: 0x8CE3CDF5,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMB_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "silkworm.10",
        size: 0x10000,
        crc32: 0x8C7138BB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e10.11",
        size: 0x8000,
        crc32: 0xC0C4687D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "silkworm.12",
        size: 0x10000,
        crc32: 0xBB0F568F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e12.13",
        size: 0x8000,
        crc32: 0xFC472811,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMB_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "silkworm.14",
        size: 0x10000,
        crc32: 0x409DF64B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e14.15",
        size: 0x8000,
        crc32: 0xB02ACDB6,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e15.16",
        size: 0x8000,
        crc32: 0xCAF7B25E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e16.17",
        size: 0x8000,
        crc32: 0x7EC93873,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SILKWORMB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SILKWORMB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SILKWORMB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORMB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORMB_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORMB_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `silkwormb` (Silk Worm (bootleg, set 1)).
pub static ROM_SILKWORMB: RomSetDesc = RomSetDesc {
    shortname: "silkwormb",
    parent: Some("silkworm"),
    bios: None,
    description: "Silk Worm (bootleg, set 1)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SILKWORMB_REGIONS,
};

static SILKWORMB2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "280100_pc-4.4",
        size: 0x10000,
        crc32: 0xA10F2414,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "280100_pc-5.5",
        size: 0x10000,
        crc32: 0xA6C7BB51,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMB2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "280100_pc-3.3",
    size: 0x8000,
    crc32: 0x5A880DF9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SILKWORMB2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "280100_pc-2.2",
    size: 0x8000,
    crc32: 0xE80A1CD9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SILKWORMB2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "280100_pc-6.6",
        size: 0x10000,
        crc32: 0x1138D159,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "280100_pc-7.7",
        size: 0x10000,
        crc32: 0xD96214F7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "280100_pc-8.8",
        size: 0x10000,
        crc32: 0x0494B38E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "280100_pc-9.9",
        size: 0x10000,
        crc32: 0x8CE3CDF5,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMB2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "280100_pc-10.10",
        size: 0x10000,
        crc32: 0x8C7138BB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "280100_pc-11.11",
        size: 0x8000,
        crc32: 0xC0C4687D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "280100_pc-12.12",
        size: 0x10000,
        crc32: 0xBB0F568F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "280100_pc-13.13",
        size: 0x8000,
        crc32: 0xFC472811,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMB2_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "280100_pc-14.14",
        size: 0x10000,
        crc32: 0x409DF64B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "280100_pc-15.15",
        size: 0x8000,
        crc32: 0xB02ACDB6,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "280100_pc-16.16",
        size: 0x8000,
        crc32: 0xCAF7B25E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "280100_pc-17.17",
        size: 0x8000,
        crc32: 0x7EC93873,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static SILKWORMB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SILKWORMB2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SILKWORMB2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SILKWORMB2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORMB2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORMB2_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SILKWORMB2_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `silkwormb2` (Silk Worm (bootleg, set 2)).
pub static ROM_SILKWORMB2: RomSetDesc = RomSetDesc {
    shortname: "silkwormb2",
    parent: Some("silkworm"),
    bios: None,
    description: "Silk Worm (bootleg, set 2)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SILKWORMB2_REGIONS,
};

static BACKFIRT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "4.5s", size: 0x10000, crc32: 0x0AB3BD4D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5.6s",
        size: 0x10000,
        crc32: 0x150B6949,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static BACKFIRT_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "3.5j",
    size: 0x8000,
    crc32: 0xEB932B62,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BACKFIRT_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "2.3j",
    size: 0x8000,
    crc32: 0x08CE729F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BACKFIRT_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6.2c", size: 0x10000, crc32: 0xC8C25E45, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "7.2d",
        size: 0x10000,
        crc32: 0x25FB6A57,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.2e",
        size: 0x10000,
        crc32: 0x6BCCAC4E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.2h",
        size: 0x10000,
        crc32: 0x566A99B8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static BACKFIRT_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "10.1p",
        size: 0x10000,
        crc32: 0x8C7138BB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.2p",
        size: 0x10000,
        crc32: 0x6C03C476,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.3p",
        size: 0x10000,
        crc32: 0x0BC84B4B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.4p",
        size: 0x10000,
        crc32: 0xEC149EC3,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static BACKFIRT_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "14.1s",
        size: 0x10000,
        crc32: 0x409DF64B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.2s",
        size: 0x10000,
        crc32: 0x6E4052C9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.3s",
        size: 0x10000,
        crc32: 0x2B6CC20E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.4s",
        size: 0x10000,
        crc32: 0xAFEA5323,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static BACKFIRT_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.6b",
    size: 0x8000,
    crc32: 0x7D25AD01,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BACKFIRT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: BACKFIRT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: BACKFIRT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: BACKFIRT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BACKFIRT_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BACKFIRT_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BACKFIRT_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: BACKFIRT_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `backfirt` (Back Fire (Tecmo)).
pub static ROM_BACKFIRT: RomSetDesc = RomSetDesc {
    shortname: "backfirt",
    parent: None,
    bios: None,
    description: "Back Fire (Tecmo)",
    year: "1988",
    manufacturer: "Tecmo",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.6295,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BACKFIRT_REGIONS,
};

static BACKFIRTB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b5-e3.bin",
        size: 0x10000,
        crc32: 0x0AB3BD4D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b4-f3.bin",
        size: 0x10000,
        crc32: 0x150B6949,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static BACKFIRTB_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "b2-e10.bin",
    size: 0x8000,
    crc32: 0x9B2AC54F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BACKFIRTB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "b3-c10.bin",
    size: 0x8000,
    crc32: 0x08CE729F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BACKFIRTB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b6-c2.bin",
        size: 0x10000,
        crc32: 0xC8C25E45,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b7-d2.bin",
        size: 0x10000,
        crc32: 0x25FB6A57,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b8-e2.bin",
        size: 0x10000,
        crc32: 0x6BCCAC4E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b9-h2.bin",
        size: 0x10000,
        crc32: 0x566A99B8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static BACKFIRTB_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b13-p1.bin",
        size: 0x10000,
        crc32: 0x8C7138BB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b12-p2.bin",
        size: 0x10000,
        crc32: 0x6C03C476,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b11-p2.bin",
        size: 0x10000,
        crc32: 0x0BC84B4B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b10-p3.bin",
        size: 0x10000,
        crc32: 0xEC149EC3,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static BACKFIRTB_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b17-s1.bin",
        size: 0x10000,
        crc32: 0x409DF64B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b16-s2.bin",
        size: 0x10000,
        crc32: 0x6E4052C9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b15-s2.bin",
        size: 0x10000,
        crc32: 0x2B6CC20E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b14-s3.bin",
        size: 0x8000,
        crc32: 0x4D29637A,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static BACKFIRTB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: BACKFIRTB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: BACKFIRTB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: BACKFIRTB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BACKFIRTB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BACKFIRTB_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: BACKFIRTB_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `backfirtb` (Back Fire (Tecmo, bootleg)).
pub static ROM_BACKFIRTB: RomSetDesc = RomSetDesc {
    shortname: "backfirtb",
    parent: Some("backfirt"),
    bios: None,
    description: "Back Fire (Tecmo, bootleg)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "tecmo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.6295,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BACKFIRTB_REGIONS,
};

// ============================================================================
// bombjack.cpp -> driver_id "bombjack" (6 sets)
// ============================================================================

static BOMBJACK_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "09_j01b.bin",
        size: 0x2000,
        crc32: 0xC668DC30,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10_l01b.bin",
        size: 0x2000,
        crc32: 0x52A1E5FB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11_m01b.bin",
        size: 0x2000,
        crc32: 0xB68A062A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12_n01b.bin",
        size: 0x2000,
        crc32: 0x1D3ECEE5,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.1r",
        size: 0x2000,
        crc32: 0x70E0244D,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACK_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "01_h03t.3h",
    size: 0x2000,
    crc32: 0x8407917D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BOMBJACK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "03_e08t.bin",
        size: 0x1000,
        crc32: 0x9F0470D5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "04_h08t.bin",
        size: 0x1000,
        crc32: 0x81EC12E6,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "05_k08t.bin",
        size: 0x1000,
        crc32: 0xE87EC8B1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACK_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "06_l08t.bin",
        size: 0x2000,
        crc32: 0x51EEBD89,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "07_n08t.bin",
        size: 0x2000,
        crc32: 0x9DD98E9D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08_r08t.bin",
        size: 0x2000,
        crc32: 0x3155EE7D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACK_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "16_m07b.bin",
        size: 0x2000,
        crc32: 0x94694097,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15_l07b.bin",
        size: 0x2000,
        crc32: 0x013F58F2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14_j07b.bin",
        size: 0x2000,
        crc32: 0x101C858D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACK_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "02_p04t.bin",
        size: 0x1000,
        crc32: 0x398D4A02,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "02_p04t.bin",
        size: 0x1000,
        crc32: 0x398D4A02,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BOMBJACK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: BOMBJACK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: BOMBJACK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BOMBJACK_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BOMBJACK_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmaps",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BOMBJACK_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `bombjack` (Bomb Jack).
pub static ROM_BOMBJACK: RomSetDesc = RomSetDesc {
    shortname: "bombjack",
    parent: None,
    bios: None,
    description: "Bomb Jack",
    year: "1984",
    manufacturer: "Tehkan",
    driver_id: "bombjack",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BOMBJACK_REGIONS,
};

static BOMBJACK2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "09_j01b.bin",
        size: 0x2000,
        crc32: 0xC668DC30,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10_l01b.bin",
        size: 0x2000,
        crc32: 0x52A1E5FB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11_m01b.bin",
        size: 0x2000,
        crc32: 0xB68A062A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12_n01b.bin",
        size: 0x2000,
        crc32: 0x1D3ECEE5,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13_r01b.bin",
        size: 0x2000,
        crc32: 0xBCAFDD29,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACK2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "01_h03t.bin",
    size: 0x2000,
    crc32: 0x8407917D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BOMBJACK2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "03_e08t.bin",
        size: 0x1000,
        crc32: 0x9F0470D5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "04_h08t.bin",
        size: 0x1000,
        crc32: 0x81EC12E6,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "05_k08t.bin",
        size: 0x1000,
        crc32: 0xE87EC8B1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACK2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "06_l08t.bin",
        size: 0x2000,
        crc32: 0x51EEBD89,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "07_n08t.bin",
        size: 0x2000,
        crc32: 0x9DD98E9D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08_r08t.bin",
        size: 0x2000,
        crc32: 0x3155EE7D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACK2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "16_m07b.bin",
        size: 0x2000,
        crc32: 0x94694097,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15_l07b.bin",
        size: 0x2000,
        crc32: 0x013F58F2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14_j07b.bin",
        size: 0x2000,
        crc32: 0x101C858D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACK2_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "02_p04t.bin",
        size: 0x1000,
        crc32: 0x398D4A02,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "02_p04t.bin",
        size: 0x1000,
        crc32: 0x398D4A02,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACK2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BOMBJACK2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: BOMBJACK2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: BOMBJACK2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BOMBJACK2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BOMBJACK2_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmaps",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BOMBJACK2_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `bombjack2` (Bomb Jack (earlier)).
pub static ROM_BOMBJACK2: RomSetDesc = RomSetDesc {
    shortname: "bombjack2",
    parent: Some("bombjack"),
    bios: None,
    description: "Bomb Jack (earlier)",
    year: "1984",
    manufacturer: "Tehkan",
    driver_id: "bombjack",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BOMBJACK2_REGIONS,
};

static BOMBJACKT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9.1j", size: 0x4000, crc32: 0x4B59A3BB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "12.1n",
        size: 0x4000,
        crc32: 0x0A32506A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.1r",
        size: 0x2000,
        crc32: 0x964AC5C5,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACKT_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.6h",
    size: 0x2000,
    crc32: 0x8407917D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BOMBJACKT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "3.1e", size: 0x2000, crc32: 0x54E1DAC1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "4.1h",
        size: 0x2000,
        crc32: 0x05E428AB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.1k",
        size: 0x2000,
        crc32: 0xF282F29A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACKT_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6.1l", size: 0x2000, crc32: 0x51EEBD89, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "7.1n",
        size: 0x2000,
        crc32: 0x9DD98E9D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.1r",
        size: 0x2000,
        crc32: 0x3155EE7D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACKT_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "2.5n",
    size: 0x2000,
    crc32: 0xDE796158,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BOMBJACKT_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "16.7m", size: 0x2000, crc32: 0x94694097, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "15.7k",
        size: 0x2000,
        crc32: 0x013F58F2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.7j",
        size: 0x2000,
        crc32: 0x101C858D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACKT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BOMBJACKT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: BOMBJACKT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BOMBJACKT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BOMBJACKT_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmaps",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BOMBJACKT_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BOMBJACKT_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `bombjackt` (Bomb Jack (Tecfri, Spain)).
pub static ROM_BOMBJACKT: RomSetDesc = RomSetDesc {
    shortname: "bombjackt",
    parent: Some("bombjack"),
    bios: None,
    description: "Bomb Jack (Tecfri, Spain)",
    year: "1984",
    manufacturer: "Tehkan (Tecfri license)",
    driver_id: "bombjack",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BOMBJACKT_REGIONS,
};

static BOMBJACKBL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "09.bin",
        size: 0x2000,
        crc32: 0xC668DC30,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x2000,
        crc32: 0x52A1E5FB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x2000,
        crc32: 0xB68A062A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x2000,
        crc32: 0x0F4D0726,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x2000,
        crc32: 0x9740F99B,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACKBL_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "01.bin",
    size: 0x2000,
    crc32: 0x8407917D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BOMBJACKBL_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "03.bin",
        size: 0x1000,
        crc32: 0x9F0470D5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "04.bin",
        size: 0x1000,
        crc32: 0x81EC12E6,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "05.bin",
        size: 0x1000,
        crc32: 0xE87EC8B1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACKBL_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "06.bin",
        size: 0x2000,
        crc32: 0x51EEBD89,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "07.bin",
        size: 0x2000,
        crc32: 0x9DD98E9D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08.bin",
        size: 0x2000,
        crc32: 0x3155EE7D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACKBL_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "02.bin",
        size: 0x1000,
        crc32: 0x398D4A02,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "02.bin",
        size: 0x1000,
        crc32: 0x398D4A02,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACKBL_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "16.bin",
        size: 0x2000,
        crc32: 0x94694097,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x2000,
        crc32: 0x013F58F2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.bin",
        size: 0x2000,
        crc32: 0x101C858D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static BOMBJACKBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BOMBJACKBL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: BOMBJACKBL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: BOMBJACKBL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BOMBJACKBL_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmaps",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BOMBJACKBL_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BOMBJACKBL_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `bombjackbl` (Bomb Jack (bootleg)).
pub static ROM_BOMBJACKBL: RomSetDesc = RomSetDesc {
    shortname: "bombjackbl",
    parent: Some("bombjack"),
    bios: None,
    description: "Bomb Jack (bootleg)",
    year: "1985",
    manufacturer: "bootleg",
    driver_id: "bombjack",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BOMBJACKBL_REGIONS,
};

static CALORIE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr10072.1j",
        size: 0x4000,
        crc32: 0xADE792C1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10073.1k",
        size: 0x4000,
        crc32: 0xB53E109F,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10074.1m",
        size: 0x4000,
        crc32: 0xA08DA685,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static CALORIE_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "epr10075.4d",
    size: 0x4000,
    crc32: 0xCA547036,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CALORIE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr10082.5r",
        size: 0x2000,
        crc32: 0x5984EA44,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10081.4r",
        size: 0x2000,
        crc32: 0xE2D45DD8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10080.3r",
        size: 0x2000,
        crc32: 0x42EDFCFE,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static CALORIE_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr10078.7d",
        size: 0x4000,
        crc32: 0x5B8EECCE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10077.6d",
        size: 0x4000,
        crc32: 0x01BCB609,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10076.5d",
        size: 0x4000,
        crc32: 0xB1529782,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static CALORIE_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "epr10079.8d",
    size: 0x2000,
    crc32: 0x3C61A42C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CALORIE_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr10071.7m",
        size: 0x4000,
        crc32: 0x5F55527A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10070.7k",
        size: 0x4000,
        crc32: 0x97F35A23,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10069.7j",
        size: 0x4000,
        crc32: 0xC0C3DEAF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static CALORIE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CALORIE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: CALORIE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: CALORIE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: CALORIE_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmaps",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CALORIE_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: CALORIE_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `calorie` (Calorie Kun vs Moguranian).
pub static ROM_CALORIE: RomSetDesc = RomSetDesc {
    shortname: "calorie",
    parent: None,
    bios: None,
    description: "Calorie Kun vs Moguranian",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "bombjack",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: CALORIE_REGIONS,
};

static CALORIEB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "12.bin",
        size: 0x8000,
        crc32: 0xCF5FA69E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x8000,
        crc32: 0x52E7263F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10074.1m",
        size: 0x4000,
        crc32: 0xA08DA685,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static CALORIEB_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "epr10075.4d",
    size: 0x4000,
    crc32: 0xCA547036,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CALORIEB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr10082.5r",
        size: 0x2000,
        crc32: 0x5984EA44,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10081.4r",
        size: 0x2000,
        crc32: 0xE2D45DD8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10080.3r",
        size: 0x2000,
        crc32: 0x42EDFCFE,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static CALORIEB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr10078.7d",
        size: 0x4000,
        crc32: 0x5B8EECCE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10077.6d",
        size: 0x4000,
        crc32: 0x01BCB609,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10076.5d",
        size: 0x4000,
        crc32: 0xB1529782,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static CALORIEB_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "epr10079.8d",
    size: 0x2000,
    crc32: 0x3C61A42C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CALORIEB_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr10071.7m",
        size: 0x4000,
        crc32: 0x5F55527A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10070.7k",
        size: 0x4000,
        crc32: 0x97F35A23,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10069.7j",
        size: 0x4000,
        crc32: 0xC0C3DEAF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static CALORIEB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: CALORIEB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: CALORIEB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: CALORIEB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: CALORIEB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmaps",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CALORIEB_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: CALORIEB_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `calorieb` (Calorie Kun vs Moguranian (bootleg)).
pub static ROM_CALORIEB: RomSetDesc = RomSetDesc {
    shortname: "calorieb",
    parent: Some("calorie"),
    bios: None,
    description: "Calorie Kun vs Moguranian (bootleg)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "bombjack",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: CALORIEB_REGIONS,
};

// ============================================================================
// solomon.cpp -> driver_id "solomon" (2 sets)
// ============================================================================

static SOLOMON_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6.3f", size: 0x4000, crc32: 0x645EB0F3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "7.3h",
        size: 0x8000,
        crc32: 0x1BF5C482,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.3jk",
        size: 0x8000,
        crc32: 0x0A6CDEFC,
        offset: 0xF000,
        flags: RomFlags::NONE,
    },
];
static SOLOMON_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.3jk",
    size: 0x4000,
    crc32: 0xFA6E562E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLOMON_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "12.3t", size: 0x8000, crc32: 0xB371291C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "11.3r",
        size: 0x8000,
        crc32: 0x6F94D2AF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static SOLOMON_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "10.3p", size: 0x8000, crc32: 0x8310C2A1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "9.3m",
        size: 0x8000,
        crc32: 0xAB7E6C42,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static SOLOMON_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2.5lm", size: 0x4000, crc32: 0x80FA2BE3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "3.6lm",
        size: 0x4000,
        crc32: 0x236106B4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.7lm",
        size: 0x4000,
        crc32: 0x088FE5D9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.8lm",
        size: 0x4000,
        crc32: 0x8366232A,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static SOLOMON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x17000,
        fill_byte: 0x00,
        entries: SOLOMON_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SOLOMON_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SOLOMON_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SOLOMON_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SOLOMON_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `solomon` (Solomon's Key (US)).
pub static ROM_SOLOMON: RomSetDesc = RomSetDesc {
    shortname: "solomon",
    parent: None,
    bios: None,
    description: "Solomon's Key (US)",
    year: "1986",
    manufacturer: "Tecmo",
    driver_id: "solomon",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SOLOMON_REGIONS,
};

static SOLOMONJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "slmn_06.bin",
        size: 0x4000,
        crc32: 0xE4D421FF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "slmn_07.bin",
        size: 0x8000,
        crc32: 0xD52D7E38,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "slmn_08.bin",
        size: 0x1000,
        crc32: 0xB924D162,
        offset: 0xF000,
        flags: RomFlags::NONE,
    },
];
static SOLOMONJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "slmn_01.bin",
    size: 0x4000,
    crc32: 0xFA6E562E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SOLOMONJ_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "slmn_12.bin",
        size: 0x8000,
        crc32: 0xAA26DFCB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "slmn_11.bin",
        size: 0x8000,
        crc32: 0x6F94D2AF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static SOLOMONJ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "slmn_10.bin",
        size: 0x8000,
        crc32: 0x8310C2A1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "slmn_09.bin",
        size: 0x8000,
        crc32: 0xAB7E6C42,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static SOLOMONJ_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "slmn_02.bin",
        size: 0x4000,
        crc32: 0x80FA2BE3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "slmn_03.bin",
        size: 0x4000,
        crc32: 0x236106B4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "slmn_04.bin",
        size: 0x4000,
        crc32: 0x088FE5D9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "slmn_05.bin",
        size: 0x4000,
        crc32: 0x8366232A,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static SOLOMONJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SOLOMONJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SOLOMONJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SOLOMONJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SOLOMONJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SOLOMONJ_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `solomonj` (Solomon no Kagi (Japan)).
pub static ROM_SOLOMONJ: RomSetDesc = RomSetDesc {
    shortname: "solomonj",
    parent: Some("solomon"),
    bios: None,
    description: "Solomon no Kagi (Japan)",
    year: "1986",
    manufacturer: "Tecmo",
    driver_id: "solomon",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SOLOMONJ_REGIONS,
};

// ============================================================================
// tehkanwc.cpp -> driver_id "tehkanwc" (9 sets)
// ============================================================================

static TEHKANWC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "twc-1.bin",
        size: 0x4000,
        crc32: 0x34D6D5FF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "twc-2.bin",
        size: 0x4000,
        crc32: 0x7017A221,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "twc-3.bin",
        size: 0x4000,
        crc32: 0x8B662902,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWC_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "twc-4.bin",
    size: 0x8000,
    crc32: 0x70A9F883,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "twc-6.bin",
    size: 0x4000,
    crc32: 0xE3112BE2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWC_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "twc-12.bin",
    size: 0x4000,
    crc32: 0xA9E274F8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWC_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "twc-8.bin",
        size: 0x8000,
        crc32: 0x055A5264,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "twc-7.bin",
        size: 0x8000,
        crc32: 0x59FAEBE7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWC_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "twc-11.bin",
        size: 0x8000,
        crc32: 0x669389FC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "twc-9.bin",
        size: 0x8000,
        crc32: 0x347EF108,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWC_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "twc-5.bin",
    size: 0x4000,
    crc32: 0x444B5544,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TEHKANWC_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWC_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWC_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: TEHKANWC_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `tehkanwc` (Tehkan World Cup (set 1)).
pub static ROM_TEHKANWC: RomSetDesc = RomSetDesc {
    shortname: "tehkanwc",
    parent: None,
    bios: None,
    description: "Tehkan World Cup (set 1)",
    year: "1985",
    manufacturer: "Tehkan",
    driver_id: "tehkanwc",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: TEHKANWC_REGIONS,
};

static TEHKANWCB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "e-1.3-18.ic32",
        size: 0x4000,
        crc32: 0xAC9D851B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e-2.3-17.ic31",
        size: 0x4000,
        crc32: 0x65B53D99,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e-3.3-15.ic30",
        size: 0x4000,
        crc32: 0x12064BFC,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWCB_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e-4.9-17.ic100",
    size: 0x8000,
    crc32: 0x70A9F883,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e-6.8-3.ic83",
    size: 0x4000,
    crc32: 0xE3112BE2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e-12.8c.ic233",
    size: 0x4000,
    crc32: 0xA9E274F8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCB_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "e-8.5n.ic191",
        size: 0x8000,
        crc32: 0x055A5264,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e-7.5r.ic193",
        size: 0x8000,
        crc32: 0x59FAEBE7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWCB_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "e-11.8k.ic238",
        size: 0x8000,
        crc32: 0x669389FC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e-9.8n.ic240",
        size: 0x8000,
        crc32: 0x347EF108,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWCB_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e-5.4-3.ic35",
    size: 0x4000,
    crc32: 0x444B5544,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TEHKANWCB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCB_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCB_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: TEHKANWCB_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `tehkanwcb` (Tehkan World Cup (set 2, bootleg?)).
pub static ROM_TEHKANWCB: RomSetDesc = RomSetDesc {
    shortname: "tehkanwcb",
    parent: Some("tehkanwc"),
    bios: None,
    description: "Tehkan World Cup (set 2, bootleg?)",
    year: "1985",
    manufacturer: "Tehkan",
    driver_id: "tehkanwc",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: TEHKANWCB_REGIONS,
};

static TEHKANWCC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "e1.bin",
        size: 0x4000,
        crc32: 0x7AAADDEF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e2.bin",
        size: 0x4000,
        crc32: 0x65B53D99,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e3.bin",
        size: 0x4000,
        crc32: 0x12064BFC,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWCC_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e4.bin",
    size: 0x8000,
    crc32: 0x70A9F883,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e6.bin",
    size: 0x4000,
    crc32: 0xE3112BE2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCC_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e12.bin",
    size: 0x4000,
    crc32: 0xA9E274F8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCC_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "e8.bin",
        size: 0x8000,
        crc32: 0x055A5264,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e7.bin",
        size: 0x8000,
        crc32: 0x59FAEBE7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWCC_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "e11.bin",
        size: 0x8000,
        crc32: 0x669389FC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e9.bin",
        size: 0x8000,
        crc32: 0x347EF108,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWCC_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "e5.bin",
    size: 0x4000,
    crc32: 0x444B5544,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TEHKANWCC_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCC_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCC_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: TEHKANWCC_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `tehkanwcc` (Tehkan World Cup (set 3, bootleg)).
pub static ROM_TEHKANWCC: RomSetDesc = RomSetDesc {
    shortname: "tehkanwcc",
    parent: Some("tehkanwc"),
    bios: None,
    description: "Tehkan World Cup (set 3, bootleg)",
    year: "1985",
    manufacturer: "bootleg",
    driver_id: "tehkanwc",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: TEHKANWCC_REGIONS,
};

static TEHKANWCD_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x4000, crc32: 0x2218D00F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x4000,
        crc32: 0xDBB39858,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x4000,
        crc32: 0x9C69C64A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWCD_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "4.bin",
    size: 0x8000,
    crc32: 0x19533319,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCD_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "twc-6.bin",
    size: 0x4000,
    crc32: 0xE3112BE2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCD_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "twc-12.bin",
    size: 0x4000,
    crc32: 0xA9E274F8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCD_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "twc-8.bin",
        size: 0x8000,
        crc32: 0x055A5264,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "twc-7.bin",
        size: 0x8000,
        crc32: 0x59FAEBE7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWCD_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "twc-11.bin",
        size: 0x8000,
        crc32: 0x669389FC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "twc-9.bin",
        size: 0x8000,
        crc32: 0x347EF108,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWCD_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "twc-5.bin",
    size: 0x4000,
    crc32: 0x444B5544,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCD_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCD_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCD_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TEHKANWCD_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCD_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCD_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: TEHKANWCD_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `tehkanwcd` (Tehkan World Cup (set 4, earlier)).
pub static ROM_TEHKANWCD: RomSetDesc = RomSetDesc {
    shortname: "tehkanwcd",
    parent: Some("tehkanwc"),
    bios: None,
    description: "Tehkan World Cup (set 4, earlier)",
    year: "1985",
    manufacturer: "Tehkan",
    driver_id: "tehkanwc",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: TEHKANWCD_REGIONS,
};

static TEHKANWCH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "worldcup_3.bin",
        size: 0x4000,
        crc32: 0xDD3F789B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "worldcup_2.bin",
        size: 0x4000,
        crc32: 0x7017A221,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "worldcup_1.bin",
        size: 0x4000,
        crc32: 0x8B662902,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWCH_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "worldcup_6.bin",
    size: 0x8000,
    crc32: 0x70A9F883,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCH_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "worldcup_5.bin",
    size: 0x4000,
    crc32: 0xE3112BE2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCH_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "worldcup_9.bin",
    size: 0x4000,
    crc32: 0xA9E274F8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCH_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "worldcup_7.bin",
        size: 0x8000,
        crc32: 0x055A5264,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "worldcup_8.bin",
        size: 0x8000,
        crc32: 0x59FAEBE7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWCH_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "worldcup_10.bin",
        size: 0x8000,
        crc32: 0x669389FC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "worldcup_11.bin",
        size: 0x8000,
        crc32: 0x4EA7586F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEHKANWCH_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "worldcup_4.bin",
    size: 0x4000,
    crc32: 0x444B5544,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEHKANWCH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TEHKANWCH_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCH_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEHKANWCH_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: TEHKANWCH_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `tehkanwch` (Tehkan World Cup (1986 year hack)).
pub static ROM_TEHKANWCH: RomSetDesc = RomSetDesc {
    shortname: "tehkanwch",
    parent: Some("tehkanwc"),
    bios: None,
    description: "Tehkan World Cup (1986 year hack)",
    year: "1986",
    manufacturer: "hack",
    driver_id: "tehkanwc",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: TEHKANWCH_REGIONS,
};

static GRIDIRON_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gfight1.bin",
        size: 0x4000,
        crc32: 0x51612741,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfight2.bin",
        size: 0x4000,
        crc32: 0xA678DB48,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfight3.bin",
        size: 0x4000,
        crc32: 0x8C227C33,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static GRIDIRON_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gfight4.bin",
    size: 0x4000,
    crc32: 0x8821415F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GRIDIRON_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gfight5.bin",
    size: 0x4000,
    crc32: 0x92CA3C07,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GRIDIRON_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gfight7.bin",
    size: 0x4000,
    crc32: 0x04390CCA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GRIDIRON_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gfight8.bin",
        size: 0x4000,
        crc32: 0x5DE6A70F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfight9.bin",
        size: 0x4000,
        crc32: 0xEAC9DC16,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfight10.bin",
        size: 0x4000,
        crc32: 0x61D0690F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static GRIDIRON_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gfight11.bin",
        size: 0x4000,
        crc32: 0x80B09C03,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfight12.bin",
        size: 0x4000,
        crc32: 0x1B615EAE,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static GRIDIRON_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gfight6.bin",
    size: 0x4000,
    crc32: 0xD05D463D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GRIDIRON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GRIDIRON_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GRIDIRON_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GRIDIRON_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GRIDIRON_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GRIDIRON_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GRIDIRON_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: GRIDIRON_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `gridiron` (Gridiron Fight (World)).
pub static ROM_GRIDIRON: RomSetDesc = RomSetDesc {
    shortname: "gridiron",
    parent: None,
    bios: None,
    description: "Gridiron Fight (World)",
    year: "1985",
    manufacturer: "Tehkan",
    driver_id: "tehkanwc",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: GRIDIRON_REGIONS,
};

static AAFOOTB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.3a", size: 0x4000, crc32: 0xEF88D54B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.3b",
        size: 0x4000,
        crc32: 0x80C72AB4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.3c",
        size: 0x4000,
        crc32: 0xE19B8779,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static AAFOOTB_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "4.9c",
    size: 0x8000,
    crc32: 0xE4D6522E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AAFOOTB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6.9p",
    size: 0x4000,
    crc32: 0x92CA3C07,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AAFOOTB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "10.8t",
    size: 0x4000,
    crc32: 0x04390CCA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AAFOOTB_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "8.5h", size: 0x8000, crc32: 0x39D6F81E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "7.5d",
        size: 0x8000,
        crc32: 0x9AFAED21,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static AAFOOTB_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "9.8m",
    size: 0x8000,
    crc32: 0x7F62EAFA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AAFOOTB_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "5.4p",
    size: 0x4000,
    crc32: 0xD05D463D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AAFOOTB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AAFOOTB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AAFOOTB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AAFOOTB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: AAFOOTB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AAFOOTB_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AAFOOTB_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: AAFOOTB_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `aafootb` (All American Football (Tecmo, Japan)).
pub static ROM_AAFOOTB: RomSetDesc = RomSetDesc {
    shortname: "aafootb",
    parent: Some("gridiron"),
    bios: None,
    description: "All American Football (Tecmo, Japan)",
    year: "1987",
    manufacturer: "Tecmo",
    driver_id: "tehkanwc",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: AAFOOTB_REGIONS,
};

static TEEDOFF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1_m5m27c128_dip28.4a",
        size: 0x4000,
        crc32: 0x0E18F6EE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2_m5m27c128_dip28.4b",
        size: 0x4000,
        crc32: 0x70635A77,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3_m5m27c128_dip28.4d",
        size: 0x4000,
        crc32: 0x2C765DEF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEEDOFF_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "4_hn27256g@dip28.9c",
    size: 0x8000,
    crc32: 0xA21315BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEEDOFF_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6_m5m27c128_dip28.8r",
    size: 0x4000,
    crc32: 0xF87A43F5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEEDOFF_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "12_m5m27c128_dip28.8u",
    size: 0x4000,
    crc32: 0x4F44622C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEEDOFF_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "8_hn27256g_dip28.5j",
        size: 0x8000,
        crc32: 0x363BD1BA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7_hn27256g_dip28.5e",
        size: 0x8000,
        crc32: 0x6583FA5B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEEDOFF_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "11_hn27256g_dip28.8m",
        size: 0x8000,
        crc32: 0x1EC00CB5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9_hn27256g_dip28.8j",
        size: 0x8000,
        crc32: 0xA14347F0,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEEDOFF_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "5_m5m27c256k_dip28.4r",
    size: 0x8000,
    crc32: 0x90141093,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEEDOFF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEEDOFF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEEDOFF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEEDOFF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TEEDOFF_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEEDOFF_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEEDOFF_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: TEEDOFF_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `teedoff` (Tee'd Off (World)).
pub static ROM_TEEDOFF: RomSetDesc = RomSetDesc {
    shortname: "teedoff",
    parent: None,
    bios: None,
    description: "Tee'd Off (World)",
    year: "1987",
    manufacturer: "Tecmo",
    driver_id: "tehkanwc",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: TEEDOFF_REGIONS,
};

static TEEDOFFJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "to-1.4a",
        size: 0x4000,
        crc32: 0xCC2AEBC5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "to-2.4b",
        size: 0x4000,
        crc32: 0xF7C9F138,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "to-3.4d",
        size: 0x4000,
        crc32: 0xA0F0A6DA,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEEDOFFJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "to-4.9c",
    size: 0x8000,
    crc32: 0xE922CBD2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEEDOFFJ_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "to-6.8r",
    size: 0x4000,
    crc32: 0xD8DFE1C8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEEDOFFJ_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "12_m5m27c128_dip28.8u",
    size: 0x4000,
    crc32: 0x4F44622C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEEDOFFJ_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "8_hn27256g_dip28.5j",
        size: 0x8000,
        crc32: 0x363BD1BA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7_hn27256g_dip28.5e",
        size: 0x8000,
        crc32: 0x6583FA5B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEEDOFFJ_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "11_hn27256g_dip28.8m",
        size: 0x8000,
        crc32: 0x1EC00CB5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9_hn27256g_dip28.8j",
        size: 0x8000,
        crc32: 0xA14347F0,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static TEEDOFFJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "to-5.4r",
    size: 0x8000,
    crc32: 0xE5E4246B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TEEDOFFJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEEDOFFJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEEDOFFJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEEDOFFJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TEEDOFFJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEEDOFFJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TEEDOFFJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: TEEDOFFJ_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `teedoffj` (Tee'd Off (Japan)).
pub static ROM_TEEDOFFJ: RomSetDesc = RomSetDesc {
    shortname: "teedoffj",
    parent: Some("teedoff"),
    bios: None,
    description: "Tee'd Off (Japan)",
    year: "1986",
    manufacturer: "Tecmo",
    driver_id: "tehkanwc",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: TEEDOFFJ_REGIONS,
};

// ============================================================================
// senjyo.cpp -> driver_id "senjyo" (8 sets)
// ============================================================================

static SENJYO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "08m_05t.bin",
        size: 0x2000,
        crc32: 0xB1F3544D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08k_04t.bin",
        size: 0x2000,
        crc32: 0xE34468A8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08j_03t.bin",
        size: 0x2000,
        crc32: 0xC33AEDEE,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08f_02t.bin",
        size: 0x2000,
        crc32: 0x0EF4DB9E,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];
static SENJYO_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "02h_01t.bin",
    size: 0x2000,
    crc32: 0xC1C24455,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SENJYO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "08h_08b.bin",
        size: 0x1000,
        crc32: 0x0C875994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08f_07b.bin",
        size: 0x1000,
        crc32: 0x497BEA8E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08d_06b.bin",
        size: 0x1000,
        crc32: 0x4EF69B00,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static SENJYO_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "05n_16m.bin",
        size: 0x1000,
        crc32: 0x0D3E00FB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "05k_15m.bin",
        size: 0x2000,
        crc32: 0x93442213,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static SENJYO_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "07n_18m.bin",
        size: 0x1000,
        crc32: 0xD50FCED3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "07k_17m.bin",
        size: 0x2000,
        crc32: 0x10C3A5F0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static SENJYO_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "09n_20m.bin",
        size: 0x1000,
        crc32: 0x54CB8126,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "09k_19m.bin",
        size: 0x2000,
        crc32: 0x373E047C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static SENJYO_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "08p_13b.bin",
        size: 0x2000,
        crc32: 0x40127EFD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08s_14b.bin",
        size: 0x2000,
        crc32: 0x42648FFA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08m_11b.bin",
        size: 0x2000,
        crc32: 0xCCC4680B,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08n_12b.bin",
        size: 0x2000,
        crc32: 0x742FAFED,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08j_09b.bin",
        size: 0x2000,
        crc32: 0x1EE63B5C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08k_10b.bin",
        size: 0x2000,
        crc32: 0xA9F41EC9,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static SENJYO_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "07b.bin",
    size: 0x20,
    crc32: 0x68DB8300,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SENJYO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SENJYO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SENJYO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: SENJYO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: SENJYO_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: SENJYO_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles3",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: SENJYO_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: SENJYO_REG_6_ENTRIES,
    },
    RomRegionDesc { name: "dac", total_size: 0x20, fill_byte: 0x00, entries: SENJYO_REG_7_ENTRIES },
];
/// ROM set descriptor for `senjyo` (Senjyo).
pub static ROM_SENJYO: RomSetDesc = RomSetDesc {
    shortname: "senjyo",
    parent: None,
    bios: None,
    description: "Senjyo",
    year: "1983",
    manufacturer: "Tehkan",
    driver_id: "senjyo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SENJYO_REGIONS,
};

static STARFORC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "3.3p", size: 0x4000, crc32: 0x8BA27691, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.3mn",
        size: 0x4000,
        crc32: 0x0FC4D2D6,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static STARFORC_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.3hj",
    size: 0x2000,
    crc32: 0x2735BB22,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STARFORC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7.2fh", size: 0x1000, crc32: 0xF4803339, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "8.3fh",
        size: 0x1000,
        crc32: 0x96979684,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.3fh",
        size: 0x1000,
        crc32: 0xEEAD1D5C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static STARFORC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "15.10jk",
        size: 0x2000,
        crc32: 0xC3BDA12F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.9jk",
        size: 0x2000,
        crc32: 0x9E9384FE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.8jk",
        size: 0x2000,
        crc32: 0x84603285,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static STARFORC_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "12.10de",
        size: 0x2000,
        crc32: 0xFDD9E38B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.9de",
        size: 0x2000,
        crc32: 0x668AEA14,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.8de",
        size: 0x2000,
        crc32: 0xC62A19C1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static STARFORC_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "18.10pq",
        size: 0x1000,
        crc32: 0x6455C3AD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.9pq",
        size: 0x1000,
        crc32: 0x68C60D0F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.8pq",
        size: 0x1000,
        crc32: 0xCE20B469,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static STARFORC_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6.10lm",
        size: 0x4000,
        crc32: 0x5468A21D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.9lm",
        size: 0x4000,
        crc32: 0xF71717F8,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.8lm",
        size: 0x4000,
        crc32: 0xDD9D68A4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static STARFORC_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "07b.bin",
    size: 0x20,
    crc32: 0x68DB8300,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STARFORC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: STARFORC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: STARFORC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: STARFORC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: STARFORC_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: STARFORC_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles3",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: STARFORC_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: STARFORC_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "dac",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STARFORC_REG_7_ENTRIES,
    },
];
/// ROM set descriptor for `starforc` (Star Force).
pub static ROM_STARFORC: RomSetDesc = RomSetDesc {
    shortname: "starforc",
    parent: None,
    bios: None,
    description: "Star Force",
    year: "1984",
    manufacturer: "Tehkan",
    driver_id: "senjyo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: STARFORC_REGIONS,
};

static STARFORCE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "starfore.005",
        size: 0x2000,
        crc32: 0x825F7EBE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "starfore.004",
        size: 0x2000,
        crc32: 0xFBCECB65,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "starfore.003",
        size: 0x2000,
        crc32: 0x9F8013B9,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "starfore.002",
        size: 0x2000,
        crc32: 0xF8111EBA,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];
static STARFORCE_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.3hj",
    size: 0x2000,
    crc32: 0x2735BB22,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STARFORCE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7.2fh", size: 0x1000, crc32: 0xF4803339, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "8.3fh",
        size: 0x1000,
        crc32: 0x96979684,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.3fh",
        size: 0x1000,
        crc32: 0xEEAD1D5C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static STARFORCE_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "15.10jk",
        size: 0x2000,
        crc32: 0xC3BDA12F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.9jk",
        size: 0x2000,
        crc32: 0x9E9384FE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.8jk",
        size: 0x2000,
        crc32: 0x84603285,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static STARFORCE_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "12.10de",
        size: 0x2000,
        crc32: 0xFDD9E38B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.9de",
        size: 0x2000,
        crc32: 0x668AEA14,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.8de",
        size: 0x2000,
        crc32: 0xC62A19C1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static STARFORCE_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "18.10pq",
        size: 0x1000,
        crc32: 0x6455C3AD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.9pq",
        size: 0x1000,
        crc32: 0x68C60D0F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.8pq",
        size: 0x1000,
        crc32: 0xCE20B469,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static STARFORCE_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6.10lm",
        size: 0x4000,
        crc32: 0x5468A21D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.9lm",
        size: 0x4000,
        crc32: 0xF71717F8,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.8lm",
        size: 0x4000,
        crc32: 0xDD9D68A4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static STARFORCE_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "07b.bin",
    size: 0x20,
    crc32: 0x68DB8300,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STARFORCE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: STARFORCE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: STARFORCE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: STARFORCE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: STARFORCE_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: STARFORCE_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles3",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: STARFORCE_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: STARFORCE_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "dac",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STARFORCE_REG_7_ENTRIES,
    },
];
/// ROM set descriptor for `starforce` (Star Force (encrypted, set 1)).
pub static ROM_STARFORCE: RomSetDesc = RomSetDesc {
    shortname: "starforce",
    parent: Some("starforc"),
    bios: None,
    description: "Star Force (encrypted, set 1)",
    year: "1984",
    manufacturer: "Tehkan",
    driver_id: "senjyo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: STARFORCE_REGIONS,
};

static STARFORCB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a2.8m", size: 0x2000, crc32: 0xE81E8B7D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "a3.8k",
        size: 0x2000,
        crc32: 0x7E98F0AB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a4.8j",
        size: 0x2000,
        crc32: 0x285BC599,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a5.8f",
        size: 0x2000,
        crc32: 0x74D328B1,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];
static STARFORCB_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "a0.2e",
    size: 0x2000,
    crc32: 0x5AB0E2FA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STARFORCB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "b8.8h", size: 0x1000, crc32: 0xF4803339, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b7.8f",
        size: 0x1000,
        crc32: 0x96979684,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b6.8d",
        size: 0x1000,
        crc32: 0xEEAD1D5C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static STARFORCB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "c17.8a",
        size: 0x2000,
        crc32: 0xC3BDA12F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c16.7a",
        size: 0x2000,
        crc32: 0x9E9384FE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c15.6a",
        size: 0x2000,
        crc32: 0x84603285,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static STARFORCB_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "c20.8k",
        size: 0x2000,
        crc32: 0xFDD9E38B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c19.7k",
        size: 0x2000,
        crc32: 0x668AEA14,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c18.6k",
        size: 0x2000,
        crc32: 0xC62A19C1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static STARFORCB_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "c5.8n", size: 0x1000, crc32: 0x6455C3AD, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "c4.7n",
        size: 0x1000,
        crc32: 0x68C60D0F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c3.6n",
        size: 0x1000,
        crc32: 0xCE20B469,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static STARFORCB_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b13.8p",
        size: 0x2000,
        crc32: 0x1CFC88A8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b14.8r",
        size: 0x2000,
        crc32: 0x902060B4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b11.8m",
        size: 0x2000,
        crc32: 0x7676B970,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b12.8n",
        size: 0x2000,
        crc32: 0x6F4A5D67,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b9.8j",
        size: 0x2000,
        crc32: 0xE7D51959,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b10.8l",
        size: 0x2000,
        crc32: 0x6EA27BEC,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static STARFORCB_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "a18s030.7b",
    size: 0x20,
    crc32: 0x68DB8300,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STARFORCB_REG_8_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tbp21s10n.bin",
        size: 0x100,
        crc32: 0xA439A677,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tbp18s030n.bin",
        size: 0x20,
        crc32: 0xD74EB481,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static STARFORCB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: STARFORCB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: STARFORCB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: STARFORCB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: STARFORCB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: STARFORCB_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles3",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: STARFORCB_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: STARFORCB_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "dac",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STARFORCB_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "decryption_proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: STARFORCB_REG_8_ENTRIES,
    },
];
/// ROM set descriptor for `starforcb` (Star Force (encrypted, bootleg)).
pub static ROM_STARFORCB: RomSetDesc = RomSetDesc {
    shortname: "starforcb",
    parent: Some("starforc"),
    bios: None,
    description: "Star Force (encrypted, bootleg)",
    year: "1984",
    manufacturer: "bootleg",
    driver_id: "senjyo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: STARFORCB_REGIONS,
};

static STARFORCA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5.bin", size: 0x2000, crc32: 0x7691BBD4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "4.bin",
        size: 0x2000,
        crc32: 0x32F3C34E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x2000,
        crc32: 0x5E99CFA0,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.bin",
        size: 0x2000,
        crc32: 0x311C6E59,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];
static STARFORCA_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.3hj",
    size: 0x2000,
    crc32: 0x2735BB22,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STARFORCA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "8.bin", size: 0x1000, crc32: 0xF4803339, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "7.bin",
        size: 0x1000,
        crc32: 0x96979684,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x1000,
        crc32: 0xEEAD1D5C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static STARFORCA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "17.bin",
        size: 0x2000,
        crc32: 0xC3BDA12F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.bin",
        size: 0x2000,
        crc32: 0x9E9384FE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x2000,
        crc32: 0x84603285,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static STARFORCA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "20.bin",
        size: 0x2000,
        crc32: 0xFDD9E38B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "19.bin",
        size: 0x2000,
        crc32: 0x668AEA14,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "18.bin",
        size: 0x2000,
        crc32: 0xC62A19C1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static STARFORCA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sw5.bin",
        size: 0x2000,
        crc32: 0xCE6BBC11,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sw4.bin",
        size: 0x2000,
        crc32: 0xF5B4B629,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sw3.bin",
        size: 0x2000,
        crc32: 0x0965346D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static STARFORCA_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "13.bin",
        size: 0x2000,
        crc32: 0x1CFC88A8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.bin",
        size: 0x2000,
        crc32: 0x902060B4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x2000,
        crc32: 0x7676B970,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x2000,
        crc32: 0x6F4A5D67,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.bin",
        size: 0x2000,
        crc32: 0xE7D51959,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x2000,
        crc32: 0x6EA27BEC,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static STARFORCA_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.bin",
    size: 0x20,
    crc32: 0x68DB8300,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static STARFORCA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: STARFORCA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: STARFORCA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: STARFORCA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: STARFORCA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: STARFORCA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles3",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: STARFORCA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: STARFORCA_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "dac",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STARFORCA_REG_7_ENTRIES,
    },
];
/// ROM set descriptor for `starforca` (Star Force (encrypted, set 2)).
pub static ROM_STARFORCA: RomSetDesc = RomSetDesc {
    shortname: "starforca",
    parent: Some("starforc"),
    bios: None,
    description: "Star Force (encrypted, set 2)",
    year: "1984",
    manufacturer: "Tehkan",
    driver_id: "senjyo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: STARFORCA_REGIONS,
};

static MEGAFORC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "3.3p", size: 0x4000, crc32: 0x8BA27691, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.3mn",
        size: 0x4000,
        crc32: 0x0FC4D2D6,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static MEGAFORC_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.3hj",
    size: 0x2000,
    crc32: 0x2735BB22,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MEGAFORC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7.2f", size: 0x1000, crc32: 0x43EF8D20, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "8.3f",
        size: 0x1000,
        crc32: 0xC36FB746,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.4f",
        size: 0x1000,
        crc32: 0x62E7C9EC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static MEGAFORC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "15.10jk",
        size: 0x2000,
        crc32: 0xC3BDA12F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.9jk",
        size: 0x2000,
        crc32: 0x9E9384FE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.8jk",
        size: 0x2000,
        crc32: 0x84603285,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static MEGAFORC_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "12.10de",
        size: 0x2000,
        crc32: 0xFDD9E38B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.9de",
        size: 0x2000,
        crc32: 0x668AEA14,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.8de",
        size: 0x2000,
        crc32: 0xC62A19C1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static MEGAFORC_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "18.10pq",
        size: 0x1000,
        crc32: 0x6455C3AD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.9pq",
        size: 0x1000,
        crc32: 0x68C60D0F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.8pq",
        size: 0x1000,
        crc32: 0xCE20B469,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static MEGAFORC_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6.10lm",
        size: 0x4000,
        crc32: 0x5468A21D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.9lm",
        size: 0x4000,
        crc32: 0xF71717F8,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.8lm",
        size: 0x4000,
        crc32: 0xDD9D68A4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static MEGAFORC_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "07b.bin",
    size: 0x20,
    crc32: 0x68DB8300,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MEGAFORC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MEGAFORC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MEGAFORC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: MEGAFORC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: MEGAFORC_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: MEGAFORC_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles3",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: MEGAFORC_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: MEGAFORC_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "dac",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MEGAFORC_REG_7_ENTRIES,
    },
];
/// ROM set descriptor for `megaforc` (Mega Force (World)).
pub static ROM_MEGAFORC: RomSetDesc = RomSetDesc {
    shortname: "megaforc",
    parent: Some("starforc"),
    bios: None,
    description: "Mega Force (World)",
    year: "1984",
    manufacturer: "Tehkan",
    driver_id: "senjyo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MEGAFORC_REGIONS,
};

static MEGAFORCU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mf3.3p",
        size: 0x4000,
        crc32: 0xD3EA82EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mf2.3mn",
        size: 0x4000,
        crc32: 0xAA320718,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static MEGAFORCU_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.3hj",
    size: 0x2000,
    crc32: 0x2735BB22,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MEGAFORCU_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7.2f", size: 0x1000, crc32: 0x43EF8D20, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "8.3f",
        size: 0x1000,
        crc32: 0xC36FB746,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.4f",
        size: 0x1000,
        crc32: 0x62E7C9EC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static MEGAFORCU_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "15.10jk",
        size: 0x2000,
        crc32: 0xC3BDA12F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.9jk",
        size: 0x2000,
        crc32: 0x9E9384FE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.8jk",
        size: 0x2000,
        crc32: 0x84603285,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static MEGAFORCU_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "12.10de",
        size: 0x2000,
        crc32: 0xFDD9E38B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.9de",
        size: 0x2000,
        crc32: 0x668AEA14,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.8de",
        size: 0x2000,
        crc32: 0xC62A19C1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static MEGAFORCU_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "18.10pq",
        size: 0x1000,
        crc32: 0x6455C3AD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.9pq",
        size: 0x1000,
        crc32: 0x68C60D0F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.8pq",
        size: 0x1000,
        crc32: 0xCE20B469,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static MEGAFORCU_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6.10lm",
        size: 0x4000,
        crc32: 0x5468A21D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.9lm",
        size: 0x4000,
        crc32: 0xF71717F8,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.8lm",
        size: 0x4000,
        crc32: 0xDD9D68A4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static MEGAFORCU_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "07b.bin",
    size: 0x20,
    crc32: 0x68DB8300,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MEGAFORCU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MEGAFORCU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MEGAFORCU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: MEGAFORCU_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: MEGAFORCU_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: MEGAFORCU_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles3",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: MEGAFORCU_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: MEGAFORCU_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "dac",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MEGAFORCU_REG_7_ENTRIES,
    },
];
/// ROM set descriptor for `megaforcu` (Mega Force (US)).
pub static ROM_MEGAFORCU: RomSetDesc = RomSetDesc {
    shortname: "megaforcu",
    parent: Some("starforc"),
    bios: None,
    description: "Mega Force (US)",
    year: "1985",
    manufacturer: "Tehkan (Video Ware license)",
    driver_id: "senjyo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MEGAFORCU_REGIONS,
};

static BALUBA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "0", size: 0x4000, crc32: 0x0E2EBE32, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "1", size: 0x4000, crc32: 0xCDE97076, offset: 0x4000, flags: RomFlags::NONE },
];
static BALUBA_REG_1_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "2", size: 0x2000, crc32: 0x441FBC64, offset: 0x0, flags: RomFlags::NONE }];
static BALUBA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "15", size: 0x1000, crc32: 0x3DDA0D84, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "16", size: 0x1000, crc32: 0x3EBC79D8, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "17", size: 0x1000, crc32: 0xC4430DEB, offset: 0x2000, flags: RomFlags::NONE },
];
static BALUBA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9", size: 0x2000, crc32: 0x90F88C43, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "10", size: 0x2000, crc32: 0xAB117070, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "11", size: 0x2000, crc32: 0xE13B44B0, offset: 0x4000, flags: RomFlags::NONE },
];
static BALUBA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "12", size: 0x2000, crc32: 0xA6541C8D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "13", size: 0x2000, crc32: 0xAFCCDD18, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "14", size: 0x2000, crc32: 0x69542E65, offset: 0x4000, flags: RomFlags::NONE },
];
static BALUBA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "8", size: 0x1000, crc32: 0x31E97EF9, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "7", size: 0x1000, crc32: 0x5915C5E2, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "6", size: 0x1000, crc32: 0xAD6881DA, offset: 0x2000, flags: RomFlags::NONE },
];
static BALUBA_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5", size: 0x4000, crc32: 0x3B6B6E96, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "4", size: 0x4000, crc32: 0xDD954124, offset: 0x4000, flags: RomFlags::NONE },
    RomEntry { name: "3", size: 0x4000, crc32: 0x7AC24983, offset: 0x8000, flags: RomFlags::NONE },
];
static BALUBA_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "07b.bin",
    size: 0x20,
    crc32: 0x68DB8300,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BALUBA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: BALUBA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BALUBA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: BALUBA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BALUBA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: BALUBA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "bgtiles3",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: BALUBA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: BALUBA_REG_6_ENTRIES,
    },
    RomRegionDesc { name: "dac", total_size: 0x20, fill_byte: 0x00, entries: BALUBA_REG_7_ENTRIES },
];
/// ROM set descriptor for `baluba` (Baluba-louk no Densetsu (Japan)).
pub static ROM_BALUBA: RomSetDesc = RomSetDesc {
    shortname: "baluba",
    parent: None,
    bios: None,
    description: "Baluba-louk no Densetsu (Japan)",
    year: "1986",
    manufacturer: "Able Corp, Ltd.",
    driver_id: "senjyo",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BALUBA_REGIONS,
};

// ============================================================================
// wc90.cpp -> driver_id "wc90" (6 sets)
// ============================================================================

static TWCUP90_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic87_01.bin",
        size: 0x8000,
        crc32: 0x4A1AFFBC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic95_02.bin",
        size: 0x10000,
        crc32: 0x847D439C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic67_04.bin",
        size: 0x10000,
        crc32: 0xDC6EAF00,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic56_03.bin",
        size: 0x10000,
        crc32: 0x1AC02B3B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic54_05.bin",
    size: 0x10000,
    crc32: 0x27C348B3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic85_07v.bin",
    size: 0x10000,
    crc32: 0xC5219426,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic86_08v.bin",
        size: 0x20000,
        crc32: 0x8FA1A1FF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic90_09v.bin",
        size: 0x20000,
        crc32: 0x99F8841C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic87_10v.bin",
        size: 0x20000,
        crc32: 0x8232093D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic91_11v.bin",
        size: 0x20000,
        crc32: 0x188D3789,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic50_12v.bin",
        size: 0x20000,
        crc32: 0xDA1FE922,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic54_13v.bin",
        size: 0x20000,
        crc32: 0x9AD03C2C,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic60_14v.bin",
        size: 0x20000,
        crc32: 0x499DFB1B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic65_15v.bin",
        size: 0x20000,
        crc32: 0xD8EA5C81,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static TWCUP90_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic82_06.bin",
    size: 0x20000,
    crc32: 0x2FD692ED,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1_2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TWCUP90_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles3_4",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TWCUP90_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "ymsnd",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90_REG_7_ENTRIES,
    },
];
/// ROM set descriptor for `twcup90` (Tecmo World Cup '90 (World set 1)).
pub static ROM_TWCUP90: RomSetDesc = RomSetDesc {
    shortname: "twcup90",
    parent: None,
    bios: None,
    description: "Tecmo World Cup '90 (World set 1)",
    year: "1989",
    manufacturer: "Tecmo",
    driver_id: "wc90",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1700,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TWCUP90_REGIONS,
};

static TWCUP90A_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "wc90-1.bin",
        size: 0x8000,
        crc32: 0xD1804E1A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic95_02.bin",
        size: 0x10000,
        crc32: 0x847D439C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90A_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic67_04.bin",
        size: 0x10000,
        crc32: 0xDC6EAF00,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic56_03.bin",
        size: 0x10000,
        crc32: 0x1AC02B3B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90A_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic54_05.bin",
    size: 0x10000,
    crc32: 0x27C348B3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90A_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic85_07v.bin",
    size: 0x10000,
    crc32: 0xC5219426,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90A_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic86_08v.bin",
        size: 0x20000,
        crc32: 0x8FA1A1FF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic90_09v.bin",
        size: 0x20000,
        crc32: 0x99F8841C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90A_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic87_10v.bin",
        size: 0x20000,
        crc32: 0x8232093D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic91_11v.bin",
        size: 0x20000,
        crc32: 0x188D3789,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90A_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic50_12v.bin",
        size: 0x20000,
        crc32: 0xDA1FE922,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic54_13v.bin",
        size: 0x20000,
        crc32: 0x9AD03C2C,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic60_14v.bin",
        size: 0x20000,
        crc32: 0x499DFB1B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic65_15v.bin",
        size: 0x20000,
        crc32: 0xD8EA5C81,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static TWCUP90A_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic82_06.bin",
    size: 0x20000,
    crc32: 0x2FD692ED,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90A_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90A_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90A_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90A_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90A_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1_2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TWCUP90A_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles3_4",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TWCUP90A_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90A_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "ymsnd",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90A_REG_7_ENTRIES,
    },
];
/// ROM set descriptor for `twcup90a` (Tecmo World Cup '90 (Europe set 1)).
pub static ROM_TWCUP90A: RomSetDesc = RomSetDesc {
    shortname: "twcup90a",
    parent: Some("twcup90"),
    bios: None,
    description: "Tecmo World Cup '90 (Europe set 1)",
    year: "1989",
    manufacturer: "Tecmo",
    driver_id: "wc90",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1700,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TWCUP90A_REGIONS,
};

static TWCUP90B_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic87-1b.bin",
        size: 0x8000,
        crc32: 0xD024A971,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic95_02.bin",
        size: 0x10000,
        crc32: 0x847D439C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic67_04.bin",
        size: 0x10000,
        crc32: 0xDC6EAF00,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic56_03.bin",
        size: 0x10000,
        crc32: 0x1AC02B3B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic54_05.bin",
    size: 0x10000,
    crc32: 0x27C348B3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90B_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic85_07v.bin",
    size: 0x10000,
    crc32: 0xC5219426,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90B_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic86_08v.bin",
        size: 0x20000,
        crc32: 0x8FA1A1FF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic90_09v.bin",
        size: 0x20000,
        crc32: 0x99F8841C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic87_10v.bin",
        size: 0x20000,
        crc32: 0x8232093D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic91_11v.bin",
        size: 0x20000,
        crc32: 0x188D3789,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic50_12v.bin",
        size: 0x20000,
        crc32: 0xDA1FE922,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic54_13v.bin",
        size: 0x20000,
        crc32: 0x9AD03C2C,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic60_14v.bin",
        size: 0x20000,
        crc32: 0x499DFB1B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic65_15v.bin",
        size: 0x20000,
        crc32: 0xD8EA5C81,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static TWCUP90B_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic82_06.bin",
    size: 0x20000,
    crc32: 0x2FD692ED,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90B_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90B_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90B_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90B_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90B_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1_2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TWCUP90B_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles3_4",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TWCUP90B_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90B_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "ymsnd",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90B_REG_7_ENTRIES,
    },
];
/// ROM set descriptor for `twcup90b` (Tecmo World Cup '90 (Europe set 2)).
pub static ROM_TWCUP90B: RomSetDesc = RomSetDesc {
    shortname: "twcup90b",
    parent: Some("twcup90"),
    bios: None,
    description: "Tecmo World Cup '90 (Europe set 2)",
    year: "1989",
    manufacturer: "Tecmo",
    driver_id: "wc90",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1700,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TWCUP90B_REGIONS,
};

static TWCUP90C_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic87_01.bin",
        size: 0x8000,
        crc32: 0xF588BB33,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic95_02.bin",
        size: 0x10000,
        crc32: 0x847D439C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90C_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic67_04.bin",
        size: 0x10000,
        crc32: 0xDC6EAF00,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic56_03.bin",
        size: 0x10000,
        crc32: 0x1AC02B3B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90C_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic54_05.bin",
    size: 0x10000,
    crc32: 0x27C348B3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90C_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic85_07v.bin",
    size: 0x10000,
    crc32: 0xC5219426,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90C_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic86_08v.bin",
        size: 0x20000,
        crc32: 0x8FA1A1FF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic90_09v.bin",
        size: 0x20000,
        crc32: 0x99F8841C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90C_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic87_10v.bin",
        size: 0x20000,
        crc32: 0x8232093D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic91_11v.bin",
        size: 0x20000,
        crc32: 0x188D3789,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90C_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic50_12v.bin",
        size: 0x20000,
        crc32: 0xDA1FE922,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic54_13v.bin",
        size: 0x20000,
        crc32: 0x9AD03C2C,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic60_14v.bin",
        size: 0x20000,
        crc32: 0x499DFB1B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic65_15v.bin",
        size: 0x20000,
        crc32: 0xD8EA5C81,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static TWCUP90C_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic82_06.bin",
    size: 0x20000,
    crc32: 0x2FD692ED,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90C_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90C_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90C_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90C_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90C_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1_2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TWCUP90C_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles3_4",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TWCUP90C_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90C_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "ymsnd",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90C_REG_7_ENTRIES,
    },
];
/// ROM set descriptor for `twcup90c` (Tecmo World Cup '90 (Europe set 3)).
pub static ROM_TWCUP90C: RomSetDesc = RomSetDesc {
    shortname: "twcup90c",
    parent: Some("twcup90"),
    bios: None,
    description: "Tecmo World Cup '90 (Europe set 3)",
    year: "1989",
    manufacturer: "Tecmo",
    driver_id: "wc90",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1700,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TWCUP90C_REGIONS,
};

static TWCUP90T_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "wc90a-1.bin",
        size: 0x8000,
        crc32: 0xB6F51A68,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wc90a-2.bin",
        size: 0x10000,
        crc32: 0xC50F2A98,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90T_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic67_04.bin",
        size: 0x10000,
        crc32: 0xDC6EAF00,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wc90a-3.bin",
        size: 0x10000,
        crc32: 0x8C7A9542,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90T_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic54_05.bin",
    size: 0x10000,
    crc32: 0x27C348B3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90T_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic85_07v.bin",
    size: 0x10000,
    crc32: 0xC5219426,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90T_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic86_08v.bin",
        size: 0x20000,
        crc32: 0x8FA1A1FF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic90_09v.bin",
        size: 0x20000,
        crc32: 0x99F8841C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90T_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic87_10v.bin",
        size: 0x20000,
        crc32: 0x8232093D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic91_11v.bin",
        size: 0x20000,
        crc32: 0x188D3789,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90T_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic50_12v.bin",
        size: 0x20000,
        crc32: 0xDA1FE922,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic54_13v.bin",
        size: 0x20000,
        crc32: 0x9AD03C2C,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic60_14v.bin",
        size: 0x20000,
        crc32: 0x499DFB1B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic65_15v.bin",
        size: 0x20000,
        crc32: 0xD8EA5C81,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];
static TWCUP90T_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic82_06.bin",
    size: 0x20000,
    crc32: 0x2FD692ED,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90T_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90T_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90T_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90T_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90T_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1_2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TWCUP90T_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles3_4",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TWCUP90T_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90T_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "ymsnd",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90T_REG_7_ENTRIES,
    },
];
/// ROM set descriptor for `twcup90t` (Tecmo World Cup '90 (trackball set 1)).
pub static ROM_TWCUP90T: RomSetDesc = RomSetDesc {
    shortname: "twcup90t",
    parent: Some("twcup90"),
    bios: None,
    description: "Tecmo World Cup '90 (trackball set 1)",
    year: "1989",
    manufacturer: "Tecmo",
    driver_id: "wc90",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1700,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: TWCUP90T_REGIONS,
};

static PAC90_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rom1.ic87",
    size: 0x8000,
    crc32: 0x8AF34306,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PAC90_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rom2.ic67",
    size: 0x10000,
    crc32: 0xBC9BFDF2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PAC90_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rom3.ic54",
    size: 0x10000,
    crc32: 0x1C4D17FD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PAC90_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "char.ic85",
    size: 0x10000,
    crc32: 0x70941A50,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PAC90_REG_4_ENTRIES: &[RomEntry] = &[];
static PAC90_REG_5_ENTRIES: &[RomEntry] = &[];
static PAC90_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sprite1.ic50",
        size: 0x10000,
        crc32: 0x190852EA,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sprite2.ic60",
        size: 0x10000,
        crc32: 0x33EFFBEA,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static PAC90_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "voice.ic82",
    size: 0x10000,
    crc32: 0xABC61F3D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PAC90_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: PAC90_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: PAC90_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PAC90_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PAC90_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1_2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: PAC90_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles3_4",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: PAC90_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PAC90_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "ymsnd",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: PAC90_REG_7_ENTRIES,
    },
];
/// ROM set descriptor for `pac90` (Pac-Man (bootleg on World Cup '90 hardware)).
pub static ROM_PAC90: RomSetDesc = RomSetDesc {
    shortname: "pac90",
    parent: None,
    bios: None,
    description: "Pac-Man (bootleg on World Cup '90 hardware)",
    year: "199?",
    manufacturer: "bootleg (Macro)",
    driver_id: "wc90",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1700,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PAC90_REGIONS,
};

// ============================================================================
// wc90b.cpp -> driver_id "wc90b" (6 sets)
// ============================================================================

static TWCUP90B1_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a02.bin",
        size: 0x10000,
        crc32: 0x192A03DD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a03.bin",
        size: 0x10000,
        crc32: 0xF54FF17A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B1_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a04.bin",
        size: 0x10000,
        crc32: 0x3D535E2F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a05.bin",
        size: 0x10000,
        crc32: 0x9E421C4B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B1_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "a01.bin",
    size: 0x10000,
    crc32: 0x3D317622,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90B1_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a06.bin",
        size: 0x4000,
        crc32: 0x3B5387B7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a08.bin",
        size: 0x4000,
        crc32: 0xC622A5A3,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a10.bin",
        size: 0x4000,
        crc32: 0x0923D9F6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a20.bin",
        size: 0x4000,
        crc32: 0xB8DEC83E,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B1_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a07.bin",
        size: 0x20000,
        crc32: 0x38C31817,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a09.bin",
        size: 0x20000,
        crc32: 0x32E39E29,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a11.bin",
        size: 0x20000,
        crc32: 0x5CCEC796,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a21.bin",
        size: 0x20000,
        crc32: 0x0C54A091,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B1_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "152_a18.bin",
        size: 0x10000,
        crc32: 0x516B6C09,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "153_a19.bin",
        size: 0x10000,
        crc32: 0xF36390A9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "150_a16.bin",
        size: 0x10000,
        crc32: 0x0DA825F9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "151_a17.bin",
        size: 0x10000,
        crc32: 0x228429D8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "148_a14.bin",
        size: 0x10000,
        crc32: 0x26371C18,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "149_a15.bin",
        size: 0x10000,
        crc32: 0x75AA9B86,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "146_a12.bin",
        size: 0x10000,
        crc32: 0xD5A60096,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "147_a13.bin",
        size: 0x10000,
        crc32: 0x36BBF467,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B1_REG_6_ENTRIES: &[RomEntry] = &[];
static TWCUP90B1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90B1_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90B1_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90B1_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "chargfx",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90B1_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tilegfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90B1_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "spritegfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90B1_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TWCUP90B1_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `twcup90b1` (Euro League (Italian hack of Tecmo World Cup '90, set 1)).
pub static ROM_TWCUP90B1: RomSetDesc = RomSetDesc {
    shortname: "twcup90b1",
    parent: Some("twcup90"),
    bios: None,
    description: "Euro League (Italian hack of Tecmo World Cup '90, set 1)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "wc90b",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TWCUP90B1_REGIONS,
};

static TWCUP90BA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a02.bin",
        size: 0x10000,
        crc32: 0x192A03DD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a03.bin",
        size: 0x10000,
        crc32: 0xF54FF17A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90BA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a04.bin",
        size: 0x10000,
        crc32: 0x3D535E2F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el_ic98_27c512_05.bin",
        size: 0x10000,
        crc32: 0xC70D8C13,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90BA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "a01.bin",
    size: 0x10000,
    crc32: 0x3D317622,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90BA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a06.bin",
        size: 0x4000,
        crc32: 0x3B5387B7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a08.bin",
        size: 0x4000,
        crc32: 0xC622A5A3,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a10.bin",
        size: 0x4000,
        crc32: 0x0923D9F6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a20.bin",
        size: 0x4000,
        crc32: 0xB8DEC83E,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90BA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a07.bin",
        size: 0x20000,
        crc32: 0x38C31817,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a09.bin",
        size: 0x20000,
        crc32: 0x32E39E29,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a11.bin",
        size: 0x20000,
        crc32: 0x5CCEC796,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a21.bin",
        size: 0x20000,
        crc32: 0x0C54A091,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90BA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "152_a18.bin",
        size: 0x10000,
        crc32: 0x516B6C09,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "153_a19.bin",
        size: 0x10000,
        crc32: 0xF36390A9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "150_a16.bin",
        size: 0x10000,
        crc32: 0x0DA825F9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "151_a17.bin",
        size: 0x10000,
        crc32: 0x228429D8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "148_a14.bin",
        size: 0x10000,
        crc32: 0x26371C18,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "149_a15.bin",
        size: 0x10000,
        crc32: 0x75AA9B86,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "146_a12.bin",
        size: 0x10000,
        crc32: 0xD5A60096,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "147_a13.bin",
        size: 0x10000,
        crc32: 0x36BBF467,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90BA_REG_6_ENTRIES: &[RomEntry] = &[];
static TWCUP90BA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90BA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90BA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90BA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "chargfx",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90BA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tilegfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90BA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "spritegfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90BA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TWCUP90BA_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `twcup90ba` (Euro League (Italian hack of Tecmo World Cup '90, set 2)).
pub static ROM_TWCUP90BA: RomSetDesc = RomSetDesc {
    shortname: "twcup90ba",
    parent: Some("twcup90"),
    bios: None,
    description: "Euro League (Italian hack of Tecmo World Cup '90, set 2)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "wc90b",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TWCUP90BA_REGIONS,
};

static TWCUP90B3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "03.bin",
        size: 0x10000,
        crc32: 0x1E6E94C9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "02.bin",
        size: 0x10000,
        crc32: 0xF54FF17A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "05.bin",
        size: 0x10000,
        crc32: 0x3D535E2F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "04.bin",
        size: 0x10000,
        crc32: 0x9E421C4B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B3_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "01.bin",
    size: 0x10000,
    crc32: 0x3D317622,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90B3_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "07.bin",
        size: 0x4000,
        crc32: 0xB82D19BA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "09.bin",
        size: 0x4000,
        crc32: 0x0A488017,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x4000,
        crc32: 0xCF0DEC64,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x4000,
        crc32: 0x11489CC6,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B3_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "06.bin",
        size: 0x20000,
        crc32: 0x38C31817,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08.bin",
        size: 0x20000,
        crc32: 0x32E39E29,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x20000,
        crc32: 0x5CCEC796,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x20000,
        crc32: 0x0C54A091,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B3_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "15.bin",
        size: 0x10000,
        crc32: 0x516B6C09,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.bin",
        size: 0x10000,
        crc32: 0xF36390A9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.bin",
        size: 0x10000,
        crc32: 0x0DA825F9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.bin",
        size: 0x10000,
        crc32: 0x228429D8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "19.bin",
        size: 0x10000,
        crc32: 0x26371C18,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "18.bin",
        size: 0x10000,
        crc32: 0x75AA9B86,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "21.bin",
        size: 0x10000,
        crc32: 0xD5A60096,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "20.bin",
        size: 0x10000,
        crc32: 0x36BBF467,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B3_REG_6_ENTRIES: &[RomEntry] = &[];
static TWCUP90B3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90B3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90B3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90B3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "chargfx",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90B3_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tilegfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90B3_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "spritegfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90B3_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TWCUP90B3_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `twcup90b3` (Euro League (Italian hack of Tecmo World Cup '90, set 3)).
pub static ROM_TWCUP90B3: RomSetDesc = RomSetDesc {
    shortname: "twcup90b3",
    parent: Some("twcup90"),
    bios: None,
    description: "Euro League (Italian hack of Tecmo World Cup '90, set 3)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "wc90b",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TWCUP90B3_REGIONS,
};

static TWCUP90B2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a02", size: 0x8000, crc32: 0x84CB2BF5, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "a03.bin",
        size: 0x8000,
        crc32: 0x68156BE5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a04.bin",
        size: 0x10000,
        crc32: 0x3D535E2F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a05.bin",
        size: 0x10000,
        crc32: 0x9E421C4B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "a01.bin",
    size: 0x10000,
    crc32: 0x3D317622,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90B2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a06", size: 0x8000, crc32: 0x0C054481, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "a08",
        size: 0x8000,
        crc32: 0xEBB3EB48,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a10",
        size: 0x8000,
        crc32: 0xC0232AF8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a20",
        size: 0x8000,
        crc32: 0xA36E17FB,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a07.bin",
        size: 0x20000,
        crc32: 0x38C31817,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a09.bin",
        size: 0x20000,
        crc32: 0x32E39E29,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a11.bin",
        size: 0x20000,
        crc32: 0x5CCEC796,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a21.bin",
        size: 0x20000,
        crc32: 0x0C54A091,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B2_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "152_a18.bin",
        size: 0x10000,
        crc32: 0x516B6C09,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "153_a19",
        size: 0x10000,
        crc32: 0x8CAA2745,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "150_a16.bin",
        size: 0x10000,
        crc32: 0x0DA825F9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "151_a17",
        size: 0x10000,
        crc32: 0xAF98778E,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "148_a14.bin",
        size: 0x10000,
        crc32: 0x26371C18,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "149_a15",
        size: 0x10000,
        crc32: 0xB2423962,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "146_a12.bin",
        size: 0x10000,
        crc32: 0xD5A60096,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "147_a13",
        size: 0x10000,
        crc32: 0x5B16FD48,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90B2_REG_6_ENTRIES: &[RomEntry] = &[];
static TWCUP90B2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: TWCUP90B2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90B2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90B2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "chargfx",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90B2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tilegfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90B2_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "spritegfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90B2_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TWCUP90B2_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `twcup90b2` (Worldcup '90 (hack)).
pub static ROM_TWCUP90B2: RomSetDesc = RomSetDesc {
    shortname: "twcup90b2",
    parent: Some("twcup90"),
    bios: None,
    description: "Worldcup '90 (hack)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "wc90b",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TWCUP90B2_REGIONS,
};

static TWCUP90BB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "27c512.02",
        size: 0x10000,
        crc32: 0x192A03DD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c512.03",
        size: 0x10000,
        crc32: 0xF54FF17A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90BB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "27c512.04",
        size: 0x10000,
        crc32: 0x3D535E2F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c512.05",
        size: 0x10000,
        crc32: 0x9E421C4B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90BB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "27c512.bin",
    size: 0x10000,
    crc32: 0x3D317622,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TWCUP90BB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "27c256.06",
        size: 0x8000,
        crc32: 0x0C054481,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27256.08",
        size: 0x8000,
        crc32: 0xEBB3EB48,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27128.10",
        size: 0x4000,
        crc32: 0x0923D9F6,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27128k.20",
        size: 0x4000,
        crc32: 0xB8DEC83E,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90BB_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ds40986_27c010.07",
        size: 0x20000,
        crc32: 0x38C31817,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds40986_27c010.09",
        size: 0x20000,
        crc32: 0x32E39E29,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds40986_27c010.11",
        size: 0x20000,
        crc32: 0x5CCEC796,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds40986_27c010.21",
        size: 0x20000,
        crc32: 0x0C54A091,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90BB_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "27c512.18",
        size: 0x10000,
        crc32: 0x516B6C09,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c512.19",
        size: 0x10000,
        crc32: 0xF9DF54F6,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c512.16",
        size: 0x10000,
        crc32: 0x0DA825F9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c512.17",
        size: 0x10000,
        crc32: 0xC387C804,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c512.14",
        size: 0x10000,
        crc32: 0x26371C18,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c512.15",
        size: 0x10000,
        crc32: 0x77700F2D,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c512.12",
        size: 0x10000,
        crc32: 0x6A828204,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c512.13",
        size: 0x10000,
        crc32: 0x4706BAD2,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static TWCUP90BB_REG_6_ENTRIES: &[RomEntry] = &[];
static TWCUP90BB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90BB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90BB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TWCUP90BB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "chargfx",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TWCUP90BB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tilegfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90BB_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "spritegfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TWCUP90BB_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TWCUP90BB_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `twcup90bb` (World Cup '90 (European hack, different title)).
pub static ROM_TWCUP90BB: RomSetDesc = RomSetDesc {
    shortname: "twcup90bb",
    parent: Some("twcup90"),
    bios: None,
    description: "World Cup '90 (European hack, different title)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "wc90b",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TWCUP90BB_REGIONS,
};

static EUROGAEL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "3z-1_fu301.ic17",
        size: 0x10000,
        crc32: 0x74ACC161,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3z-1_fu302.ic15",
        size: 0x10000,
        crc32: 0xF54FF17A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static EUROGAEL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "3z-1_fu303.ic19",
        size: 0x10000,
        crc32: 0x348195FA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3z-1_fu304.ic16",
        size: 0x10000,
        crc32: 0x9E421C4B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static EUROGAEL_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "system2_fu101.ic6",
    size: 0x10000,
    crc32: 0x712566CA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EUROGAEL_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "r1_fu404.ic14",
        size: 0x8000,
        crc32: 0x1659529A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r1_fu403.ic15",
        size: 0x8000,
        crc32: 0xF1EFFD53,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r1_fu402.ic16",
        size: 0x8000,
        crc32: 0xDA7F3CE3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r1_fu401.ic17",
        size: 0x8000,
        crc32: 0xB93201E0,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static EUROGAEL_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "r2_fu4a01.ic17",
        size: 0x10000,
        crc32: 0x1BCDD99D,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r2_fu4a02.ic16",
        size: 0x10000,
        crc32: 0xE625DE0C,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r2_fu4a03.ic15",
        size: 0x10000,
        crc32: 0x995DF90D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r2_fu4a04.ic14",
        size: 0x10000,
        crc32: 0x44031F34,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r3_fu4b01.ic17",
        size: 0x10000,
        crc32: 0xADC7FEDA,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r3_fu4b02.ic16",
        size: 0x10000,
        crc32: 0x1E5C0FDA,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r3_fu4b03.ic15",
        size: 0x10000,
        crc32: 0xCC9DAB0B,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r3_fu4b04.ic14",
        size: 0x10000,
        crc32: 0xD54704D2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static EUROGAEL_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "r4_fu504.bin",
        size: 0x10000,
        crc32: 0x516B6C09,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r4_fu5a04.bin",
        size: 0x10000,
        crc32: 0xF36390A9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r4_fu503.bin",
        size: 0x10000,
        crc32: 0x0DA825F9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r4_fu5a03.bin",
        size: 0x10000,
        crc32: 0x228429D8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r4_fu502.bin",
        size: 0x10000,
        crc32: 0x26371C18,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r4_fu5a02.bin",
        size: 0x10000,
        crc32: 0x75AA9B86,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r4_fu501.bin",
        size: 0x10000,
        crc32: 0xD5A60096,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r4_fu5a01.bin",
        size: 0x10000,
        crc32: 0x36BBF467,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static EUROGAEL_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "r4_p0502_82s129.ic10",
    size: 0x100,
    crc32: 0x15085E44,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EUROGAEL_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "r2_p0403_pal16r8a.ic29",
        size: 0x104,
        crc32: 0x506156CC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r3_p0403_pal16r8a.ic29",
        size: 0x104,
        crc32: 0xD8C6AC25,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r4_p0503_pal16r6.ic46",
        size: 0x104,
        crc32: 0x07EB86D2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3z-1_3138_gal16v8.ic22",
        size: 0x117,
        crc32: 0x909DAB7B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3z-1_3238_gal16v8.ic24",
        size: 0x117,
        crc32: 0xE9E538D9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r1_403_gal16v8.ic29",
        size: 0x117,
        crc32: 0xC136DE93,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "system2_9138_gal16v8.ic42",
        size: 0x117,
        crc32: 0xBD9AD8C3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "system2_9238_gal20v8.ic18",
        size: 0x157,
        crc32: 0xDD571A59,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "system2_9338_gal16v8.ic10",
        size: 0x117,
        crc32: 0x54B4160F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
];
static EUROGAEL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EUROGAEL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EUROGAEL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: EUROGAEL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "chargfx",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EUROGAEL_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tilegfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EUROGAEL_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "spritegfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: EUROGAEL_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "prom",
        total_size: 0x100,
        fill_byte: 0xFF,
        entries: EUROGAEL_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x157,
        fill_byte: 0xFF,
        entries: EUROGAEL_REG_7_ENTRIES,
    },
];
/// ROM set descriptor for `eurogael` (Euro League (Gaelco bootleg, Modular System)).
pub static ROM_EUROGAEL: RomSetDesc = RomSetDesc {
    shortname: "eurogael",
    parent: Some("twcup90"),
    bios: None,
    description: "Euro League (Gaelco bootleg, Modular System)",
    year: "1989",
    manufacturer: "bootleg (Gaelco / Ervisa)",
    driver_id: "wc90b",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EUROGAEL_REGIONS,
};

// ============================================================================
// pbaction.cpp -> driver_id "pbaction" (6 sets)
// ============================================================================

static PBACTION_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b-p7.bin",
        size: 0x4000,
        crc32: 0x8D6DCAAE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-n7.bin",
        size: 0x4000,
        crc32: 0xD54D5402,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-l7.bin",
        size: 0x2000,
        crc32: 0xE7412D68,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static PBACTION_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "a-e3.bin",
    size: 0x2000,
    crc32: 0x0E53A91F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PBACTION_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-s6.bin",
        size: 0x2000,
        crc32: 0x9A74A8E1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-s7.bin",
        size: 0x2000,
        crc32: 0x5CA6AD3C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-s8.bin",
        size: 0x2000,
        crc32: 0x9F00B757,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTION_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-j5.bin",
        size: 0x4000,
        crc32: 0x21EFE866,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-j6.bin",
        size: 0x4000,
        crc32: 0x7F984C80,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-j7.bin",
        size: 0x4000,
        crc32: 0xDF69E51B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-j8.bin",
        size: 0x4000,
        crc32: 0x0094CB8B,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static PBACTION_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b-c7.bin",
        size: 0x2000,
        crc32: 0xD1795EF5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-d7.bin",
        size: 0x2000,
        crc32: 0xF28DF203,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-f7.bin",
        size: 0x2000,
        crc32: 0xAF6E9817,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTION_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTION_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTION_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgchars",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: PBACTION_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgchars",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTION_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: PBACTION_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `pbaction` (Pinball Action (set 1)).
pub static ROM_PBACTION: RomSetDesc = RomSetDesc {
    shortname: "pbaction",
    parent: None,
    bios: None,
    description: "Pinball Action (set 1)",
    year: "1985",
    manufacturer: "Tehkan",
    driver_id: "pbaction",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PBACTION_REGIONS,
};

static PBACTION2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "14.bin",
        size: 0x4000,
        crc32: 0xF17A62EB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x4000,
        crc32: 0xEC3C64C6,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x4000,
        crc32: 0xC93C851E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static PBACTION2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pba1.bin",
    size: 0x2000,
    crc32: 0x8B69B933,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PBACTION2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-s6.bin",
        size: 0x2000,
        crc32: 0x9A74A8E1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-s7.bin",
        size: 0x2000,
        crc32: 0x5CA6AD3C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-s8.bin",
        size: 0x2000,
        crc32: 0x9F00B757,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTION2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-j5.bin",
        size: 0x4000,
        crc32: 0x21EFE866,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-j6.bin",
        size: 0x4000,
        crc32: 0x7F984C80,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-j7.bin",
        size: 0x4000,
        crc32: 0xDF69E51B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-j8.bin",
        size: 0x4000,
        crc32: 0x0094CB8B,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static PBACTION2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b-c7.bin",
        size: 0x2000,
        crc32: 0xD1795EF5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-d7.bin",
        size: 0x2000,
        crc32: 0xF28DF203,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-f7.bin",
        size: 0x2000,
        crc32: 0xAF6E9817,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTION2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: PBACTION2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTION2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgchars",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: PBACTION2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgchars",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTION2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: PBACTION2_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `pbaction2` (Pinball Action (set 2, encrypted)).
pub static ROM_PBACTION2: RomSetDesc = RomSetDesc {
    shortname: "pbaction2",
    parent: Some("pbaction"),
    bios: None,
    description: "Pinball Action (set 2, encrypted)",
    year: "1985",
    manufacturer: "Tehkan",
    driver_id: "pbaction",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PBACTION2_REGIONS,
};

static PBACTION3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pinball_09.bin",
        size: 0x4000,
        crc32: 0xC8E81ECE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pinball_10.bin",
        size: 0x8000,
        crc32: 0x04B56C7C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTION3_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pinball_01.bin",
    size: 0x2000,
    crc32: 0x8B69B933,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PBACTION3_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pinball_06.bin",
        size: 0x2000,
        crc32: 0x9A74A8E1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pinball_07.bin",
        size: 0x2000,
        crc32: 0x5CA6AD3C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pinball_08.bin",
        size: 0x2000,
        crc32: 0x9F00B757,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTION3_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pinball_02.bin",
        size: 0x4000,
        crc32: 0x01BA32C9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pinball_03.bin",
        size: 0x4000,
        crc32: 0xF605AE40,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pinball_04.bin",
        size: 0x4000,
        crc32: 0x9E23A780,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pinball_05.bin",
        size: 0x4000,
        crc32: 0xC9A4DFEA,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static PBACTION3_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pinball_14.bin",
        size: 0x2000,
        crc32: 0xD1795EF5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pinball_13.bin",
        size: 0x2000,
        crc32: 0xF28DF203,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pinball_12.bin",
        size: 0x2000,
        crc32: 0xAF6E9817,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTION3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: PBACTION3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTION3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgchars",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: PBACTION3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgchars",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTION3_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: PBACTION3_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `pbaction3` (Pinball Action (set 3, encrypted)).
pub static ROM_PBACTION3: RomSetDesc = RomSetDesc {
    shortname: "pbaction3",
    parent: Some("pbaction"),
    bios: None,
    description: "Pinball Action (set 3, encrypted)",
    year: "1985",
    manufacturer: "Tehkan",
    driver_id: "pbaction",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PBACTION3_REGIONS,
};

static PBACTION4_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p16.bin",
        size: 0x4000,
        crc32: 0xAD20B360,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c15.bin",
        size: 0x4000,
        crc32: 0x057ACFE3,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p14.bin",
        size: 0x2000,
        crc32: 0xE7412D68,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static PBACTION4_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "p1.bin",
    size: 0x2000,
    crc32: 0x8B69B933,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PBACTION4_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p7.bin",
        size: 0x2000,
        crc32: 0x9A74A8E1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p8.bin",
        size: 0x2000,
        crc32: 0x5CA6AD3C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p9.bin",
        size: 0x2000,
        crc32: 0x9F00B757,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTION4_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p2.bin",
        size: 0x4000,
        crc32: 0x21EFE866,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p3.bin",
        size: 0x4000,
        crc32: 0x7F984C80,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p4.bin",
        size: 0x4000,
        crc32: 0xDF69E51B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p5.bin",
        size: 0x4000,
        crc32: 0x0094CB8B,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static PBACTION4_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p11.bin",
        size: 0x2000,
        crc32: 0xD1795EF5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p12.bin",
        size: 0x2000,
        crc32: 0xF28DF203,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p13.bin",
        size: 0x2000,
        crc32: 0xAF6E9817,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTION4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: PBACTION4_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTION4_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgchars",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: PBACTION4_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgchars",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTION4_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: PBACTION4_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `pbaction4` (Pinball Action (set 4, encrypted)).
pub static ROM_PBACTION4: RomSetDesc = RomSetDesc {
    shortname: "pbaction4",
    parent: Some("pbaction"),
    bios: None,
    description: "Pinball Action (set 4, encrypted)",
    year: "1985",
    manufacturer: "Tehkan",
    driver_id: "pbaction",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PBACTION4_REGIONS,
};

static PBACTIONT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pba16.bin",
        size: 0x4000,
        crc32: 0x4A239EBD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pba15.bin",
        size: 0x4000,
        crc32: 0x3AFEF03A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pba14.bin",
        size: 0x2000,
        crc32: 0xC0A98C8A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static PBACTIONT_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pba1.bin",
    size: 0x2000,
    crc32: 0x8B69B933,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PBACTIONT_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pba17.bin",
    size: 0x4000,
    crc32: 0x2734AE60,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PBACTIONT_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-s6.bin",
        size: 0x2000,
        crc32: 0x9A74A8E1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-s7.bin",
        size: 0x2000,
        crc32: 0x5CA6AD3C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-s8.bin",
        size: 0x2000,
        crc32: 0x9F00B757,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTIONT_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a-j5.bin",
        size: 0x4000,
        crc32: 0x21EFE866,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-j6.bin",
        size: 0x4000,
        crc32: 0x7F984C80,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-j7.bin",
        size: 0x4000,
        crc32: 0xDF69E51B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a-j8.bin",
        size: 0x4000,
        crc32: 0x0094CB8B,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static PBACTIONT_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b-c7.bin",
        size: 0x2000,
        crc32: 0xD1795EF5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-d7.bin",
        size: 0x2000,
        crc32: 0xF28DF203,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b-f7.bin",
        size: 0x2000,
        crc32: 0xAF6E9817,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTIONT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTIONT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTIONT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "subcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTIONT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "fgchars",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: PBACTIONT_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgchars",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTIONT_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: PBACTIONT_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `pbactiont` (Pinball Action (Tecfri, with external display)).
pub static ROM_PBACTIONT: RomSetDesc = RomSetDesc {
    shortname: "pbactiont",
    parent: Some("pbaction"),
    bios: None,
    description: "Pinball Action (Tecfri, with external display)",
    year: "1985",
    manufacturer: "Tehkan (Tecfri license)",
    driver_id: "pbaction",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PBACTIONT_REGIONS,
};

static PBACTIONT2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "16.p7", size: 0x4000, crc32: 0x01D8B452, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "15.n7",
        size: 0x4000,
        crc32: 0x8A7AD290,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.l7",
        size: 0x2000,
        crc32: 0xD7D77C67,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static PBACTIONT2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.e3",
    size: 0x2000,
    crc32: 0x8B69B933,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PBACTIONT2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7.s6", size: 0x2000, crc32: 0x9A74A8E1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "8.s7",
        size: 0x2000,
        crc32: 0x5CA6AD3C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.s8",
        size: 0x2000,
        crc32: 0x9F00B757,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTIONT2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2.j5", size: 0x4000, crc32: 0x21EFE866, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "3.j6",
        size: 0x4000,
        crc32: 0x7F984C80,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.j7",
        size: 0x4000,
        crc32: 0xDF69E51B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.j8",
        size: 0x4000,
        crc32: 0x0094CB8B,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static PBACTIONT2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "11.c7", size: 0x2000, crc32: 0xD1795EF5, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "12.d7",
        size: 0x2000,
        crc32: 0xF28DF203,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.f7",
        size: 0x2000,
        crc32: 0xAF6E9817,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PBACTIONT2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTIONT2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTIONT2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "fgchars",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: PBACTIONT2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "bgchars",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PBACTIONT2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: PBACTIONT2_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `pbactiont2` (Pinball Action (Tecfri, without external display)).
pub static ROM_PBACTIONT2: RomSetDesc = RomSetDesc {
    shortname: "pbactiont2",
    parent: Some("pbaction"),
    bios: None,
    description: "Pinball Action (Tecfri, without external display)",
    year: "1985",
    manufacturer: "Tehkan (Tecfri license)",
    driver_id: "pbaction",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PBACTIONT2_REGIONS,
};

// ============================================================================
// tbowl.cpp -> driver_id "tbowl" (4 sets)
// ============================================================================

static TBOWL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "4.b11", size: 0x8000, crc32: 0xDB8A4F5D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6206b-5.b13",
        size: 0x10000,
        crc32: 0x133C5C11,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TBOWL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206c-24.h5",
        size: 0x10000,
        crc32: 0x040C8138,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6206c-25.h7",
        size: 0x10000,
        crc32: 0x92C3CEF5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TBOWL_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6206a-1.f11",
    size: 0x8000,
    crc32: 0x4370207B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TBOWL_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "14.13l",
        size: 0x8000,
        crc32: 0xF9CF60B9,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "15.15l",
        size: 0x8000,
        crc32: 0xA23F6C53,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static TBOWL_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206b-8.e1",
        size: 0x10000,
        crc32: 0xB9615FFA,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-8.e4",
        size: 0x10000,
        crc32: 0x6389C719,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-7.e2",
        size: 0x10000,
        crc32: 0xD139C397,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-9.e6",
        size: 0x10000,
        crc32: 0x975DED4C,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-10.l1",
        size: 0x10000,
        crc32: 0x9B4FA82E,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-12.l4",
        size: 0x10000,
        crc32: 0x7D0030F6,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-11.l2",
        size: 0x10000,
        crc32: 0x06BF07BB,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-13.l6",
        size: 0x10000,
        crc32: 0x4AD72C16,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
];
static TBOWL_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206c-16.b11",
        size: 0x10000,
        crc32: 0x1A2FB925,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-20.d11",
        size: 0x10000,
        crc32: 0x70BB38A3,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-17.b13",
        size: 0x10000,
        crc32: 0xDE16BC10,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-21.d13",
        size: 0x10000,
        crc32: 0x41B2A910,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-18.b14",
        size: 0x10000,
        crc32: 0x0684E188,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-22.d14",
        size: 0x10000,
        crc32: 0xCF660EBC,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-19.b16",
        size: 0x10000,
        crc32: 0x71795604,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-23.d16",
        size: 0x10000,
        crc32: 0x97FBA168,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static TBOWL_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206a-3.l18",
        size: 0x10000,
        crc32: 0x3AA24744,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6206a-2.l16",
        size: 0x10000,
        crc32: 0x1E9E5936,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TBOWL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TBOWL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TBOWL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TBOWL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "characters",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TBOWL_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bg_tiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TBOWL_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TBOWL_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TBOWL_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `tbowl` (Tecmo Bowl (World, set 1)).
pub static ROM_TBOWL: RomSetDesc = RomSetDesc {
    shortname: "tbowl",
    parent: None,
    bios: None,
    description: "Tecmo Bowl (World, set 1)",
    year: "1987",
    manufacturer: "Tecmo",
    driver_id: "tbowl",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TBOWL_REGIONS,
};

static TBOWLA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206b-4.b11",
        size: 0x8000,
        crc32: 0x8C4260B1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6206b-5.b13",
        size: 0x10000,
        crc32: 0x133C5C11,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TBOWLA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206c-24.h5",
        size: 0x10000,
        crc32: 0x040C8138,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6206c-25.h7",
        size: 0x10000,
        crc32: 0x92C3CEF5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TBOWLA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6206a-1.f11",
    size: 0x8000,
    crc32: 0x4370207B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TBOWLA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206b-14.l13",
        size: 0x8000,
        crc32: 0xCF99D0BF,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-15.l14",
        size: 0x8000,
        crc32: 0xD69248CF,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static TBOWLA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206b-8.e1",
        size: 0x10000,
        crc32: 0xB9615FFA,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-8.e4",
        size: 0x10000,
        crc32: 0x6389C719,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-7.e2",
        size: 0x10000,
        crc32: 0xD139C397,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-9.e6",
        size: 0x10000,
        crc32: 0x975DED4C,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-10.l1",
        size: 0x10000,
        crc32: 0x9B4FA82E,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-12.l4",
        size: 0x10000,
        crc32: 0x7D0030F6,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-11.l2",
        size: 0x10000,
        crc32: 0x06BF07BB,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-13.l6",
        size: 0x10000,
        crc32: 0x4AD72C16,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
];
static TBOWLA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206c-16.b11",
        size: 0x10000,
        crc32: 0x1A2FB925,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-20.d11",
        size: 0x10000,
        crc32: 0x70BB38A3,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-17.b13",
        size: 0x10000,
        crc32: 0xDE16BC10,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-21.d13",
        size: 0x10000,
        crc32: 0x41B2A910,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-18.b14",
        size: 0x10000,
        crc32: 0x0684E188,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-22.d14",
        size: 0x10000,
        crc32: 0xCF660EBC,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-19.b16",
        size: 0x10000,
        crc32: 0x71795604,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-23.d16",
        size: 0x10000,
        crc32: 0x97FBA168,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static TBOWLA_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206a-3.l18",
        size: 0x10000,
        crc32: 0x3AA24744,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6206a-2.l16",
        size: 0x10000,
        crc32: 0x1E9E5936,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TBOWLA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TBOWLA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TBOWLA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TBOWLA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "characters",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TBOWLA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bg_tiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TBOWLA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TBOWLA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TBOWLA_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `tbowla` (Tecmo Bowl (World, set 2)).
pub static ROM_TBOWLA: RomSetDesc = RomSetDesc {
    shortname: "tbowla",
    parent: Some("tbowl"),
    bios: None,
    description: "Tecmo Bowl (World, set 2)",
    year: "1987",
    manufacturer: "Tecmo",
    driver_id: "tbowl",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TBOWLA_REGIONS,
};

static TBOWLP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "4.b11", size: 0x8000, crc32: 0xDB8A4F5D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "main_data_10-25.b13",
        size: 0x10000,
        crc32: 0x133C5C11,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TBOWLP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sub_pro_10-29.h5",
        size: 0x10000,
        crc32: 0x1933A3F0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sub_data_10-25.h7",
        size: 0x10000,
        crc32: 0x7277C852,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TBOWLP_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6206_sound_10-25.f11",
    size: 0x8000,
    crc32: 0x2158472D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TBOWLP_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "14.13l",
        size: 0x8000,
        crc32: 0xF9CF60B9,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "15.15l",
        size: 0x8000,
        crc32: 0xA23F6C53,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static TBOWLP_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206b-8.e1",
        size: 0x10000,
        crc32: 0xB9615FFA,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-8.e4",
        size: 0x10000,
        crc32: 0x6389C719,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-7.e2",
        size: 0x10000,
        crc32: 0xD139C397,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-9.e6",
        size: 0x10000,
        crc32: 0x975DED4C,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-10.l1",
        size: 0x10000,
        crc32: 0x9B4FA82E,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-12.l4",
        size: 0x10000,
        crc32: 0x7D0030F6,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-11.l2",
        size: 0x10000,
        crc32: 0x06BF07BB,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-13.l6",
        size: 0x10000,
        crc32: 0x4AD72C16,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
];
static TBOWLP_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sp_7_10-16.b11",
        size: 0x10000,
        crc32: 0x807AF46A,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sp_6_10-16.d11",
        size: 0x10000,
        crc32: 0x3C5654A9,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-17.b13",
        size: 0x10000,
        crc32: 0xDE16BC10,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-21.d13",
        size: 0x10000,
        crc32: 0x41B2A910,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-18.b14",
        size: 0x10000,
        crc32: 0x0684E188,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-22.d14",
        size: 0x10000,
        crc32: 0xCF660EBC,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-19.b16",
        size: 0x10000,
        crc32: 0x71795604,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-23.d16",
        size: 0x10000,
        crc32: 0x97FBA168,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static TBOWLP_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206a-3.l18",
        size: 0x10000,
        crc32: 0x3AA24744,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6206a-2.l16",
        size: 0x10000,
        crc32: 0x1E9E5936,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TBOWLP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TBOWLP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TBOWLP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TBOWLP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "characters",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TBOWLP_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bg_tiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TBOWLP_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TBOWLP_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TBOWLP_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `tbowlp` (Tecmo Bowl (World, prototype?)).
pub static ROM_TBOWLP: RomSetDesc = RomSetDesc {
    shortname: "tbowlp",
    parent: Some("tbowl"),
    bios: None,
    description: "Tecmo Bowl (World, prototype?)",
    year: "1987",
    manufacturer: "Tecmo",
    driver_id: "tbowl",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TBOWLP_REGIONS,
};

static TBOWLJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206b.4",
        size: 0x8000,
        crc32: 0x7ED3EFF7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6206b.5",
        size: 0x10000,
        crc32: 0x133C5C11,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TBOWLJ_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206c-24.h5",
        size: 0x10000,
        crc32: 0x040C8138,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6206c-25.h7",
        size: 0x10000,
        crc32: 0x92C3CEF5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TBOWLJ_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6206a-1.f11",
    size: 0x8000,
    crc32: 0x4370207B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TBOWLJ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206b-14.l13",
        size: 0x8000,
        crc32: 0xCF99D0BF,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-15.l14",
        size: 0x8000,
        crc32: 0xD69248CF,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static TBOWLJ_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206b-8.e1",
        size: 0x10000,
        crc32: 0xB9615FFA,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-8.e4",
        size: 0x10000,
        crc32: 0x6389C719,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-7.e2",
        size: 0x10000,
        crc32: 0xD139C397,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-9.e6",
        size: 0x10000,
        crc32: 0x975DED4C,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-10.l1",
        size: 0x10000,
        crc32: 0x9B4FA82E,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-12.l4",
        size: 0x10000,
        crc32: 0x7D0030F6,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-11.l2",
        size: 0x10000,
        crc32: 0x06BF07BB,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206b-13.l6",
        size: 0x10000,
        crc32: 0x4AD72C16,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
];
static TBOWLJ_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206c-16.b11",
        size: 0x10000,
        crc32: 0x1A2FB925,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-20.d11",
        size: 0x10000,
        crc32: 0x70BB38A3,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-17.b13",
        size: 0x10000,
        crc32: 0xDE16BC10,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-21.d13",
        size: 0x10000,
        crc32: 0x41B2A910,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-18.b14",
        size: 0x10000,
        crc32: 0x0684E188,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-22.d14",
        size: 0x10000,
        crc32: 0xCF660EBC,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-19.b16",
        size: 0x10000,
        crc32: 0x71795604,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6206c-23.d16",
        size: 0x10000,
        crc32: 0x97FBA168,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static TBOWLJ_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6206a-3.l18",
        size: 0x10000,
        crc32: 0x3AA24744,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6206a-2.l16",
        size: 0x10000,
        crc32: 0x1E9E5936,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static TBOWLJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TBOWLJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TBOWLJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TBOWLJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "characters",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TBOWLJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "bg_tiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TBOWLJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TBOWLJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: TBOWLJ_REG_6_ENTRIES,
    },
];
/// ROM set descriptor for `tbowlj` (Tecmo Bowl (Japan)).
pub static ROM_TBOWLJ: RomSetDesc = RomSetDesc {
    shortname: "tbowlj",
    parent: Some("tbowl"),
    bios: None,
    description: "Tecmo Bowl (Japan)",
    year: "1987",
    manufacturer: "Tecmo",
    driver_id: "tbowl",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TBOWLJ_REGIONS,
};

// ============================================================================
// lvcards.cpp -> driver_id "lvcards" (4 sets)
// ============================================================================

static LVCARDS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "lc1.bin",
        size: 0x4000,
        crc32: 0x0C5FBF05,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lc2.bin",
        size: 0x2000,
        crc32: 0xDEB54548,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lc3.bin",
        size: 0x2000,
        crc32: 0x45C2BEA9,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static LVCARDS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "lc4.bin",
        size: 0x4000,
        crc32: 0xDD705389,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lc5.bin",
        size: 0x4000,
        crc32: 0xDDD1E3E5,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lc6.bin",
        size: 0x2000,
        crc32: 0x2991A6EC,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lc7.bin",
        size: 0x2000,
        crc32: 0xF1B84C56,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static LVCARDS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "3.7c", size: 0x100, crc32: 0x0C2EAD4A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2.7b", size: 0x100, crc32: 0xF4BC51E2, offset: 0x100, flags: RomFlags::NONE },
    RomEntry { name: "1.7a", size: 0x100, crc32: 0xE40F2363, offset: 0x200, flags: RomFlags::NONE },
];
static LVCARDS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LVCARDS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LVCARDS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: LVCARDS_REG_2_ENTRIES,
    },
];
/// ROM set descriptor for `lvcards` (Lovely Cards).
pub static ROM_LVCARDS: RomSetDesc = RomSetDesc {
    shortname: "lvcards",
    parent: None,
    bios: None,
    description: "Lovely Cards",
    year: "1985",
    manufacturer: "Tehkan",
    driver_id: "lvcards",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 5,
    uses_pointer: false,
    uses_analog: false,
    regions: LVCARDS_REGIONS,
};

static LVCARDSA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.l4", size: 0x4000, crc32: 0x81A25F70, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.k4",
        size: 0x2000,
        crc32: 0xD1C72FC2,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.h4",
        size: 0x2000,
        crc32: 0x45CB4B4F,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static LVCARDSA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "4.f4", size: 0x4000, crc32: 0xDD705389, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5.d4",
        size: 0x4000,
        crc32: 0x60841508,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.c4",
        size: 0x2000,
        crc32: 0x2991A6EC,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.a4",
        size: 0x2000,
        crc32: 0xF1B84C56,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static LVCARDSA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7052.c7",
        size: 0x100,
        crc32: 0xC8DDD9D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7052.b7",
        size: 0x100,
        crc32: 0xA7F37CB0,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7052.a7",
        size: 0x100,
        crc32: 0xDCB970FD,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static LVCARDSA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LVCARDSA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LVCARDSA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: LVCARDSA_REG_2_ENTRIES,
    },
];
/// ROM set descriptor for `lvcardsa` (Lovely Cards (encrypted)).
pub static ROM_LVCARDSA: RomSetDesc = RomSetDesc {
    shortname: "lvcardsa",
    parent: Some("lvcards"),
    bios: None,
    description: "Lovely Cards (encrypted)",
    year: "1985",
    manufacturer: "Tehkan",
    driver_id: "lvcards",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 5,
    uses_pointer: false,
    uses_analog: false,
    regions: LVCARDSA_REGIONS,
};

static LVPOKER_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "lp1.bin",
        size: 0x4000,
        crc32: 0xECFEFA91,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lp2.bin",
        size: 0x2000,
        crc32: 0x06D5484F,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lp3.bin",
        size: 0x2000,
        crc32: 0x05E17DE8,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static LVPOKER_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "lp4.bin",
        size: 0x4000,
        crc32: 0x04FD2A6B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lp5.bin",
        size: 0x4000,
        crc32: 0x9B5B531C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lc6.bin",
        size: 0x2000,
        crc32: 0x2991A6EC,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lp7.bin",
        size: 0x2000,
        crc32: 0x217E9CFB,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static LVPOKER_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "3.7c", size: 0x100, crc32: 0x0C2EAD4A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2.7b", size: 0x100, crc32: 0xF4BC51E2, offset: 0x100, flags: RomFlags::NONE },
    RomEntry { name: "1.7a", size: 0x100, crc32: 0xE40F2363, offset: 0x200, flags: RomFlags::NONE },
];
static LVPOKER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LVPOKER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LVPOKER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: LVPOKER_REG_2_ENTRIES,
    },
];
/// ROM set descriptor for `lvpoker` (Lovely Poker).
pub static ROM_LVPOKER: RomSetDesc = RomSetDesc {
    shortname: "lvpoker",
    parent: Some("lvcards"),
    bios: None,
    description: "Lovely Poker",
    year: "1985",
    manufacturer: "Tehkan",
    driver_id: "lvcards",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 5,
    uses_pointer: false,
    uses_analog: false,
    regions: LVPOKER_REGIONS,
};

static PONTTEHK_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ponttehk.001",
        size: 0x4000,
        crc32: 0x1F8C1B38,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ponttehk.002",
        size: 0x2000,
        crc32: 0xBEFB4F48,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PONTTEHK_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ponttehk.003",
        size: 0x2000,
        crc32: 0xA6A91B3D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ponttehk.004",
        size: 0x2000,
        crc32: 0x976ED924,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ponttehk.005",
        size: 0x2000,
        crc32: 0x2B8E8CA7,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ponttehk.006",
        size: 0x2000,
        crc32: 0x6BC23965,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];
static PONTTEHK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pon24s10.003",
        size: 0x100,
        crc32: 0x4623B7F3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pon24s10.002",
        size: 0x100,
        crc32: 0x117E1B67,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pon24s10.001",
        size: 0x100,
        crc32: 0xC64ECEE8,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static PONTTEHK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PONTTEHK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: PONTTEHK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: PONTTEHK_REG_2_ENTRIES,
    },
];
/// ROM set descriptor for `ponttehk` (Pontoon (Tehkan)).
pub static ROM_PONTTEHK: RomSetDesc = RomSetDesc {
    shortname: "ponttehk",
    parent: None,
    bios: None,
    description: "Pontoon (Tehkan)",
    year: "1985",
    manufacturer: "Tehkan",
    driver_id: "lvcards",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0000,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 5,
    uses_pointer: false,
    uses_analog: false,
    regions: PONTTEHK_REGIONS,
};

/// All Tecmo / Tehkan 8-bit static ROM set descriptors.
pub static ALL_ROM_SETS: &[&RomSetDesc] = &[
    &ROM_RYGAR,
    &ROM_RYGAR2,
    &ROM_RYGAR3,
    &ROM_RYGARJ,
    &ROM_RYGARJ2,
    &ROM_GEMINI,
    &ROM_GEMINIJ,
    &ROM_GEMINIB,
    &ROM_SILKWORM,
    &ROM_SILKWORMJ,
    &ROM_SILKWORMP,
    &ROM_SILKWORMB,
    &ROM_SILKWORMB2,
    &ROM_BACKFIRT,
    &ROM_BACKFIRTB,
    &ROM_BOMBJACK,
    &ROM_BOMBJACK2,
    &ROM_BOMBJACKT,
    &ROM_BOMBJACKBL,
    &ROM_CALORIE,
    &ROM_CALORIEB,
    &ROM_SOLOMON,
    &ROM_SOLOMONJ,
    &ROM_TEHKANWC,
    &ROM_TEHKANWCB,
    &ROM_TEHKANWCC,
    &ROM_TEHKANWCD,
    &ROM_TEHKANWCH,
    &ROM_GRIDIRON,
    &ROM_AAFOOTB,
    &ROM_TEEDOFF,
    &ROM_TEEDOFFJ,
    &ROM_SENJYO,
    &ROM_STARFORC,
    &ROM_STARFORCE,
    &ROM_STARFORCB,
    &ROM_STARFORCA,
    &ROM_MEGAFORC,
    &ROM_MEGAFORCU,
    &ROM_BALUBA,
    &ROM_TWCUP90,
    &ROM_TWCUP90A,
    &ROM_TWCUP90B,
    &ROM_TWCUP90C,
    &ROM_TWCUP90T,
    &ROM_PAC90,
    &ROM_TWCUP90B1,
    &ROM_TWCUP90BA,
    &ROM_TWCUP90B3,
    &ROM_TWCUP90B2,
    &ROM_TWCUP90BB,
    &ROM_EUROGAEL,
    &ROM_PBACTION,
    &ROM_PBACTION2,
    &ROM_PBACTION3,
    &ROM_PBACTION4,
    &ROM_PBACTIONT,
    &ROM_PBACTIONT2,
    &ROM_TBOWL,
    &ROM_TBOWLA,
    &ROM_TBOWLP,
    &ROM_TBOWLJ,
    &ROM_LVCARDS,
    &ROM_LVCARDSA,
    &ROM_LVPOKER,
    &ROM_PONTTEHK,
];
