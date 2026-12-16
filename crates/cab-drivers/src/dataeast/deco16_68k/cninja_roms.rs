//! Static ROM set manifests for Data East Caveman Ninja / Edward Randy / RoboCop 2 / Mutant Fighter hardware (20 sets).
//!
//! Derived from audited MAME `mame0289` (`src/mame/dataeast/cninja.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::cninja::DRIVER_ID;

static EDRANDY_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gg-00-2.k1",
        size: 0x20000,
        crc32: 0xCE1BA964,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gg-04-2.k3",
        size: 0x20000,
        crc32: 0x24CAED19,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gg-01-2.j1",
        size: 0x20000,
        crc32: 0x33677B80,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gg-05-2.j3",
        size: 0x20000,
        crc32: 0x79A68CA6,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-02.h1",
        size: 0x20000,
        crc32: 0xC2969FBB,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-06.h3",
        size: 0x20000,
        crc32: 0x5C2E6418,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-03.f1",
        size: 0x20000,
        crc32: 0x5E7B19A8,
        offset: 0xc0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-07.f3",
        size: 0x20000,
        crc32: 0x5EB819A1,
        offset: 0xc0001,
        flags: RomFlags::SKIP_1,
    },
];

static EDRANDY_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ge-09.k13",
    size: 0x10000,
    crc32: 0x9F94C60B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDY_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gg-10.y6",
        size: 0x10000,
        crc32: 0xB96C6CBE,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gg-11.z6",
        size: 0x10000,
        crc32: 0xEE567448,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static EDRANDY_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mad-00",
        size: 0x80000,
        crc32: 0x3735B22D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-01",
        size: 0x80000,
        crc32: 0x7BB13E1C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static EDRANDY_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mad-02",
    size: 0x80000,
    crc32: 0x6C76FACE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDY_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mad-05",
        size: 0x80000,
        crc32: 0x3F2CCF95,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-06",
        size: 0x80000,
        crc32: 0x60871F77,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-08",
        size: 0x80000,
        crc32: 0x1B420EC8,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-11",
        size: 0x80000,
        crc32: 0x03C1F982,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-12",
        size: 0x80000,
        crc32: 0xA0BD62B6,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-03",
        size: 0x80000,
        crc32: 0xC0BFF892,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-04",
        size: 0x80000,
        crc32: 0x464F3EB9,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-07",
        size: 0x80000,
        crc32: 0xAC03466E,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-10",
        size: 0x80000,
        crc32: 0x42DA8EF0,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-09",
        size: 0x80000,
        crc32: 0x930F4900,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
];

static EDRANDY_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ge-08.j13",
    size: 0x20000,
    crc32: 0xDFE28C7B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDY_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mad-13",
    size: 0x80000,
    crc32: 0x6AB28EBA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: EDRANDY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: EDRANDY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: EDRANDY_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: EDRANDY_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: EDRANDY_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x500000,
        fill_byte: 0x0,
        entries: EDRANDY_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: EDRANDY_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: EDRANDY_REG_7_ENTRIES,
    },
];

static EDRANDY_DESC: RomSetDesc = RomSetDesc {
    shortname: "edrandy",
    parent: None,
    bios: None,
    description: "The Cliffhanger - Edward Randy (World ver 3)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 6_000_000.0 / (376.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EDRANDY_REGIONS,
};

static EDRANDY2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gg00-1.k1",
        size: 0x20000,
        crc32: 0xA029CC4A,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gg04-1.k3",
        size: 0x20000,
        crc32: 0x8B7928A4,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gg01-1.j1",
        size: 0x20000,
        crc32: 0x84360123,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gg05-1.j3",
        size: 0x20000,
        crc32: 0x0BF85D9D,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-02.h1",
        size: 0x20000,
        crc32: 0xC2969FBB,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-06.h3",
        size: 0x20000,
        crc32: 0x5C2E6418,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-03.f1",
        size: 0x20000,
        crc32: 0x5E7B19A8,
        offset: 0xc0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-07.f3",
        size: 0x20000,
        crc32: 0x5EB819A1,
        offset: 0xc0001,
        flags: RomFlags::SKIP_1,
    },
];

static EDRANDY2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ge-09.k13",
    size: 0x10000,
    crc32: 0x9F94C60B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDY2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gg-10.y6",
        size: 0x10000,
        crc32: 0xB96C6CBE,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gg-11.z6",
        size: 0x10000,
        crc32: 0xEE567448,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static EDRANDY2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mad-00",
        size: 0x80000,
        crc32: 0x3735B22D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-01",
        size: 0x80000,
        crc32: 0x7BB13E1C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static EDRANDY2_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mad-02",
    size: 0x80000,
    crc32: 0x6C76FACE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDY2_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mad-05",
        size: 0x80000,
        crc32: 0x3F2CCF95,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-06",
        size: 0x80000,
        crc32: 0x60871F77,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-08",
        size: 0x80000,
        crc32: 0x1B420EC8,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-11",
        size: 0x80000,
        crc32: 0x03C1F982,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-12",
        size: 0x80000,
        crc32: 0xA0BD62B6,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-03",
        size: 0x80000,
        crc32: 0xC0BFF892,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-04",
        size: 0x80000,
        crc32: 0x464F3EB9,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-07",
        size: 0x80000,
        crc32: 0xAC03466E,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-10",
        size: 0x80000,
        crc32: 0x42DA8EF0,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-09",
        size: 0x80000,
        crc32: 0x930F4900,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
];

static EDRANDY2_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ge-08.j13",
    size: 0x20000,
    crc32: 0xDFE28C7B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDY2_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mad-13",
    size: 0x80000,
    crc32: 0x6AB28EBA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDY2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: EDRANDY2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: EDRANDY2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: EDRANDY2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: EDRANDY2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: EDRANDY2_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x500000,
        fill_byte: 0x0,
        entries: EDRANDY2_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: EDRANDY2_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: EDRANDY2_REG_7_ENTRIES,
    },
];

static EDRANDY2_DESC: RomSetDesc = RomSetDesc {
    shortname: "edrandy2",
    parent: Some("edrandy"),
    bios: None,
    description: "The Cliffhanger - Edward Randy (World ver 2)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 6_000_000.0 / (376.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EDRANDY2_REGIONS,
};

