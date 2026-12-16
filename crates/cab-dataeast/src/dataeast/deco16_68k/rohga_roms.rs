//! Static ROM set manifests for Data East Rohga / Wizard Fire / Nitro Ball / Schmeiser Robo / Hangzo hardware (16 sets).
//!
//! Derived from audited MAME `mame0289` (`src/mame/dataeast/rohga.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::rohga::DRIVER_ID;

static ROHGA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ht-00-1.2a",
        size: 0x40000,
        crc32: 0x1ED84A67,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ht-03-1.2d",
        size: 0x40000,
        crc32: 0x84E7EBF6,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mam00.8a",
        size: 0x80000,
        crc32: 0x0FA440A6,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mam07.8d",
        size: 0x80000,
        crc32: 0xF8BC7F20,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];

static ROHGA_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ha04.18p",
    size: 0x10000,
    crc32: 0xEB6608EB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ha01.13a",
        size: 0x10000,
        crc32: 0xFB8F8519,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ha02.14a",
        size: 0x10000,
        crc32: 0xAA47C17F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static ROHGA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam01.10a",
        size: 0x80000,
        crc32: 0xDBF4FBCC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam02.11a",
        size: 0x80000,
        crc32: 0xB1FAC481,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static ROHGA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam08.17d",
        size: 0x100000,
        crc32: 0xCA97A83F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam09.18d",
        size: 0x100000,
        crc32: 0x3F57D56F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static ROHGA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam05.19a",
        size: 0x100000,
        crc32: 0x307A2CD1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam06.20a",
        size: 0x100000,
        crc32: 0xA1119A2D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam10.19d",
        size: 0x100000,
        crc32: 0x99F48F9F,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam11.20d",
        size: 0x100000,
        crc32: 0xC3F12859,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam03.17a",
        size: 0x100000,
        crc32: 0xFC4DFD48,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam04.18a",
        size: 0x100000,
        crc32: 0x7D3B38BF,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
];

static ROHGA_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mam12.14p",
    size: 0x80000,
    crc32: 0x6F00B791,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGA_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mam13.15p",
    size: 0x80000,
    crc32: 0x525B9461,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: ROHGA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: ROHGA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: ROHGA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROHGA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: ROHGA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x600000,
        fill_byte: 0x0,
        entries: ROHGA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROHGA_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROHGA_REG_7_ENTRIES,
    },
];

static ROHGA_DESC: RomSetDesc = RomSetDesc {
    shortname: "rohga",
    parent: None,
    bios: None,
    description: "Rohga: Armor Force (Asia/Europe v5.0)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ROHGA_REGIONS,
};

static ROHGA1_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jd00.bin",
        size: 0x40000,
        crc32: 0xE046C77A,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jd03.bin",
        size: 0x40000,
        crc32: 0x2C5120B8,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mam00.8a",
        size: 0x80000,
        crc32: 0x0FA440A6,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mam07.8d",
        size: 0x80000,
        crc32: 0xF8BC7F20,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];

static ROHGA1_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ha04.18p",
    size: 0x10000,
    crc32: 0xEB6608EB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGA1_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ha01.13a",
        size: 0x10000,
        crc32: 0xFB8F8519,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ha02.14a",
        size: 0x10000,
        crc32: 0xAA47C17F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static ROHGA1_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam01.10a",
        size: 0x80000,
        crc32: 0xDBF4FBCC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam02.11a",
        size: 0x80000,
        crc32: 0xB1FAC481,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static ROHGA1_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam08.17d",
        size: 0x100000,
        crc32: 0xCA97A83F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam09.18d",
        size: 0x100000,
        crc32: 0x3F57D56F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static ROHGA1_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam05.19a",
        size: 0x100000,
        crc32: 0x307A2CD1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam06.20a",
        size: 0x100000,
        crc32: 0xA1119A2D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam10.19d",
        size: 0x100000,
        crc32: 0x99F48F9F,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam11.20d",
        size: 0x100000,
        crc32: 0xC3F12859,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam03.17a",
        size: 0x100000,
        crc32: 0xFC4DFD48,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam04.18a",
        size: 0x100000,
        crc32: 0x7D3B38BF,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
];

static ROHGA1_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mam12.14p",
    size: 0x80000,
    crc32: 0x6F00B791,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGA1_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mam13.15p",
    size: 0x80000,
    crc32: 0x525B9461,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGA1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: ROHGA1_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: ROHGA1_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: ROHGA1_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROHGA1_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: ROHGA1_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x600000,
        fill_byte: 0x0,
        entries: ROHGA1_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROHGA1_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROHGA1_REG_7_ENTRIES,
    },
];

static ROHGA1_DESC: RomSetDesc = RomSetDesc {
    shortname: "rohga1",
    parent: Some("rohga"),
    bios: None,
    description: "Rohga: Armor Force (Asia/Europe v3.0 set 1)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ROHGA1_REGIONS,
};

