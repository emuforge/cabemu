//! Static ROM set descriptors for Data East Dark Seal / Gate of Doom (`darkseal.cpp`).
//!
//! Covers all 5 sets from audited MAME `mame0289` (`src/mame/dataeast/darkseal.cpp`,
//! `BSD-3-Clause`): `darkseal` (parent), `darkseal1`, `darksealj`, `gatedoom`, and `gatedoom1`.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::darkseal::DRIVER_ID;

const DARKSEAL_SCREEN: ScreenSpec =
    ScreenSpec { width: 256, height: 240, refresh_hz: 58.0, orientation: Orientation::Horizontal };

// --- Shared ROM tables ---

static AUDIO_SHARED: &[RomEntry] = &[RomEntry {
    name: "fz_06-1.j15",
    size: 0x10000,
    crc32: 0xc482_8a6d,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static CHARS_SHARED: &[RomEntry] = &[
    RomEntry {
        name: "fz_02.j1",
        size: 0x10000,
        crc32: 0x3c9c_3012,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fz_03.j2",
        size: 0x10000,
        crc32: 0x264b_90ed,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
];

static CHARS_REV1: &[RomEntry] = &[
    RomEntry {
        name: "fz_02-1.j1",
        size: 0x10000,
        crc32: 0x3c9c_3012,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fz_03-1.j2",
        size: 0x10000,
        crc32: 0x264b_90ed,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
];

static TILES1_SHARED: &[RomEntry] = &[RomEntry {
    name: "mac-03.h3",
    size: 0x80000,
    crc32: 0x9996_f3dc,
    offset: 0x000000,
    flags: RomFlags::NONE,
}];

static TILES2_SHARED: &[RomEntry] = &[RomEntry {
    name: "mac-02.e20",
    size: 0x80000,
    crc32: 0x4950_4e89,
    offset: 0x000000,
    flags: RomFlags::NONE,
}];

static SPRITES_SHARED: &[RomEntry] = &[
    RomEntry {
        name: "mac-00.b1",
        size: 0x80000,
        crc32: 0x52ac_f1d6,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mac-01.b3",
        size: 0x80000,
        crc32: 0xb28f_7584,
        offset: 0x080000,
        flags: RomFlags::NONE,
    },
];

static OKI1_SHARED: &[RomEntry] = &[RomEntry {
    name: "fz_08.l17",
    size: 0x20000,
    crc32: 0xc9bf_68e1,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static OKI2_SHARED: &[RomEntry] = &[RomEntry {
    name: "fz_07.k14",
    size: 0x20000,
    crc32: 0x588d_d3cb,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static OKI1_REV1: &[RomEntry] = &[RomEntry {
    name: "fz_08-1.k17",
    size: 0x20000,
    crc32: 0xc9bf_68e1,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static OKI2_REV1: &[RomEntry] = &[RomEntry {
    name: "fz_07-.k14",
    size: 0x20000,
    crc32: 0x588d_d3cb,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

// --- darkseal (parent) ---

static DARKSEAL_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ga_04-3.j12",
        size: 0x20000,
        crc32: 0xbafa_d556,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ga_01-3.h14",
        size: 0x20000,
        crc32: 0xf409_050e,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ga_00.h12",
        size: 0x20000,
        crc32: 0xfbf3_ac63,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ga_05.j14",
        size: 0x20000,
        crc32: 0xd5e3_ae3f,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static DARKSEAL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0xFF, entries: DARKSEAL_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_SHARED },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: CHARS_SHARED },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: TILES1_SHARED },
    RomRegionDesc { name: "tiles2", total_size: 0x80000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: SPRITES_SHARED,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_SHARED },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: OKI2_SHARED },
];

static DARKSEAL_DESC: RomSetDesc = RomSetDesc {
    shortname: "darkseal",
    parent: None,
    bios: None,
    description: "Dark Seal (World revision 3)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DARKSEAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DARKSEAL_REGIONS,
};

// --- darkseal1 ---

static DARKSEAL1_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fz_04-4.j12",
        size: 0x20000,
        crc32: 0xa1a9_85a9,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fz_01-1.h14",
        size: 0x20000,
        crc32: 0x98bd_2940,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fz_00-2.h12",
        size: 0x20000,
        crc32: 0xfbf3_ac63,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fz_05-2.j14",
        size: 0x20000,
        crc32: 0xd5e3_ae3f,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static DARKSEAL1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: DARKSEAL1_MAIN,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_SHARED },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: CHARS_REV1 },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: TILES1_SHARED },
    RomRegionDesc { name: "tiles2", total_size: 0x80000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: SPRITES_SHARED,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_REV1 },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: OKI2_REV1 },
];

static DARKSEAL1_DESC: RomSetDesc = RomSetDesc {
    shortname: "darkseal1",
    parent: Some("darkseal"),
    bios: None,
    description: "Dark Seal (World revision 1)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DARKSEAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DARKSEAL1_REGIONS,
};

// --- darksealj ---

static DARKSEALJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fz_04-4.j12",
        size: 0x20000,
        crc32: 0x817f_aa2c,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fz_01-4.h14",
        size: 0x20000,
        crc32: 0x373c_aeee,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fz_00-2.h12",
        size: 0x20000,
        crc32: 0x1ab9_9aa7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fz_05-2.j14",
        size: 0x20000,
        crc32: 0x3374_ef8c,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static DARKSEALJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: DARKSEALJ_MAIN,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_SHARED },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: CHARS_SHARED },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: TILES1_SHARED },
    RomRegionDesc { name: "tiles2", total_size: 0x80000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: SPRITES_SHARED,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_SHARED },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: OKI2_SHARED },
];

static DARKSEALJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "darksealj",
    parent: Some("darkseal"),
    bios: None,
    description: "Dark Seal (Japan revision 4)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DARKSEAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DARKSEALJ_REGIONS,
};

// --- gatedoom ---

static GATEDOOM_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "gb_04-4.j12",
        size: 0x20000,
        crc32: 0x8e3a_0bfd,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gb_01-4.h14",
        size: 0x20000,
        crc32: 0x8d0f_d383,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gb_00.h12",
        size: 0x20000,
        crc32: 0xa88c_16a1,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gb_05.j14",
        size: 0x20000,
        crc32: 0x252d_7e14,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static GATEDOOM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0xFF, entries: GATEDOOM_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_SHARED },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: CHARS_SHARED },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: TILES1_SHARED },
    RomRegionDesc { name: "tiles2", total_size: 0x80000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: SPRITES_SHARED,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_SHARED },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: OKI2_SHARED },
];

static GATEDOOM_DESC: RomSetDesc = RomSetDesc {
    shortname: "gatedoom",
    parent: Some("darkseal"),
    bios: None,
    description: "Gate of Doom (US revision 4)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DARKSEAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GATEDOOM_REGIONS,
};

// --- gatedoom1 ---

static GATEDOOM1_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "gb_04.j12",
        size: 0x20000,
        crc32: 0x4c3b_bd2b,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gb_01.h14",
        size: 0x20000,
        crc32: 0x59e3_67f4,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gb_00.h12",
        size: 0x20000,
        crc32: 0xa88c_16a1,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gb_05.j14",
        size: 0x20000,
        crc32: 0x252d_7e14,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static GATEDOOM1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: GATEDOOM1_MAIN,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_SHARED },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: CHARS_SHARED },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: TILES1_SHARED },
    RomRegionDesc { name: "tiles2", total_size: 0x80000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: SPRITES_SHARED,
    },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_SHARED },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: OKI2_SHARED },
];

static GATEDOOM1_DESC: RomSetDesc = RomSetDesc {
    shortname: "gatedoom1",
    parent: Some("darkseal"),
    bios: None,
    description: "Gate of Doom (US revision 1)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DARKSEAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GATEDOOM1_REGIONS,
};

/// Static ROM set descriptors for the Dark Seal / Gate of Doom board family (5 sets).
pub static ROM_SETS: &[&RomSetDesc] =
    &[&DARKSEAL_DESC, &DARKSEAL1_DESC, &DARKSEALJ_DESC, &GATEDOOM_DESC, &GATEDOOM1_DESC];