static EDRANDY1_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1.k1",
        size: 0x20000,
        crc32: 0xF184CDAA,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "5.k3",
        size: 0x20000,
        crc32: 0x7E3A4B81,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "2.j1",
        size: 0x20000,
        crc32: 0x212CD593,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6.j3",
        size: 0x20000,
        crc32: 0x4A96FB07,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-02.h1",
        size: 0x20000,
        crc32: 0xC2969FBB,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-06.h3",
        size: 0x20000,
        crc32: 0x5C2E6418,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-03.f1",
        size: 0x20000,
        crc32: 0x5E7B19A8,
        offset: 0xc0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-07.f3",
        size: 0x20000,
        crc32: 0x5EB819A1,
        offset: 0xc0001,
        flags: RomFlags::SKIP_1,
    },
];

static EDRANDY1_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ge-09.k13",
    size: 0x10000,
    crc32: 0x9F94C60B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDY1_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ge-10.y6",
        size: 0x10000,
        crc32: 0x2528D795,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-11.z6",
        size: 0x10000,
        crc32: 0xE34A931E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static EDRANDY1_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mad-00",
        size: 0x80000,
        crc32: 0x3735B22D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-01",
        size: 0x80000,
        crc32: 0x7BB13E1C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static EDRANDY1_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mad-02",
    size: 0x80000,
    crc32: 0x6C76FACE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDY1_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mad-05",
        size: 0x80000,
        crc32: 0x3F2CCF95,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-06",
        size: 0x80000,
        crc32: 0x60871F77,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-08",
        size: 0x80000,
        crc32: 0x1B420EC8,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-11",
        size: 0x80000,
        crc32: 0x03C1F982,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-12",
        size: 0x80000,
        crc32: 0xA0BD62B6,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-03",
        size: 0x80000,
        crc32: 0xC0BFF892,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-04",
        size: 0x80000,
        crc32: 0x464F3EB9,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-07",
        size: 0x80000,
        crc32: 0xAC03466E,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-10",
        size: 0x80000,
        crc32: 0x42DA8EF0,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-09",
        size: 0x80000,
        crc32: 0x930F4900,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
];

static EDRANDY1_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ge-08.j13",
    size: 0x20000,
    crc32: 0xDFE28C7B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDY1_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mad-13",
    size: 0x80000,
    crc32: 0x6AB28EBA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDY1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: EDRANDY1_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: EDRANDY1_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: EDRANDY1_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: EDRANDY1_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: EDRANDY1_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x500000,
        fill_byte: 0x0,
        entries: EDRANDY1_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: EDRANDY1_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: EDRANDY1_REG_7_ENTRIES,
    },
];

static EDRANDY1_DESC: RomSetDesc = RomSetDesc {
    shortname: "edrandy1",
    parent: Some("edrandy"),
    bios: None,
    description: "The Cliffhanger - Edward Randy (World ver 1)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 6_000_000.0 / (376.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EDRANDY1_REGIONS,
};

static EDRANDYJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ge-00-2.k1",
        size: 0x20000,
        crc32: 0xB3D2403C,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-04-2.k3",
        size: 0x20000,
        crc32: 0x8A9624D6,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-01-2.j1",
        size: 0x20000,
        crc32: 0x84360123,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-05-2.j3",
        size: 0x20000,
        crc32: 0x0BF85D9D,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-02.h1",
        size: 0x20000,
        crc32: 0xC2969FBB,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-06.h3",
        size: 0x20000,
        crc32: 0x5C2E6418,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-03.f1",
        size: 0x20000,
        crc32: 0x5E7B19A8,
        offset: 0xc0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-07.f3",
        size: 0x20000,
        crc32: 0x5EB819A1,
        offset: 0xc0001,
        flags: RomFlags::SKIP_1,
    },
];

static EDRANDYJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ge-09.k13",
    size: 0x10000,
    crc32: 0x9F94C60B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDYJ_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ge-10.y6",
        size: 0x10000,
        crc32: 0x2528D795,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge-11.z6",
        size: 0x10000,
        crc32: 0xE34A931E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static EDRANDYJ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mad-00",
        size: 0x80000,
        crc32: 0x3735B22D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-01",
        size: 0x80000,
        crc32: 0x7BB13E1C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static EDRANDYJ_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mad-02",
    size: 0x80000,
    crc32: 0x6C76FACE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDYJ_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mad-05",
        size: 0x80000,
        crc32: 0x3F2CCF95,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-06",
        size: 0x80000,
        crc32: 0x60871F77,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-08",
        size: 0x80000,
        crc32: 0x1B420EC8,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-11",
        size: 0x80000,
        crc32: 0x03C1F982,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-12",
        size: 0x80000,
        crc32: 0xA0BD62B6,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-03",
        size: 0x80000,
        crc32: 0xC0BFF892,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-04",
        size: 0x80000,
        crc32: 0x464F3EB9,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-07",
        size: 0x80000,
        crc32: 0xAC03466E,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-10",
        size: 0x80000,
        crc32: 0x42DA8EF0,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mad-09",
        size: 0x80000,
        crc32: 0x930F4900,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
];

static EDRANDYJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ge-08.j13",
    size: 0x20000,
    crc32: 0xDFE28C7B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDYJ_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mad-13",
    size: 0x80000,
    crc32: 0x6AB28EBA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static EDRANDYJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: EDRANDYJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: EDRANDYJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: EDRANDYJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: EDRANDYJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: EDRANDYJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x500000,
        fill_byte: 0x0,
        entries: EDRANDYJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: EDRANDYJ_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: EDRANDYJ_REG_7_ENTRIES,
    },
];

static EDRANDYJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "edrandyj",
    parent: Some("edrandy"),
    bios: None,
    description: "The Cliffhanger - Edward Randy (Japan ver 3)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 6_000_000.0 / (376.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EDRANDYJ_REGIONS,
};

static CNINJA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gn-02-3.1k",
        size: 0x20000,
        crc32: 0x39AEA12A,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-05-2.3k",
        size: 0x20000,
        crc32: 0x0F4360EF,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-01-2.1j",
        size: 0x20000,
        crc32: 0xF740EF7E,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-04-2.3j",
        size: 0x20000,
        crc32: 0xC98FCB62,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-00.1h",
        size: 0x20000,
        crc32: 0x0B110B16,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-03.1k",
        size: 0x20000,
        crc32: 0x1E28E697,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static CNINJA_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gl-07.13k",
    size: 0x10000,
    crc32: 0xCA8BEF96,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gl-08.6y",
        size: 0x10000,
        crc32: 0x33A2B400,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gl-09.6z",
        size: 0x10000,
        crc32: 0x5A2D4752,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static CNINJA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mag-02.4z",
    size: 0x80000,
    crc32: 0xDE89C69A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mag-00.1y",
        size: 0x80000,
        crc32: 0xA8F05D33,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-01.1z",
        size: 0x80000,
        crc32: 0x5B399EED,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static CNINJA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mag-05.12y",
        size: 0x80000,
        crc32: 0x56A53254,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-06.12z",
        size: 0x80000,
        crc32: 0x82D44749,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-03.9y",
        size: 0x80000,
        crc32: 0x2220EB9F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-04.9z",
        size: 0x80000,
        crc32: 0x144B94CC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];