static ROHGA2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hts-00-3.2a",
        size: 0x40000,
        crc32: 0x154F02EC,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hts-03-3.2d",
        size: 0x40000,
        crc32: 0x5E69D3D8,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mam00.8a",
        size: 0x80000,
        crc32: 0x0FA440A6,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mam07.8d",
        size: 0x80000,
        crc32: 0xF8BC7F20,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];

static ROHGA2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ha04.18p",
    size: 0x10000,
    crc32: 0xEB6608EB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGA2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ha01.13a",
        size: 0x10000,
        crc32: 0xFB8F8519,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ha02.14a",
        size: 0x10000,
        crc32: 0xAA47C17F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static ROHGA2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam01.10a",
        size: 0x80000,
        crc32: 0xDBF4FBCC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam02.11a",
        size: 0x80000,
        crc32: 0xB1FAC481,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static ROHGA2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam08.17d",
        size: 0x100000,
        crc32: 0xCA97A83F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam09.18d",
        size: 0x100000,
        crc32: 0x3F57D56F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static ROHGA2_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam05.19a",
        size: 0x100000,
        crc32: 0x307A2CD1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam06.20a",
        size: 0x100000,
        crc32: 0xA1119A2D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam10.19d",
        size: 0x100000,
        crc32: 0x99F48F9F,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam11.20d",
        size: 0x100000,
        crc32: 0xC3F12859,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam03.17a",
        size: 0x100000,
        crc32: 0xFC4DFD48,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam04.18a",
        size: 0x100000,
        crc32: 0x7D3B38BF,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
];

static ROHGA2_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mam12.14p",
    size: 0x80000,
    crc32: 0x6F00B791,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGA2_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mam13.15p",
    size: 0x80000,
    crc32: 0x525B9461,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGA2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: ROHGA2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: ROHGA2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: ROHGA2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROHGA2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: ROHGA2_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x600000,
        fill_byte: 0x0,
        entries: ROHGA2_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROHGA2_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROHGA2_REG_7_ENTRIES,
    },
];

static ROHGA2_DESC: RomSetDesc = RomSetDesc {
    shortname: "rohga2",
    parent: Some("rohga"),
    bios: None,
    description: "Rohga: Armor Force (Asia/Europe v3.0 set 2)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ROHGA2_REGIONS,
};

static ROHGAH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jd00-2.2a",
        size: 0x40000,
        crc32: 0xEC70646A,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jd03-2.2d",
        size: 0x40000,
        crc32: 0x11D4C9A2,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mam00.8a",
        size: 0x80000,
        crc32: 0x0FA440A6,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mam07.8d",
        size: 0x80000,
        crc32: 0xF8BC7F20,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];

static ROHGAH_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ha04.18p",
    size: 0x10000,
    crc32: 0xEB6608EB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGAH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ha01.13a",
        size: 0x10000,
        crc32: 0xFB8F8519,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ha02.14a",
        size: 0x10000,
        crc32: 0xAA47C17F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static ROHGAH_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam01.10a",
        size: 0x80000,
        crc32: 0xDBF4FBCC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam02.11a",
        size: 0x80000,
        crc32: 0xB1FAC481,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static ROHGAH_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam08.17d",
        size: 0x100000,
        crc32: 0xCA97A83F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam09.18d",
        size: 0x100000,
        crc32: 0x3F57D56F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static ROHGAH_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam05.19a",
        size: 0x100000,
        crc32: 0x307A2CD1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam06.20a",
        size: 0x100000,
        crc32: 0xA1119A2D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam10.19d",
        size: 0x100000,
        crc32: 0x99F48F9F,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam11.20d",
        size: 0x100000,
        crc32: 0xC3F12859,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam03.17a",
        size: 0x100000,
        crc32: 0xFC4DFD48,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam04.18a",
        size: 0x100000,
        crc32: 0x7D3B38BF,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
];

static ROHGAH_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mam12.14p",
    size: 0x80000,
    crc32: 0x6F00B791,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGAH_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mam13.15p",
    size: 0x80000,
    crc32: 0x525B9461,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGAH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: ROHGAH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: ROHGAH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: ROHGAH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROHGAH_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: ROHGAH_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x600000,
        fill_byte: 0x0,
        entries: ROHGAH_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROHGAH_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROHGAH_REG_7_ENTRIES,
    },
];

static ROHGAH_DESC: RomSetDesc = RomSetDesc {
    shortname: "rohgah",
    parent: Some("rohga"),
    bios: None,
    description: "Rohga: Armor Force (Hong Kong v3.0)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ROHGAH_REGIONS,
};

static ROHGAU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ha00.2a",
        size: 0x40000,
        crc32: 0xD8D13052,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ha03.2d",
        size: 0x40000,
        crc32: 0x5F683BBF,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mam00.8a",
        size: 0x80000,
        crc32: 0x0FA440A6,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mam07.8d",
        size: 0x80000,
        crc32: 0xF8BC7F20,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];

static ROHGAU_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ha04.18p",
    size: 0x10000,
    crc32: 0xEB6608EB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGAU_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ha01.13a",
        size: 0x10000,
        crc32: 0xFB8F8519,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ha02.14a",
        size: 0x10000,
        crc32: 0xAA47C17F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static ROHGAU_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam01.10a",
        size: 0x80000,
        crc32: 0xDBF4FBCC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam02.11a",
        size: 0x80000,
        crc32: 0xB1FAC481,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static ROHGAU_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam08.17d",
        size: 0x100000,
        crc32: 0xCA97A83F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam09.18d",
        size: 0x100000,
        crc32: 0x3F57D56F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static ROHGAU_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam05.19a",
        size: 0x100000,
        crc32: 0x307A2CD1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam06.20a",
        size: 0x100000,
        crc32: 0xA1119A2D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam10.19d",
        size: 0x100000,
        crc32: 0x99F48F9F,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam11.20d",
        size: 0x100000,
        crc32: 0xC3F12859,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam03.17a",
        size: 0x100000,
        crc32: 0xFC4DFD48,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam04.18a",
        size: 0x100000,
        crc32: 0x7D3B38BF,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
];

static ROHGAU_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mam12.14p",
    size: 0x80000,
    crc32: 0x6F00B791,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGAU_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mam13.15p",
    size: 0x80000,
    crc32: 0x525B9461,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ROHGAU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: ROHGAU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: ROHGAU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: ROHGAU_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: ROHGAU_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: ROHGAU_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x600000,
        fill_byte: 0x0,
        entries: ROHGAU_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROHGAU_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: ROHGAU_REG_7_ENTRIES,
    },
];

static ROHGAU_DESC: RomSetDesc = RomSetDesc {
    shortname: "rohgau",
    parent: Some("rohga"),
    bios: None,
    description: "Rohga: Armor Force (US v1.0)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ROHGAU_REGIONS,
};

static WOLFFANG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hw_00-1.2a",
        size: 0x40000,
        crc32: 0x69DC611E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hw_03-1.2d",
        size: 0x40000,
        crc32: 0xB66D9680,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mam00.8a",
        size: 0x80000,
        crc32: 0x0FA440A6,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mam07.8d",
        size: 0x80000,
        crc32: 0xF8BC7F20,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];

static WOLFFANG_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hw_04-.18p",
    size: 0x10000,
    crc32: 0xEB6608EB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WOLFFANG_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hw_01-.13a",
        size: 0x10000,
        crc32: 0xD9810CA4,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hw_02-.14a",
        size: 0x10000,
        crc32: 0x2A27AC8E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static WOLFFANG_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam01.10a",
        size: 0x80000,
        crc32: 0xDBF4FBCC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam02.11a",
        size: 0x80000,
        crc32: 0xB1FAC481,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static WOLFFANG_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam08.17d",
        size: 0x100000,
        crc32: 0xCA97A83F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam09.18d",
        size: 0x100000,
        crc32: 0x3F57D56F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static WOLFFANG_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mam05.19a",
        size: 0x100000,
        crc32: 0x307A2CD1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam06.20a",
        size: 0x100000,
        crc32: 0xA1119A2D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam10.19d",
        size: 0x100000,
        crc32: 0x99F48F9F,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam11.20d",
        size: 0x100000,
        crc32: 0xC3F12859,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam03.17a",
        size: 0x100000,
        crc32: 0xFC4DFD48,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mam04.18a",
        size: 0x100000,
        crc32: 0x7D3B38BF,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
];

static WOLFFANG_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mam12.14p",
    size: 0x80000,
    crc32: 0x6F00B791,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WOLFFANG_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mam13.15p",
    size: 0x80000,
    crc32: 0x525B9461,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WOLFFANG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: WOLFFANG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: WOLFFANG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: WOLFFANG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: WOLFFANG_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: WOLFFANG_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x600000,
        fill_byte: 0x0,
        entries: WOLFFANG_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: WOLFFANG_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: WOLFFANG_REG_7_ENTRIES,
    },
];

static WOLFFANG_DESC: RomSetDesc = RomSetDesc {
    shortname: "wolffang",
    parent: Some("rohga"),
    bios: None,
    description: "Wolf Fang: Kuuga 2001 (Japan)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: WOLFFANG_REGIONS,
};