static CNINJA_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gl-06.13j",
    size: 0x20000,
    crc32: 0xD92E519D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJA_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mag-07.13f",
    size: 0x80000,
    crc32: 0x08EB5264,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xc0000,
        fill_byte: 0x0,
        entries: CNINJA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: CNINJA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: CNINJA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: CNINJA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: CNINJA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: CNINJA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: CNINJA_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: CNINJA_REG_7_ENTRIES,
    },
];

static CNINJA_DESC: RomSetDesc = RomSetDesc {
    shortname: "cninja",
    parent: None,
    bios: None,
    description: "Caveman Ninja (World ver 4)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 6_000_000.0 / (376.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CNINJA_REGIONS,
};

static CNINJA1_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gn-02.1k",
        size: 0x20000,
        crc32: 0xA6C40959,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-05.3k",
        size: 0x20000,
        crc32: 0xA002CBE4,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-01.1j",
        size: 0x20000,
        crc32: 0x18F0527C,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-04.3j",
        size: 0x20000,
        crc32: 0xEA4B6D53,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-00.1h",
        size: 0x20000,
        crc32: 0x0B110B16,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-03.1k",
        size: 0x20000,
        crc32: 0x1E28E697,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static CNINJA1_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gl-07.13k",
    size: 0x10000,
    crc32: 0xCA8BEF96,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJA1_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gl-08.6y",
        size: 0x10000,
        crc32: 0x33A2B400,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gl-09.6z",
        size: 0x10000,
        crc32: 0x5A2D4752,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static CNINJA1_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mag-02.4z",
    size: 0x80000,
    crc32: 0xDE89C69A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJA1_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mag-00.1y",
        size: 0x80000,
        crc32: 0xA8F05D33,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-01.1z",
        size: 0x80000,
        crc32: 0x5B399EED,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static CNINJA1_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mag-05.12y",
        size: 0x80000,
        crc32: 0x56A53254,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-06.12z",
        size: 0x80000,
        crc32: 0x82D44749,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-03.9y",
        size: 0x80000,
        crc32: 0x2220EB9F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-04.9z",
        size: 0x80000,
        crc32: 0x144B94CC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];

static CNINJA1_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gl-06.13j",
    size: 0x20000,
    crc32: 0xD92E519D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJA1_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mag-07.13f",
    size: 0x80000,
    crc32: 0x08EB5264,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJA1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xc0000,
        fill_byte: 0x0,
        entries: CNINJA1_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: CNINJA1_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: CNINJA1_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: CNINJA1_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: CNINJA1_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: CNINJA1_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: CNINJA1_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: CNINJA1_REG_7_ENTRIES,
    },
];

static CNINJA1_DESC: RomSetDesc = RomSetDesc {
    shortname: "cninja1",
    parent: Some("cninja"),
    bios: None,
    description: "Caveman Ninja (World ver 1)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 6_000_000.0 / (376.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CNINJA1_REGIONS,
};

static CNINJAU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gm-02-3.1k",
        size: 0x20000,
        crc32: 0xD931C3B1,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gm-05-2.3k",
        size: 0x20000,
        crc32: 0x7417D3FB,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gm-01-2.1j",
        size: 0x20000,
        crc32: 0x72041F7E,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gm-04-2.3j",
        size: 0x20000,
        crc32: 0x2104D005,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-00.1h",
        size: 0x20000,
        crc32: 0x0B110B16,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-03.1k",
        size: 0x20000,
        crc32: 0x1E28E697,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static CNINJAU_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gl-07.13k",
    size: 0x10000,
    crc32: 0xCA8BEF96,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJAU_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gl-08.6y",
        size: 0x10000,
        crc32: 0x33A2B400,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gl-09.6z",
        size: 0x10000,
        crc32: 0x5A2D4752,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static CNINJAU_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mag-02.4z",
    size: 0x80000,
    crc32: 0xDE89C69A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJAU_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mag-00.1y",
        size: 0x80000,
        crc32: 0xA8F05D33,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-01.1z",
        size: 0x80000,
        crc32: 0x5B399EED,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static CNINJAU_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mag-05.12y",
        size: 0x80000,
        crc32: 0x56A53254,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-06.12z",
        size: 0x80000,
        crc32: 0x82D44749,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-03.9y",
        size: 0x80000,
        crc32: 0x2220EB9F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-04.9z",
        size: 0x80000,
        crc32: 0x144B94CC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];

static CNINJAU_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gl-06.13j",
    size: 0x20000,
    crc32: 0xD92E519D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJAU_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mag-07.13f",
    size: 0x80000,
    crc32: 0x08EB5264,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJAU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xc0000,
        fill_byte: 0x0,
        entries: CNINJAU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: CNINJAU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: CNINJAU_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: CNINJAU_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: CNINJAU_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: CNINJAU_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: CNINJAU_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: CNINJAU_REG_7_ENTRIES,
    },
];

static CNINJAU_DESC: RomSetDesc = RomSetDesc {
    shortname: "cninjau",
    parent: Some("cninja"),
    bios: None,
    description: "Caveman Ninja (US ver 4)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 6_000_000.0 / (376.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CNINJAU_REGIONS,
};

static JOEMAC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gl-02-2.1k",
        size: 0x20000,
        crc32: 0x80DA12E2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gl-05-2.3k",
        size: 0x20000,
        crc32: 0xFE4DBBBB,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gl-01-2.1j",
        size: 0x20000,
        crc32: 0x0B245307,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gl-04-2.3j",
        size: 0x20000,
        crc32: 0x1B331F61,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-00.1h",
        size: 0x20000,
        crc32: 0x0B110B16,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gn-03.1k",
        size: 0x20000,
        crc32: 0x1E28E697,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static JOEMAC_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gl-07.13k",
    size: 0x10000,
    crc32: 0xCA8BEF96,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static JOEMAC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gl-08.6y",
        size: 0x10000,
        crc32: 0x33A2B400,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gl-09.6z",
        size: 0x10000,
        crc32: 0x5A2D4752,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static JOEMAC_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mag-02.4z",
    size: 0x80000,
    crc32: 0xDE89C69A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static JOEMAC_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mag-00.1y",
        size: 0x80000,
        crc32: 0xA8F05D33,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-01.1z",
        size: 0x80000,
        crc32: 0x5B399EED,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static JOEMAC_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mag-05.12y",
        size: 0x80000,
        crc32: 0x56A53254,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-06.12z",
        size: 0x80000,
        crc32: 0x82D44749,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-03.9y",
        size: 0x80000,
        crc32: 0x2220EB9F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-04.9z",
        size: 0x80000,
        crc32: 0x144B94CC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];