static WIZDFIRE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "je-01.3d",
        size: 0x20000,
        crc32: 0xB6D62367,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "je-00.3a",
        size: 0x20000,
        crc32: 0xF33DE278,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "je-03.5d",
        size: 0x20000,
        crc32: 0x5217D404,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "je-02.5a",
        size: 0x20000,
        crc32: 0x36A1CE28,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mas13",
        size: 0x80000,
        crc32: 0x7E5256CE,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mas12",
        size: 0x80000,
        crc32: 0x005BD499,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static WIZDFIRE_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "je-06.20r",
    size: 0x10000,
    crc32: 0x79042546,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WIZDFIRE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "je-04.10d",
        size: 0x10000,
        crc32: 0x73CBA800,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "je-05.12d",
        size: 0x10000,
        crc32: 0x22E2C49D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static WIZDFIRE_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas00",
        size: 0x100000,
        crc32: 0x3D011034,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas01",
        size: 0x100000,
        crc32: 0x6D0C9D0B,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static WIZDFIRE_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas02",
        size: 0x80000,
        crc32: 0xAF00E620,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas03",
        size: 0x80000,
        crc32: 0x2FE61EA2,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static WIZDFIRE_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas04",
        size: 0x100000,
        crc32: 0x1E56953B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas05",
        size: 0x100000,
        crc32: 0x3826B8F8,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas06",
        size: 0x100000,
        crc32: 0x3B8BBD45,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas07",
        size: 0x100000,
        crc32: 0x31303769,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];

static WIZDFIRE_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas08",
        size: 0x80000,
        crc32: 0xE224FB7A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas09",
        size: 0x80000,
        crc32: 0x5F6DEB41,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static WIZDFIRE_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mas10",
    size: 0x100000,
    crc32: 0xF4B4C8A1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WIZDFIRE_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mas11",
    size: 0x80000,
    crc32: 0xC2F0A4F2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WIZDFIRE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: WIZDFIRE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: WIZDFIRE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: WIZDFIRE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: WIZDFIRE_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: WIZDFIRE_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: WIZDFIRE_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: WIZDFIRE_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1_swapped",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: WIZDFIRE_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: WIZDFIRE_REG_8_ENTRIES,
    },
];

static WIZDFIRE_DESC: RomSetDesc = RomSetDesc {
    shortname: "wizdfire",
    parent: None,
    bios: None,
    description: "Wizard Fire (Over Sea v2.1)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WIZDFIRE_REGIONS,
};

static WIZDFIREA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mm-01.3d",
        size: 0x20000,
        crc32: 0xEBAECFF7,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mm-00.3a",
        size: 0x20000,
        crc32: 0x56E05EC0,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "je-03.5d",
        size: 0x20000,
        crc32: 0x5217D404,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "je-02.5a",
        size: 0x20000,
        crc32: 0x36A1CE28,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mas13",
        size: 0x80000,
        crc32: 0x7E5256CE,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mas12",
        size: 0x80000,
        crc32: 0x005BD499,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static WIZDFIREA_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "je-06.20r",
    size: 0x10000,
    crc32: 0x79042546,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WIZDFIREA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "je-04.10d",
        size: 0x10000,
        crc32: 0x73CBA800,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "je-05.12d",
        size: 0x10000,
        crc32: 0x22E2C49D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static WIZDFIREA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas00",
        size: 0x100000,
        crc32: 0x3D011034,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas01",
        size: 0x100000,
        crc32: 0x6D0C9D0B,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static WIZDFIREA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas02",
        size: 0x80000,
        crc32: 0xAF00E620,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas03",
        size: 0x80000,
        crc32: 0x2FE61EA2,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static WIZDFIREA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas04",
        size: 0x100000,
        crc32: 0x1E56953B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas05",
        size: 0x100000,
        crc32: 0x3826B8F8,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas06",
        size: 0x100000,
        crc32: 0x3B8BBD45,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas07",
        size: 0x100000,
        crc32: 0x31303769,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];

static WIZDFIREA_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas08",
        size: 0x80000,
        crc32: 0xE224FB7A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas09",
        size: 0x80000,
        crc32: 0x5F6DEB41,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static WIZDFIREA_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mas10",
    size: 0x100000,
    crc32: 0xF4B4C8A1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WIZDFIREA_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mas11",
    size: 0x80000,
    crc32: 0xC2F0A4F2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WIZDFIREA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: WIZDFIREA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: WIZDFIREA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: WIZDFIREA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: WIZDFIREA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: WIZDFIREA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: WIZDFIREA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: WIZDFIREA_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1_swapped",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: WIZDFIREA_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: WIZDFIREA_REG_8_ENTRIES,
    },
];

static WIZDFIREA_DESC: RomSetDesc = RomSetDesc {
    shortname: "wizdfirea",
    parent: Some("wizdfire"),
    bios: None,
    description: "Wizard Fire (Over Sea v1.0)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WIZDFIREA_REGIONS,
};

static WIZDFIREU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jf-01.3d",
        size: 0x20000,
        crc32: 0xBDE42A41,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jf-00.3a",
        size: 0x20000,
        crc32: 0xBCA3C995,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jf-03.5d",
        size: 0x20000,
        crc32: 0x5217D404,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jf-02.5a",
        size: 0x20000,
        crc32: 0x36A1CE28,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mas13",
        size: 0x80000,
        crc32: 0x7E5256CE,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mas12",
        size: 0x80000,
        crc32: 0x005BD499,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static WIZDFIREU_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jf-06.20r",
    size: 0x10000,
    crc32: 0x79042546,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WIZDFIREU_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jf-04.10d",
        size: 0x10000,
        crc32: 0x73CBA800,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jf-05.12d",
        size: 0x10000,
        crc32: 0x22E2C49D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static WIZDFIREU_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas00",
        size: 0x100000,
        crc32: 0x3D011034,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas01",
        size: 0x100000,
        crc32: 0x6D0C9D0B,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static WIZDFIREU_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas02",
        size: 0x80000,
        crc32: 0xAF00E620,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas03",
        size: 0x80000,
        crc32: 0x2FE61EA2,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static WIZDFIREU_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas04",
        size: 0x100000,
        crc32: 0x1E56953B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas05",
        size: 0x100000,
        crc32: 0x3826B8F8,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas06",
        size: 0x100000,
        crc32: 0x3B8BBD45,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas07",
        size: 0x100000,
        crc32: 0x31303769,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];

static WIZDFIREU_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas08",
        size: 0x80000,
        crc32: 0xE224FB7A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas09",
        size: 0x80000,
        crc32: 0x5F6DEB41,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static WIZDFIREU_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mas10",
    size: 0x100000,
    crc32: 0xF4B4C8A1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WIZDFIREU_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mas11",
    size: 0x80000,
    crc32: 0xC2F0A4F2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static WIZDFIREU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: WIZDFIREU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: WIZDFIREU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: WIZDFIREU_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: WIZDFIREU_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: WIZDFIREU_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: WIZDFIREU_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: WIZDFIREU_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1_swapped",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: WIZDFIREU_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: WIZDFIREU_REG_8_ENTRIES,
    },
];

static WIZDFIREU_DESC: RomSetDesc = RomSetDesc {
    shortname: "wizdfireu",
    parent: Some("wizdfire"),
    bios: None,
    description: "Wizard Fire (US v1.1)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WIZDFIREU_REGIONS,
};

static DARKSEAL2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jb-01-3.3d",
        size: 0x20000,
        crc32: 0x82308C01,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jb-00-3.3a",
        size: 0x20000,
        crc32: 0x1D38113A,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jb-03.5d",
        size: 0x20000,
        crc32: 0x5217D404,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jb-02.5a",
        size: 0x20000,
        crc32: 0x36A1CE28,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mas13",
        size: 0x80000,
        crc32: 0x7E5256CE,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mas12",
        size: 0x80000,
        crc32: 0x005BD499,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static DARKSEAL2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jb-06.20r",
    size: 0x10000,
    crc32: 0x2066A1DD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DARKSEAL2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jb-04.10d",
        size: 0x10000,
        crc32: 0x73CBA800,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jb-05.12d",
        size: 0x10000,
        crc32: 0x22E2C49D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static DARKSEAL2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas00",
        size: 0x100000,
        crc32: 0x3D011034,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas01",
        size: 0x100000,
        crc32: 0x6D0C9D0B,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static DARKSEAL2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas02",
        size: 0x80000,
        crc32: 0xAF00E620,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas03",
        size: 0x80000,
        crc32: 0x2FE61EA2,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static DARKSEAL2_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas04",
        size: 0x100000,
        crc32: 0x1E56953B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas05",
        size: 0x100000,
        crc32: 0x3826B8F8,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas06",
        size: 0x100000,
        crc32: 0x3B8BBD45,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas07",
        size: 0x100000,
        crc32: 0x31303769,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];

static DARKSEAL2_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mas08",
        size: 0x80000,
        crc32: 0xE224FB7A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mas09",
        size: 0x80000,
        crc32: 0x5F6DEB41,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static DARKSEAL2_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mas10",
    size: 0x100000,
    crc32: 0xF4B4C8A1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DARKSEAL2_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mas11",
    size: 0x80000,
    crc32: 0xC2F0A4F2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DARKSEAL2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: DARKSEAL2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: DARKSEAL2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: DARKSEAL2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: DARKSEAL2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: DARKSEAL2_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: DARKSEAL2_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: DARKSEAL2_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: DARKSEAL2_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: DARKSEAL2_REG_8_ENTRIES,
    },
];

static DARKSEAL2_DESC: RomSetDesc = RomSetDesc {
    shortname: "darkseal2",
    parent: Some("wizdfire"),
    bios: None,
    description: "Dark Seal 2 (Japan v2.1)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DARKSEAL2_REGIONS,
};