static JOEMAC_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gl-06.13j",
    size: 0x20000,
    crc32: 0xD92E519D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static JOEMAC_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mag-07.13f",
    size: 0x80000,
    crc32: 0x08EB5264,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static JOEMAC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xc0000,
        fill_byte: 0x0,
        entries: JOEMAC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: JOEMAC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: JOEMAC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: JOEMAC_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: JOEMAC_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: JOEMAC_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: JOEMAC_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: JOEMAC_REG_7_ENTRIES,
    },
];

static JOEMAC_DESC: RomSetDesc = RomSetDesc {
    shortname: "joemac",
    parent: Some("cninja"),
    bios: None,
    description: "Tatakae Genshizin Joe & Mac (Japan ver 1)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 6_000_000.0 / (376.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JOEMAC_REGIONS,
};

static STONEAGE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sa_1_019.bin",
        size: 0x20000,
        crc32: 0x7FB8C44F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sa_1_033.bin",
        size: 0x20000,
        crc32: 0x961C752B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sa_1_018.bin",
        size: 0x20000,
        crc32: 0xA4043022,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sa_1_032.bin",
        size: 0x20000,
        crc32: 0xF52A3286,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sa_1_017.bin",
        size: 0x20000,
        crc32: 0x08D6397A,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sa_1_031.bin",
        size: 0x20000,
        crc32: 0x103079F5,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static STONEAGE_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sa_1_012.bin",
    size: 0x10000,
    crc32: 0x56058934,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STONEAGE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gl-08.rom",
        size: 0x10000,
        crc32: 0x33A2B400,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gl-09.rom",
        size: 0x10000,
        crc32: 0x5A2D4752,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static STONEAGE_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mag-02.rom",
    size: 0x80000,
    crc32: 0xDE89C69A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STONEAGE_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mag-00.rom",
        size: 0x80000,
        crc32: 0xA8F05D33,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-01.rom",
        size: 0x80000,
        crc32: 0x5B399EED,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static STONEAGE_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mag-05.rom",
        size: 0x80000,
        crc32: 0x56A53254,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-06.rom",
        size: 0x80000,
        crc32: 0x82D44749,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-03.rom",
        size: 0x80000,
        crc32: 0x2220EB9F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mag-04.rom",
        size: 0x80000,
        crc32: 0x144B94CC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];

static STONEAGE_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sa_1_069.bin",
    size: 0x40000,
    crc32: 0x2188F3CA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STONEAGE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xc0000,
        fill_byte: 0x0,
        entries: STONEAGE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: STONEAGE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: STONEAGE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: STONEAGE_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: STONEAGE_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: STONEAGE_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: STONEAGE_REG_6_ENTRIES,
    },
];

static STONEAGE_DESC: RomSetDesc = RomSetDesc {
    shortname: "stoneage",
    parent: Some("cninja"),
    bios: None,
    description: "Stoneage (bootleg of Caveman Ninja)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 6_000_000.0 / (376.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STONEAGE_REGIONS,
};

static CNINJABL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "joe mac 3.68k",
        size: 0x80000,
        crc32: 0xDC931D80,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "joe mac 4.68k",
        size: 0x40000,
        crc32: 0xE8DFE0B5,
        offset: 0x80000,
        flags: RomFlags::SWAP_16,
    },
];

static CNINJABL_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "joe mac 5.z80",
    size: 0x10000,
    crc32: 0xD791B9D7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJABL_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "joe mac 1.gfx",
        size: 0x200000,
        crc32: 0x17EA5931,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "joe mac 2.gfx",
        size: 0x200000,
        crc32: 0xCC95317B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
];

static CNINJABL_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "joe mac 6.samples",
    size: 0x80000,
    crc32: 0xDBECAD83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CNINJABL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xc0000,
        fill_byte: 0x0,
        entries: CNINJABL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: CNINJABL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfxtemp",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: CNINJABL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: CNINJABL_REG_3_ENTRIES,
    },
];

static CNINJABL_DESC: RomSetDesc = RomSetDesc {
    shortname: "cninjabl",
    parent: Some("cninja"),
    bios: None,
    description: "Caveman Ninja (bootleg)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 6_000_000.0 / (376.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CNINJABL_REGIONS,
};

static ROBOCOP2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gq-03.k1",
        size: 0x20000,
        crc32: 0xA7E90C28,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gq-07.k3",
        size: 0x20000,
        crc32: 0xD2287EC1,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gq-02.j1",
        size: 0x20000,
        crc32: 0x6777B8A0,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gq-06.j3",
        size: 0x20000,
        crc32: 0xE11E27B5,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-01-1.h1",
        size: 0x20000,
        crc32: 0xAB5356C0,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-05-1.h3",
        size: 0x20000,
        crc32: 0xCE21BDA5,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-00.f1",
        size: 0x20000,
        crc32: 0xA93369EA,
        offset: 0xc0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-04.f3",
        size: 0x20000,
        crc32: 0xEE2F6AD9,
        offset: 0xc0001,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOP2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gp-09.k13",
    size: 0x10000,
    crc32: 0x4A4E0F8D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gp10-1.y6",
        size: 0x10000,
        crc32: 0xD25D719C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gp11-1.z6",
        size: 0x10000,
        crc32: 0x030DED47,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOP2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mah-04.z4",
        size: 0x80000,
        crc32: 0x9B6CA18C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-03.y4",
        size: 0x80000,
        crc32: 0x37894DDC,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mah-01.z1",
        size: 0x80000,
        crc32: 0x26E0DFFF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-00.y1",
        size: 0x80000,
        crc32: 0x7BD69E41,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-02.a1",
        size: 0x80000,
        crc32: 0x328A247D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP2_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mah-08.y12",
        size: 0x80000,
        crc32: 0x88D310A5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-09.z12",
        size: 0x80000,
        crc32: 0xA58C43A7,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-10.a12",
        size: 0x80000,
        crc32: 0x14B770DA,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-05.y9",
        size: 0x80000,
        crc32: 0x6773E613,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-06.z9",
        size: 0x80000,
        crc32: 0x27A8808A,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-07.a9",
        size: 0x80000,
        crc32: 0x526F4190,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP2_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gp-08.j13",
    size: 0x20000,
    crc32: 0x365183B1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP2_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mah-11.f13",
    size: 0x80000,
    crc32: 0x642BC692,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROBOCOP2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: ROBOCOP2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: ROBOCOP2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROBOCOP2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x180000,
        fill_byte: 0x0,
        entries: ROBOCOP2_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x300000,
        fill_byte: 0x0,
        entries: ROBOCOP2_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: ROBOCOP2_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROBOCOP2_REG_7_ENTRIES,
    },
];