static NITROBAL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jl01-4.d3",
        size: 0x20000,
        crc32: 0x0414E409,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jl00-4.b3",
        size: 0x20000,
        crc32: 0xDD9E2BCC,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jl03-4.d5",
        size: 0x20000,
        crc32: 0xEA264AC5,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jl02-4.b5",
        size: 0x20000,
        crc32: 0x74047997,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jl05-2.d6",
        size: 0x40000,
        crc32: 0xB820FA20,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jl04-2.b6",
        size: 0x40000,
        crc32: 0x1FD8995B,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static NITROBAL_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jl08.r20",
    size: 0x10000,
    crc32: 0x93D93FE1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NITROBAL_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jl06.d10",
        size: 0x10000,
        crc32: 0x91CF668E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jl07.d12",
        size: 0x10000,
        crc32: 0xE61D0E42,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static NITROBAL_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav00.b10",
        size: 0x80000,
        crc32: 0x34785D97,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav01.b12",
        size: 0x80000,
        crc32: 0x8B531B16,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static NITROBAL_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav02.b16",
        size: 0x100000,
        crc32: 0x20723BF7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav03.e16",
        size: 0x100000,
        crc32: 0xEF6195F0,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static NITROBAL_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav04.b19",
        size: 0x100000,
        crc32: 0x8BA48385,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav05.e19",
        size: 0x100000,
        crc32: 0xD92D769C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav06.b20",
        size: 0x80000,
        crc32: 0xAE6201A5,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav07.e20",
        size: 0x80000,
        crc32: 0x5FC10CCD,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
];

static NITROBAL_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav08.b23",
        size: 0x40000,
        crc32: 0x64966576,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav09.e23",
        size: 0x40000,
        crc32: 0x1CE7B51A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];

static NITROBAL_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mav10.r17",
    size: 0x80000,
    crc32: 0x8AD734B0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NITROBAL_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mav11.r19",
    size: 0x80000,
    crc32: 0xEF513908,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NITROBAL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: NITROBAL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: NITROBAL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: NITROBAL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: NITROBAL_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: NITROBAL_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x300000,
        fill_byte: 0x0,
        entries: NITROBAL_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: NITROBAL_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: NITROBAL_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: NITROBAL_REG_8_ENTRIES,
    },
];

static NITROBAL_DESC: RomSetDesc = RomSetDesc {
    shortname: "nitrobal",
    parent: None,
    bios: None,
    description: "Nitro Ball (World, set 1)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Rotate270,
    },
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NITROBAL_REGIONS,
};

static NITROBALA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "3d", size: 0x20000, crc32: 0x48F77C19, offset: 0x0, flags: RomFlags::SKIP_1 },
    RomEntry { name: "3b", size: 0x20000, crc32: 0xFB1284E9, offset: 0x1, flags: RomFlags::SKIP_1 },
    RomEntry {
        name: "5d",
        size: 0x20000,
        crc32: 0xAC47367A,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "5b",
        size: 0x20000,
        crc32: 0xA8E9D7DD,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6d",
        size: 0x40000,
        crc32: 0x59E620CC,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6b",
        size: 0x40000,
        crc32: 0x1FD8995B,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static NITROBALA_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jl08.r20",
    size: 0x10000,
    crc32: 0x93D93FE1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NITROBALA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jl06.d10",
        size: 0x10000,
        crc32: 0x91CF668E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jl07.d12",
        size: 0x10000,
        crc32: 0xE61D0E42,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static NITROBALA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav00.b10",
        size: 0x80000,
        crc32: 0x34785D97,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav01.b12",
        size: 0x80000,
        crc32: 0x8B531B16,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static NITROBALA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav02.b16",
        size: 0x100000,
        crc32: 0x20723BF7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav03.e16",
        size: 0x100000,
        crc32: 0xEF6195F0,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static NITROBALA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav04.b19",
        size: 0x100000,
        crc32: 0x8BA48385,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav05.e19",
        size: 0x100000,
        crc32: 0xD92D769C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav06.b20",
        size: 0x80000,
        crc32: 0xAE6201A5,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav07.e20",
        size: 0x80000,
        crc32: 0x5FC10CCD,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
];

static NITROBALA_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav08.b23",
        size: 0x40000,
        crc32: 0x64966576,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav09.e23",
        size: 0x40000,
        crc32: 0x1CE7B51A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];

static NITROBALA_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mav10.r17",
    size: 0x80000,
    crc32: 0x8AD734B0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NITROBALA_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mav11.r19",
    size: 0x80000,
    crc32: 0xEF513908,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NITROBALA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: NITROBALA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: NITROBALA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: NITROBALA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: NITROBALA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: NITROBALA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x300000,
        fill_byte: 0x0,
        entries: NITROBALA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: NITROBALA_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: NITROBALA_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: NITROBALA_REG_8_ENTRIES,
    },
];

static NITROBALA_DESC: RomSetDesc = RomSetDesc {
    shortname: "nitrobala",
    parent: Some("nitrobal"),
    bios: None,
    description: "Nitro Ball (World, set 2)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Rotate270,
    },
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NITROBALA_REGIONS,
};

static NITROBALB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mm-01.d3",
        size: 0x20000,
        crc32: 0x81CA7EF0,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mm-00.b3",
        size: 0x20000,
        crc32: 0xE3416C4F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mm-03.d5",
        size: 0x20000,
        crc32: 0xED9792AA,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mm-02.b5",
        size: 0x20000,
        crc32: 0x9A568ED3,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mm-05.d6",
        size: 0x40000,
        crc32: 0xB820FA20,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mm-04.b6",
        size: 0x40000,
        crc32: 0x1FD8995B,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static NITROBALB_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mm-08.r20",
    size: 0x10000,
    crc32: 0x93D93FE1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NITROBALB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mm-06.d10",
        size: 0x10000,
        crc32: 0x91CF668E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mm-07.d12",
        size: 0x10000,
        crc32: 0xE61D0E42,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static NITROBALB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav00.b10",
        size: 0x80000,
        crc32: 0x34785D97,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav01.b12",
        size: 0x80000,
        crc32: 0x8B531B16,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static NITROBALB_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav02.b16",
        size: 0x100000,
        crc32: 0x20723BF7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav03.e16",
        size: 0x100000,
        crc32: 0xEF6195F0,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static NITROBALB_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav04.b19",
        size: 0x100000,
        crc32: 0x8BA48385,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav05.e19",
        size: 0x100000,
        crc32: 0xD92D769C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav06.b20",
        size: 0x80000,
        crc32: 0xAE6201A5,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav07.e20",
        size: 0x80000,
        crc32: 0x5FC10CCD,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
];

static NITROBALB_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav08.b23",
        size: 0x40000,
        crc32: 0x64966576,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav09.e23",
        size: 0x40000,
        crc32: 0x1CE7B51A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];

static NITROBALB_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mav10.r17",
    size: 0x80000,
    crc32: 0x8AD734B0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NITROBALB_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mav11.r19",
    size: 0x80000,
    crc32: 0xEF513908,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NITROBALB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: NITROBALB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: NITROBALB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: NITROBALB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: NITROBALB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: NITROBALB_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x300000,
        fill_byte: 0x0,
        entries: NITROBALB_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: NITROBALB_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: NITROBALB_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: NITROBALB_REG_8_ENTRIES,
    },
];

static NITROBALB_DESC: RomSetDesc = RomSetDesc {
    shortname: "nitrobalb",
    parent: Some("nitrobal"),
    bios: None,
    description: "Nitro Ball (World, set 3)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Rotate270,
    },
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NITROBALB_REGIONS,
};

static GUNBALL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jc01.3d",
        size: 0x20000,
        crc32: 0x61BFA998,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jc00.3b",
        size: 0x20000,
        crc32: 0x73BA8F74,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jc03.5d",
        size: 0x20000,
        crc32: 0x19231612,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jc02.5b",
        size: 0x20000,
        crc32: 0xA254F34C,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jc05-3.6d",
        size: 0x40000,
        crc32: 0xF750A709,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jc04-3.6b",
        size: 0x40000,
        crc32: 0xAD711767,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static GUNBALL_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "jl08.r20",
    size: 0x10000,
    crc32: 0x93D93FE1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GUNBALL_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jl06.d10",
        size: 0x10000,
        crc32: 0x91CF668E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jl07.d12",
        size: 0x10000,
        crc32: 0xE61D0E42,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static GUNBALL_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav00.b10",
        size: 0x80000,
        crc32: 0x34785D97,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav01.b12",
        size: 0x80000,
        crc32: 0x8B531B16,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static GUNBALL_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav02.b16",
        size: 0x100000,
        crc32: 0x20723BF7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav03.e16",
        size: 0x100000,
        crc32: 0xEF6195F0,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static GUNBALL_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav04.b19",
        size: 0x100000,
        crc32: 0x8BA48385,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav05.e19",
        size: 0x100000,
        crc32: 0xD92D769C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav06.b20",
        size: 0x80000,
        crc32: 0xAE6201A5,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav07.e20",
        size: 0x80000,
        crc32: 0x5FC10CCD,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
];

static GUNBALL_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mav08.b23",
        size: 0x40000,
        crc32: 0x64966576,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mav09.e23",
        size: 0x40000,
        crc32: 0x1CE7B51A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];

static GUNBALL_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mav10.r17",
    size: 0x80000,
    crc32: 0x8AD734B0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GUNBALL_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mav11.r19",
    size: 0x80000,
    crc32: 0xEF513908,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GUNBALL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: GUNBALL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: GUNBALL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x0,
        entries: GUNBALL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: GUNBALL_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: GUNBALL_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x300000,
        fill_byte: 0x0,
        entries: GUNBALL_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: GUNBALL_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: GUNBALL_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: GUNBALL_REG_8_ENTRIES,
    },
];

static GUNBALL_DESC: RomSetDesc = RomSetDesc {
    shortname: "gunball",
    parent: Some("nitrobal"),
    bios: None,
    description: "Gun Ball (Japan)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Rotate270,
    },
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GUNBALL_REGIONS,
};