static ROBOCOP2_DESC: RomSetDesc = RomSetDesc {
    shortname: "robocop2",
    parent: None,
    bios: None,
    description: "Robocop 2 (Euro/Asia v0.10)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 7_000_000.0 / (442.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ROBOCOP2_REGIONS,
};

static ROBOCOP2U_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gp03-3.k1",
        size: 0x20000,
        crc32: 0xC016A84B,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gp07-3.k3",
        size: 0x20000,
        crc32: 0x54C541AE,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gp02-3.j1",
        size: 0x20000,
        crc32: 0x6777B8A0,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gp06-3.j3",
        size: 0x20000,
        crc32: 0x73B8CF96,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gp01-.h1",
        size: 0x20000,
        crc32: 0xAB5356C0,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gp05-.h3",
        size: 0x20000,
        crc32: 0xCE21BDA5,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gp00-.f1",
        size: 0x20000,
        crc32: 0xA93369EA,
        offset: 0xc0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gp04-.f3",
        size: 0x20000,
        crc32: 0xEE2F6AD9,
        offset: 0xc0001,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOP2U_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gp-09.k13",
    size: 0x10000,
    crc32: 0x4A4E0F8D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP2U_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gp10-1.y6",
        size: 0x10000,
        crc32: 0xD25D719C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gp11-1.z6",
        size: 0x10000,
        crc32: 0x030DED47,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOP2U_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mah-04.z4",
        size: 0x80000,
        crc32: 0x9B6CA18C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-03.y4",
        size: 0x80000,
        crc32: 0x37894DDC,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP2U_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mah-01.z1",
        size: 0x80000,
        crc32: 0x26E0DFFF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-00.y1",
        size: 0x80000,
        crc32: 0x7BD69E41,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-02.a1",
        size: 0x80000,
        crc32: 0x328A247D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP2U_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mah-08.y12",
        size: 0x80000,
        crc32: 0x88D310A5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-09.z12",
        size: 0x80000,
        crc32: 0xA58C43A7,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-10.a12",
        size: 0x80000,
        crc32: 0x14B770DA,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-05.y9",
        size: 0x80000,
        crc32: 0x6773E613,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-06.z9",
        size: 0x80000,
        crc32: 0x27A8808A,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-07.a9",
        size: 0x80000,
        crc32: 0x526F4190,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP2U_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gp-08.j13",
    size: 0x20000,
    crc32: 0x365183B1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP2U_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mah-11.f13",
    size: 0x80000,
    crc32: 0x642BC692,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP2U_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROBOCOP2U_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: ROBOCOP2U_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: ROBOCOP2U_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROBOCOP2U_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x180000,
        fill_byte: 0x0,
        entries: ROBOCOP2U_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x300000,
        fill_byte: 0x0,
        entries: ROBOCOP2U_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: ROBOCOP2U_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROBOCOP2U_REG_7_ENTRIES,
    },
];

static ROBOCOP2U_DESC: RomSetDesc = RomSetDesc {
    shortname: "robocop2u",
    parent: Some("robocop2"),
    bios: None,
    description: "Robocop 2 (US v0.10)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 7_000_000.0 / (442.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ROBOCOP2U_REGIONS,
};

static ROBOCOP2UA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "robo03.k1",
        size: 0x20000,
        crc32: 0xF4C96CC9,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "robo07.k3",
        size: 0x20000,
        crc32: 0x11E53A7C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "robo02.j1",
        size: 0x20000,
        crc32: 0xFA086A0D,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "robo06.j3",
        size: 0x20000,
        crc32: 0x703B49D0,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-01-1.h1",
        size: 0x20000,
        crc32: 0xAB5356C0,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-05-1.h3",
        size: 0x20000,
        crc32: 0xCE21BDA5,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-00.f1",
        size: 0x20000,
        crc32: 0xA93369EA,
        offset: 0xc0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-04.f3",
        size: 0x20000,
        crc32: 0xEE2F6AD9,
        offset: 0xc0001,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOP2UA_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gp-09.k13",
    size: 0x10000,
    crc32: 0x4A4E0F8D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP2UA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gp10-1.y6",
        size: 0x10000,
        crc32: 0xD25D719C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gp11-1.z6",
        size: 0x10000,
        crc32: 0x030DED47,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOP2UA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mah-04.z4",
        size: 0x80000,
        crc32: 0x9B6CA18C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-03.y4",
        size: 0x80000,
        crc32: 0x37894DDC,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP2UA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mah-01.z1",
        size: 0x80000,
        crc32: 0x26E0DFFF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-00.y1",
        size: 0x80000,
        crc32: 0x7BD69E41,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-02.a1",
        size: 0x80000,
        crc32: 0x328A247D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP2UA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mah-08.y12",
        size: 0x80000,
        crc32: 0x88D310A5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-09.z12",
        size: 0x80000,
        crc32: 0xA58C43A7,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-10.a12",
        size: 0x80000,
        crc32: 0x14B770DA,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-05.y9",
        size: 0x80000,
        crc32: 0x6773E613,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-06.z9",
        size: 0x80000,
        crc32: 0x27A8808A,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-07.a9",
        size: 0x80000,
        crc32: 0x526F4190,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP2UA_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gp-08.j13",
    size: 0x20000,
    crc32: 0x365183B1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP2UA_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mah-11.f13",
    size: 0x80000,
    crc32: 0x642BC692,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP2UA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROBOCOP2UA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: ROBOCOP2UA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: ROBOCOP2UA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROBOCOP2UA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x180000,
        fill_byte: 0x0,
        entries: ROBOCOP2UA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x300000,
        fill_byte: 0x0,
        entries: ROBOCOP2UA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: ROBOCOP2UA_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROBOCOP2UA_REG_7_ENTRIES,
    },
];