static SCHMEISR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sr001j.8a",
        size: 0x80000,
        crc32: 0xED31F3FF,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sr006j.8d",
        size: 0x80000,
        crc32: 0x9E9CFA5D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];

static SCHMEISR_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sr013.18p",
    size: 0x10000,
    crc32: 0x4AC00CBB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCHMEISR_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sr002-74.9a",
        size: 0x80000,
        crc32: 0x97E15C7B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sr003-74.11a",
        size: 0x80000,
        crc32: 0xEA367971,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static SCHMEISR_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sr007.17d",
        size: 0x100000,
        crc32: 0x886F80C7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sr008.18d",
        size: 0x100000,
        crc32: 0xA74CBC90,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static SCHMEISR_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sr004.19a",
        size: 0x100000,
        crc32: 0xE25434A1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sr005.20a",
        size: 0x100000,
        crc32: 0x1630033B,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sr009.19d",
        size: 0x100000,
        crc32: 0x7B9D982F,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sr010.20d",
        size: 0x100000,
        crc32: 0x6E9E5352,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];

static SCHMEISR_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sr011.14p",
    size: 0x80000,
    crc32: 0x81805616,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCHMEISR_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sr012.15p",
    size: 0x80000,
    crc32: 0x38843D4D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCHMEISR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: SCHMEISR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: SCHMEISR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: SCHMEISR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: SCHMEISR_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: SCHMEISR_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: SCHMEISR_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: SCHMEISR_REG_6_ENTRIES,
    },
];

static SCHMEISR_DESC: RomSetDesc = RomSetDesc {
    shortname: "schmeisr",
    parent: None,
    bios: None,
    description: "Schmeiser Robo (Japan)",
    year: "1993",
    manufacturer: "Hot-B",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SCHMEISR_REGIONS,
};

static HANGZO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pro0h 12.18.2a.27c1001",
        size: 0x20000,
        crc32: 0xAC8087DB,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pro0h 12.18.2d.27c1001",
        size: 0x20000,
        crc32: 0xA6B7F4F4,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pro1h 12.10.4a.27c010",
        size: 0x20000,
        crc32: 0x0D04F43D,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pro1l 12.10.4d.27c010",
        size: 0x20000,
        crc32: 0x2E323918,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pro2h 12.10.6a.27c010",
        size: 0x20000,
        crc32: 0xBB3185A6,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pro2l 12.10.6d.27c010",
        size: 0x20000,
        crc32: 0x11CE97BB,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static HANGZO_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "snd 12.18.18p.27c512",
    size: 0x10000,
    crc32: 0x97C592DC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HANGZO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bk1l 12.10.9a.574200",
        size: 0x80000,
        crc32: 0x5199729B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bk1h 12.10.11a.574200",
        size: 0x80000,
        crc32: 0x85887BD8,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static HANGZO_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bk23l 12.10.17d.574200",
        size: 0x80000,
        crc32: 0xED4E47C6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bk23h 12.10.18d.574200",
        size: 0x80000,
        crc32: 0x6A725FB2,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static HANGZO_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "obj01l 12.10.19a.27c4000",
        size: 0x80000,
        crc32: 0xC141E310,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "obj01h 12.10.20a.27c4000",
        size: 0x80000,
        crc32: 0x6A7B4252,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "obj23l 12.10.19d.27c4000",
        size: 0x80000,
        crc32: 0x0DB6DF6C,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "obj23h 12.10.20d.27c4000",
        size: 0x80000,
        crc32: 0x165031A1,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];

static HANGZO_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pcm16k 11.5.14p.574000",
    size: 0x80000,
    crc32: 0x5B95C6C7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HANGZO_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pcm8k 11.5.15p.27c020",
    size: 0x40000,
    crc32: 0x02682A9A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HANGZO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: HANGZO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: HANGZO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: HANGZO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: HANGZO_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: HANGZO_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: HANGZO_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: HANGZO_REG_6_ENTRIES,
    },
];

static HANGZO_DESC: RomSetDesc = RomSetDesc {
    shortname: "hangzo",
    parent: None,
    bios: None,
    description: "Hangzo (Japan, prototype)",
    year: "1992",
    manufacturer: "Hot-B",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: HANGZO_REGIONS,
};

/// All static ROM set descriptors for `rohga` (16 sets).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &ROHGA_DESC,
    &ROHGA1_DESC,
    &ROHGA2_DESC,
    &ROHGAH_DESC,
    &ROHGAU_DESC,
    &WOLFFANG_DESC,
    &WIZDFIRE_DESC,
    &WIZDFIREA_DESC,
    &WIZDFIREU_DESC,
    &DARKSEAL2_DESC,
    &NITROBAL_DESC,
    &NITROBALA_DESC,
    &NITROBALB_DESC,
    &GUNBALL_DESC,
    &SCHMEISR_DESC,
    &HANGZO_DESC,
];