static ROBOCOP2UA_DESC: RomSetDesc = RomSetDesc {
    shortname: "robocop2ua",
    parent: Some("robocop2"),
    bios: None,
    description: "Robocop 2 (US v0.05)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 7_000_000.0 / (442.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ROBOCOP2UA_REGIONS,
};

static ROBOCOP2J_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "go-03-1.k1",
        size: 0x20000,
        crc32: 0x52506608,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-07-1.k3",
        size: 0x20000,
        crc32: 0x739CDA17,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-02-1.j1",
        size: 0x20000,
        crc32: 0x48C0ACE9,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-06-1.j3",
        size: 0x20000,
        crc32: 0x41ABEC87,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-01-1.h1",
        size: 0x20000,
        crc32: 0xAB5356C0,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-05-1.h3",
        size: 0x20000,
        crc32: 0xCE21BDA5,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-00.f1",
        size: 0x20000,
        crc32: 0xA93369EA,
        offset: 0xc0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "go-04.f3",
        size: 0x20000,
        crc32: 0xEE2F6AD9,
        offset: 0xc0001,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOP2J_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gp-09.k13",
    size: 0x10000,
    crc32: 0x4A4E0F8D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP2J_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gp10-1.y6",
        size: 0x10000,
        crc32: 0xD25D719C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gp11-1.z6",
        size: 0x10000,
        crc32: 0x030DED47,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];

static ROBOCOP2J_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mah-04.z4",
        size: 0x80000,
        crc32: 0x9B6CA18C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-03.y4",
        size: 0x80000,
        crc32: 0x37894DDC,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP2J_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mah-01.z1",
        size: 0x80000,
        crc32: 0x26E0DFFF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-00.y1",
        size: 0x80000,
        crc32: 0x7BD69E41,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-02.a1",
        size: 0x80000,
        crc32: 0x328A247D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP2J_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mah-08.y12",
        size: 0x80000,
        crc32: 0x88D310A5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-09.z12",
        size: 0x80000,
        crc32: 0xA58C43A7,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-10.a12",
        size: 0x80000,
        crc32: 0x14B770DA,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-05.y9",
        size: 0x80000,
        crc32: 0x6773E613,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-06.z9",
        size: 0x80000,
        crc32: 0x27A8808A,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mah-07.a9",
        size: 0x80000,
        crc32: 0x526F4190,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
];

static ROBOCOP2J_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gp-08.j13",
    size: 0x20000,
    crc32: 0x365183B1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP2J_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mah-11.f13",
    size: 0x80000,
    crc32: 0x642BC692,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROBOCOP2J_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROBOCOP2J_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: ROBOCOP2J_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: ROBOCOP2J_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROBOCOP2J_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x180000,
        fill_byte: 0x0,
        entries: ROBOCOP2J_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x300000,
        fill_byte: 0x0,
        entries: ROBOCOP2J_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: ROBOCOP2J_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROBOCOP2J_REG_7_ENTRIES,
    },
];

static ROBOCOP2J_DESC: RomSetDesc = RomSetDesc {
    shortname: "robocop2j",
    parent: Some("robocop2"),
    bios: None,
    description: "Robocop 2 (Japan v0.11)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 7_000_000.0 / (442.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ROBOCOP2J_REGIONS,
};

static MUTANTF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hd-03-4.2c",
        size: 0x20000,
        crc32: 0x94859545,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-00-4.2a",
        size: 0x20000,
        crc32: 0x3CDB648F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-04-1.4c",
        size: 0x20000,
        crc32: 0xFD2EA8D7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-01-1.4a",
        size: 0x20000,
        crc32: 0x48A247AC,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hd-12.21j",
    size: 0x10000,
    crc32: 0x13D55F11,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hd-06-1.8d",
        size: 0x10000,
        crc32: 0x8B7A558B,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-07-1.9d",
        size: 0x10000,
        crc32: 0xD2A3D449,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-00.8a",
    size: 0x80000,
    crc32: 0xE56F528D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maf-01.9a",
        size: 0x80000,
        crc32: 0xC3D5173D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-02.11a",
        size: 0x80000,
        crc32: 0x0B37D849,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static MUTANTF_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maf-06.18d",
        size: 0x100000,
        crc32: 0xF5C7A9B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-07.20d",
        size: 0x100000,
        crc32: 0xFD6008A3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-08.21d",
        size: 0x80000,
        crc32: 0xE41CF1E7,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-03.18a",
        size: 0x100000,
        crc32: 0xF4366D2C,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-04.20a",
        size: 0x100000,
        crc32: 0x0C8F654E,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-05.21a",
        size: 0x80000,
        crc32: 0xB0CFEB80,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
];

static MUTANTF_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hf-08.15a",
        size: 0x10000,
        crc32: 0x93B7279F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-09.17a",
        size: 0x10000,
        crc32: 0x05E2C074,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-10.15c",
        size: 0x10000,
        crc32: 0x9B06F418,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-11.17c",
        size: 0x10000,
        crc32: 0x3859A531,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-10.20l",
    size: 0x40000,
    crc32: 0x7C57F48B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-09.18l",
    size: 0x80000,
    crc32: 0x28E7ED81,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: MUTANTF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0xa0000,
        fill_byte: 0x0,
        entries: MUTANTF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: MUTANTF_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x500000,
        fill_byte: 0x0,
        entries: MUTANTF_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: MUTANTF_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: MUTANTF_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF_REG_8_ENTRIES,
    },
];

static MUTANTF_DESC: RomSetDesc = RomSetDesc {
    shortname: "mutantf",
    parent: None,
    bios: None,
    description: "Mutant Fighter (World ver EM-5)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 7_000_000.0 / (442.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MUTANTF_REGIONS,
};

static MUTANTF4_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hd-03-3.2c",
        size: 0x20000,
        crc32: 0xE6F53574,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-00-3.2a",
        size: 0x20000,
        crc32: 0xD3055454,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-04-1.4c",
        size: 0x20000,
        crc32: 0xFD2EA8D7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-01-1.4a",
        size: 0x20000,
        crc32: 0x48A247AC,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF4_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hd-12.21j",
    size: 0x10000,
    crc32: 0x13D55F11,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF4_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hd-06-1.8d",
        size: 0x10000,
        crc32: 0x8B7A558B,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-07-1.9d",
        size: 0x10000,
        crc32: 0xD2A3D449,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF4_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-00.8a",
    size: 0x80000,
    crc32: 0xE56F528D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF4_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maf-01.9a",
        size: 0x80000,
        crc32: 0xC3D5173D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-02.11a",
        size: 0x80000,
        crc32: 0x0B37D849,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static MUTANTF4_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maf-06.18d",
        size: 0x100000,
        crc32: 0xF5C7A9B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-07.20d",
        size: 0x100000,
        crc32: 0xFD6008A3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-08.21d",
        size: 0x80000,
        crc32: 0xE41CF1E7,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-03.18a",
        size: 0x100000,
        crc32: 0xF4366D2C,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-04.20a",
        size: 0x100000,
        crc32: 0x0C8F654E,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-05.21a",
        size: 0x80000,
        crc32: 0xB0CFEB80,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
];

static MUTANTF4_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hf-08.15a",
        size: 0x10000,
        crc32: 0x93B7279F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-09.17a",
        size: 0x10000,
        crc32: 0x05E2C074,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-10.15c",
        size: 0x10000,
        crc32: 0x9B06F418,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-11.17c",
        size: 0x10000,
        crc32: 0x3859A531,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF4_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-10.20l",
    size: 0x40000,
    crc32: 0x7C57F48B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF4_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-09.18l",
    size: 0x80000,
    crc32: 0x28E7ED81,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF4_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: MUTANTF4_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0xa0000,
        fill_byte: 0x0,
        entries: MUTANTF4_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF4_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: MUTANTF4_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x500000,
        fill_byte: 0x0,
        entries: MUTANTF4_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: MUTANTF4_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: MUTANTF4_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF4_REG_8_ENTRIES,
    },
];

static MUTANTF4_DESC: RomSetDesc = RomSetDesc {
    shortname: "mutantf4",
    parent: Some("mutantf"),
    bios: None,
    description: "Mutant Fighter (World ver EM-4)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 7_000_000.0 / (442.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MUTANTF4_REGIONS,
};

static MUTANTF3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hd-03-2.2c",
        size: 0x20000,
        crc32: 0x0586C4FA,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-00-2.2a",
        size: 0x20000,
        crc32: 0x6F8EC48E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-04-1.4c",
        size: 0x20000,
        crc32: 0xFD2EA8D7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-01-1.4a",
        size: 0x20000,
        crc32: 0x48A247AC,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF3_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hd-12.21j",
    size: 0x10000,
    crc32: 0x13D55F11,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF3_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hd-06-1.8d",
        size: 0x10000,
        crc32: 0x8B7A558B,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-07-1.9d",
        size: 0x10000,
        crc32: 0xD2A3D449,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF3_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-00.8a",
    size: 0x80000,
    crc32: 0xE56F528D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF3_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maf-01.9a",
        size: 0x80000,
        crc32: 0xC3D5173D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-02.11a",
        size: 0x80000,
        crc32: 0x0B37D849,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static MUTANTF3_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maf-06.18d",
        size: 0x100000,
        crc32: 0xF5C7A9B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-07.20d",
        size: 0x100000,
        crc32: 0xFD6008A3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-08.21d",
        size: 0x80000,
        crc32: 0xE41CF1E7,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-03.18a",
        size: 0x100000,
        crc32: 0xF4366D2C,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-04.20a",
        size: 0x100000,
        crc32: 0x0C8F654E,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-05.21a",
        size: 0x80000,
        crc32: 0xB0CFEB80,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
];

static MUTANTF3_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hf-08.15a",
        size: 0x10000,
        crc32: 0x93B7279F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-09.17a",
        size: 0x10000,
        crc32: 0x05E2C074,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-10.15c",
        size: 0x10000,
        crc32: 0x9B06F418,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-11.17c",
        size: 0x10000,
        crc32: 0x3859A531,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF3_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-10.20l",
    size: 0x40000,
    crc32: 0x7C57F48B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF3_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-09.18l",
    size: 0x80000,
    crc32: 0x28E7ED81,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: MUTANTF3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0xa0000,
        fill_byte: 0x0,
        entries: MUTANTF3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF3_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: MUTANTF3_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x500000,
        fill_byte: 0x0,
        entries: MUTANTF3_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: MUTANTF3_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: MUTANTF3_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF3_REG_8_ENTRIES,
    },
];

static MUTANTF3_DESC: RomSetDesc = RomSetDesc {
    shortname: "mutantf3",
    parent: Some("mutantf"),
    bios: None,
    description: "Mutant Fighter (World ver EM-3)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 7_000_000.0 / (442.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MUTANTF3_REGIONS,
};

static MUTANTF2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hd-03-1.2c",
        size: 0x20000,
        crc32: 0x7110CEFC,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-00-1.2a",
        size: 0x20000,
        crc32: 0xB279875B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-04-1.4c",
        size: 0x20000,
        crc32: 0xFD2EA8D7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-01-1.4a",
        size: 0x20000,
        crc32: 0x48A247AC,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hd-12.21j",
    size: 0x10000,
    crc32: 0x13D55F11,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hd-06-1.8d",
        size: 0x10000,
        crc32: 0x8B7A558B,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-07-1.9d",
        size: 0x10000,
        crc32: 0xD2A3D449,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-00.8a",
    size: 0x80000,
    crc32: 0xE56F528D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maf-01.9a",
        size: 0x80000,
        crc32: 0xC3D5173D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-02.11a",
        size: 0x80000,
        crc32: 0x0B37D849,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static MUTANTF2_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maf-06.18d",
        size: 0x100000,
        crc32: 0xF5C7A9B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-07.20d",
        size: 0x100000,
        crc32: 0xFD6008A3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-08.21d",
        size: 0x80000,
        crc32: 0xE41CF1E7,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-03.18a",
        size: 0x100000,
        crc32: 0xF4366D2C,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-04.20a",
        size: 0x100000,
        crc32: 0x0C8F654E,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-05.21a",
        size: 0x80000,
        crc32: 0xB0CFEB80,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
];

static MUTANTF2_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hf-08.15a",
        size: 0x10000,
        crc32: 0x93B7279F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-09.17a",
        size: 0x10000,
        crc32: 0x05E2C074,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-10.15c",
        size: 0x10000,
        crc32: 0x9B06F418,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-11.17c",
        size: 0x10000,
        crc32: 0x3859A531,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF2_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-10.20l",
    size: 0x40000,
    crc32: 0x7C57F48B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF2_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-09.18l",
    size: 0x80000,
    crc32: 0x28E7ED81,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: MUTANTF2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0xa0000,
        fill_byte: 0x0,
        entries: MUTANTF2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: MUTANTF2_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x500000,
        fill_byte: 0x0,
        entries: MUTANTF2_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: MUTANTF2_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: MUTANTF2_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF2_REG_8_ENTRIES,
    },
];

static MUTANTF2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mutantf2",
    parent: Some("mutantf"),
    bios: None,
    description: "Mutant Fighter (World ver EM-2)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 7_000_000.0 / (442.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MUTANTF2_REGIONS,
};

static MUTANTF1_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hd-03-s.2c",
        size: 0x20000,
        crc32: 0xC80A7F4B,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-00-s.2a",
        size: 0x20000,
        crc32: 0xDDF7788D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-04-s.4c",
        size: 0x20000,
        crc32: 0xB137D6D1,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-01-s.4a",
        size: 0x20000,
        crc32: 0xD76CB272,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF1_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hd-12-s.21j",
    size: 0x10000,
    crc32: 0x13D55F11,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF1_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hd-06-s.8d",
        size: 0x10000,
        crc32: 0xC1D99CD8,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-07-s.9d",
        size: 0x10000,
        crc32: 0xB9EA3EC7,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF1_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-00.8a",
    size: 0x80000,
    crc32: 0xE56F528D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF1_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maf-01.9a",
        size: 0x80000,
        crc32: 0xC3D5173D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-02.11a",
        size: 0x80000,
        crc32: 0x0B37D849,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static MUTANTF1_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maf-06.18d",
        size: 0x100000,
        crc32: 0xF5C7A9B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-07.20d",
        size: 0x100000,
        crc32: 0xFD6008A3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-08.21d",
        size: 0x80000,
        crc32: 0xE41CF1E7,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-03.18a",
        size: 0x100000,
        crc32: 0xF4366D2C,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-04.20a",
        size: 0x100000,
        crc32: 0x0C8F654E,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-05.21a",
        size: 0x80000,
        crc32: 0xB0CFEB80,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
];

static MUTANTF1_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hd-08-s.15a",
        size: 0x10000,
        crc32: 0x93B7279F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-09-s.17a",
        size: 0x10000,
        crc32: 0x05E2C074,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-10-s.15c",
        size: 0x10000,
        crc32: 0x9B06F418,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-11-s.17c",
        size: 0x10000,
        crc32: 0x3859A531,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static MUTANTF1_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-10.20l",
    size: 0x40000,
    crc32: 0x7C57F48B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF1_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-09.18l",
    size: 0x80000,
    crc32: 0x28E7ED81,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MUTANTF1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF1_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: MUTANTF1_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0xa0000,
        fill_byte: 0x0,
        entries: MUTANTF1_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF1_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: MUTANTF1_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x500000,
        fill_byte: 0x0,
        entries: MUTANTF1_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: MUTANTF1_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: MUTANTF1_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: MUTANTF1_REG_8_ENTRIES,
    },
];

static MUTANTF1_DESC: RomSetDesc = RomSetDesc {
    shortname: "mutantf1",
    parent: Some("mutantf"),
    bios: None,
    description: "Heroes (World ver EM-1)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 7_000_000.0 / (442.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MUTANTF1_REGIONS,
};

static DEATHBRD_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hf-03-2.2c",
        size: 0x20000,
        crc32: 0xFB86FFF3,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-00-2.2a",
        size: 0x20000,
        crc32: 0x099AA422,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-04-1.4c",
        size: 0x20000,
        crc32: 0xFD2EA8D7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-01-1.4a",
        size: 0x20000,
        crc32: 0x48A247AC,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static DEATHBRD_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hd-12.21j",
    size: 0x10000,
    crc32: 0x13D55F11,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DEATHBRD_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hd-06-1.8d",
        size: 0x10000,
        crc32: 0x8B7A558B,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hd-07-1.9d",
        size: 0x10000,
        crc32: 0xD2A3D449,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static DEATHBRD_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-00.8a",
    size: 0x80000,
    crc32: 0xE56F528D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DEATHBRD_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maf-01.9a",
        size: 0x80000,
        crc32: 0xC3D5173D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-02.11a",
        size: 0x80000,
        crc32: 0x0B37D849,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static DEATHBRD_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maf-06.18d",
        size: 0x100000,
        crc32: 0xF5C7A9B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-07.20d",
        size: 0x100000,
        crc32: 0xFD6008A3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-08.21d",
        size: 0x80000,
        crc32: 0xE41CF1E7,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-03.18a",
        size: 0x100000,
        crc32: 0xF4366D2C,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-04.20a",
        size: 0x100000,
        crc32: 0x0C8F654E,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maf-05.21a",
        size: 0x80000,
        crc32: 0xB0CFEB80,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
];

static DEATHBRD_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hf-08.15a",
        size: 0x10000,
        crc32: 0x93B7279F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-09.17a",
        size: 0x10000,
        crc32: 0x05E2C074,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-10.15c",
        size: 0x10000,
        crc32: 0x9B06F418,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hf-11.17c",
        size: 0x10000,
        crc32: 0x3859A531,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
];

static DEATHBRD_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-10.20l",
    size: 0x40000,
    crc32: 0x7C57F48B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DEATHBRD_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "maf-09.18l",
    size: 0x80000,
    crc32: 0x28E7ED81,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DEATHBRD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: DEATHBRD_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: DEATHBRD_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0xa0000,
        fill_byte: 0x0,
        entries: DEATHBRD_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: DEATHBRD_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2_raw",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: DEATHBRD_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x500000,
        fill_byte: 0x0,
        entries: DEATHBRD_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: DEATHBRD_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: DEATHBRD_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: DEATHBRD_REG_8_ENTRIES,
    },
];

static DEATHBRD_DESC: RomSetDesc = RomSetDesc {
    shortname: "deathbrd",
    parent: Some("mutantf"),
    bios: None,
    description: "Death Brade (Japan ver JM-3)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 7_000_000.0 / (442.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DEATHBRD_REGIONS,
};

/// All static ROM set descriptors for `cninja` (20 sets).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &EDRANDY_DESC,
    &EDRANDY2_DESC,
    &EDRANDY1_DESC,
    &EDRANDYJ_DESC,
    &CNINJA_DESC,
    &CNINJA1_DESC,
    &CNINJAU_DESC,
    &JOEMAC_DESC,
    &STONEAGE_DESC,
    &CNINJABL_DESC,
    &ROBOCOP2_DESC,
    &ROBOCOP2U_DESC,
    &ROBOCOP2UA_DESC,
    &ROBOCOP2J_DESC,
    &MUTANTF_DESC,
    &MUTANTF4_DESC,
    &MUTANTF3_DESC,
    &MUTANTF2_DESC,
    &MUTANTF1_DESC,
    &DEATHBRD_DESC,
];
