//! Static ROM set manifests for Nintendo Donkey Kong (`dkong`) and clones.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static DKONG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c_5et_g.bin",
                size: 0x1000,
                crc32: 0xBA70B88B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5ct_g.bin",
                size: 0x1000,
                crc32: 0x5EC461EC,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5bt_g.bin",
                size: 0x1000,
                crc32: 0x1C97D324,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5at_g.bin",
                size: 0x1000,
                crc32: 0xB9005AC0,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3j_b.bin",
                size: 0x800,
                crc32: 0x4743FE92,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "v_5h_b.bin",
                size: 0x800,
                crc32: 0x12C8C95D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v_3pt.bin",
                size: 0x800,
                crc32: 0x15E9C5E9,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "l_4m_b.bin",
                size: 0x800,
                crc32: 0x59F8054D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4n_b.bin",
                size: 0x800,
                crc32: 0x672E4714,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4r_b.bin",
                size: 0x800,
                crc32: 0xFEAA59EE,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4s_b.bin",
                size: 0x800,
                crc32: 0x20F2EF7E,
                offset: 0x1800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c-2k.bpr",
                size: 0x100,
                crc32: 0xE273EDE5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c-2j.bpr",
                size: 0x100,
                crc32: 0xD6412358,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v-5e.bpr",
                size: 0x100,
                crc32: 0xB869B8F5,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `dkong`.
pub static DKONG_DESC: RomSetDesc = RomSetDesc {
    shortname: "dkong",
    parent: None,
    bios: None,
    description: "Donkey Kong (US set 1)",
    year: "1981",
    manufacturer: "Nintendo of America",
    driver_id: "dkong",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_060_606_060_61,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: DKONG_REGIONS,
};

static DKONGHRD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "dk5ehard.bin",
                size: 0x1000,
                crc32: 0xA9445215,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5ct_g.bin",
                size: 0x1000,
                crc32: 0x5EC461EC,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5bt_g.bin",
                size: 0x1000,
                crc32: 0x1C97D324,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dk5ahard.bin",
                size: 0x1000,
                crc32: 0xA990729B,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3j_b.bin",
                size: 0x800,
                crc32: 0x4743FE92,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "v_5h_b.bin",
                size: 0x800,
                crc32: 0x12C8C95D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v_3pt.bin",
                size: 0x800,
                crc32: 0x15E9C5E9,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "l_4m_b.bin",
                size: 0x800,
                crc32: 0x59F8054D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4n_b.bin",
                size: 0x800,
                crc32: 0x672E4714,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4r_b.bin",
                size: 0x800,
                crc32: 0xFEAA59EE,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4s_b.bin",
                size: 0x800,
                crc32: 0x20F2EF7E,
                offset: 0x1800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c-2k.bpr",
                size: 0x100,
                crc32: 0xE273EDE5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c-2j.bpr",
                size: 0x100,
                crc32: 0xD6412358,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v-5e.bpr",
                size: 0x100,
                crc32: 0xB869B8F5,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `dkonghrd`.
pub static DKONGHRD_DESC: RomSetDesc = RomSetDesc {
    shortname: "dkonghrd",
    parent: Some("dkong"),
    bios: None,
    description: "Donkey Kong (hard kit)",
    year: "1981",
    manufacturer: "Nintendo of America",
    driver_id: "dkong",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_060_606_060_61,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: DKONGHRD_REGIONS,
};

static DKONGO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c_5f_b.bin",
                size: 0x1000,
                crc32: 0x424F2B11,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5ct_g.bin",
                size: 0x1000,
                crc32: 0x5EC461EC,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5h_b.bin",
                size: 0x1000,
                crc32: 0x1D28895D,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "tkg3c.5k",
                size: 0x1000,
                crc32: 0x553B89BB,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3j_b.bin",
                size: 0x800,
                crc32: 0x4743FE92,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "v_5h_b.bin",
                size: 0x800,
                crc32: 0x12C8C95D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v_3pt.bin",
                size: 0x800,
                crc32: 0x15E9C5E9,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "l_4m_b.bin",
                size: 0x800,
                crc32: 0x59F8054D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4n_b.bin",
                size: 0x800,
                crc32: 0x672E4714,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4r_b.bin",
                size: 0x800,
                crc32: 0xFEAA59EE,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4s_b.bin",
                size: 0x800,
                crc32: 0x20F2EF7E,
                offset: 0x1800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c-2k.bpr",
                size: 0x100,
                crc32: 0xE273EDE5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c-2j.bpr",
                size: 0x100,
                crc32: 0xD6412358,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v-5e.bpr",
                size: 0x100,
                crc32: 0xB869B8F5,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `dkongo`.
pub static DKONGO_DESC: RomSetDesc = RomSetDesc {
    shortname: "dkongo",
    parent: Some("dkong"),
    bios: None,
    description: "Donkey Kong (US set 2)",
    year: "1981",
    manufacturer: "Nintendo",
    driver_id: "dkong",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_060_606_060_61,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: DKONGO_REGIONS,
};

static DKONGJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c_5f_b.bin",
                size: 0x1000,
                crc32: 0x424F2B11,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5g.cpu",
                size: 0x1000,
                crc32: 0xD326599B,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5h.cpu",
                size: 0x1000,
                crc32: 0xFF31AC89,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5k_b.bin",
                size: 0x1000,
                crc32: 0x394D6007,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3j_b.bin",
                size: 0x800,
                crc32: 0x4743FE92,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "v_5h_b.bin",
                size: 0x800,
                crc32: 0x12C8C95D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v_5k_b.bin",
                size: 0x800,
                crc32: 0x3684F914,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "l_4m_b.bin",
                size: 0x800,
                crc32: 0x59F8054D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4n_b.bin",
                size: 0x800,
                crc32: 0x672E4714,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4r_b.bin",
                size: 0x800,
                crc32: 0xFEAA59EE,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4s_b.bin",
                size: 0x800,
                crc32: 0x20F2EF7E,
                offset: 0x1800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c-2k.bpr",
                size: 0x100,
                crc32: 0xE273EDE5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c-2j.bpr",
                size: 0x100,
                crc32: 0xD6412358,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v-5e.bpr",
                size: 0x100,
                crc32: 0xB869B8F5,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `dkongj`.
pub static DKONGJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "dkongj",
    parent: Some("dkong"),
    bios: None,
    description: "Donkey Kong (Japan set 1)",
    year: "1981",
    manufacturer: "Nintendo",
    driver_id: "dkong",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_060_606_060_61,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: DKONGJ_REGIONS,
};

static DKONGJO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c_5f_b.bin",
                size: 0x1000,
                crc32: 0x424F2B11,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5g_b.bin",
                size: 0x1000,
                crc32: 0x3B2A6635,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5h_b.bin",
                size: 0x1000,
                crc32: 0x1D28895D,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5k_b.bin",
                size: 0x1000,
                crc32: 0x394D6007,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3j_b.bin",
                size: 0x800,
                crc32: 0x4743FE92,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "v_5h_b.bin",
                size: 0x800,
                crc32: 0x12C8C95D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v_5k_b.bin",
                size: 0x800,
                crc32: 0x3684F914,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "l_4m_b.bin",
                size: 0x800,
                crc32: 0x59F8054D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4n_b.bin",
                size: 0x800,
                crc32: 0x672E4714,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4r_b.bin",
                size: 0x800,
                crc32: 0xFEAA59EE,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4s_b.bin",
                size: 0x800,
                crc32: 0x20F2EF7E,
                offset: 0x1800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c-2k.bpr",
                size: 0x100,
                crc32: 0xE273EDE5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c-2j.bpr",
                size: 0x100,
                crc32: 0xD6412358,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v-5e.bpr",
                size: 0x100,
                crc32: 0xB869B8F5,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `dkongjo`.
pub static DKONGJO_DESC: RomSetDesc = RomSetDesc {
    shortname: "dkongjo",
    parent: Some("dkong"),
    bios: None,
    description: "Donkey Kong (Japan set 2)",
    year: "1981",
    manufacturer: "Nintendo",
    driver_id: "dkong",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_060_606_060_61,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: DKONGJO_REGIONS,
};

static DKONGJO1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c_5f_b.bin",
                size: 0x1000,
                crc32: 0x424F2B11,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5g.cpu",
                size: 0x1000,
                crc32: 0xD326599B,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5h_b.bin",
                size: 0x1000,
                crc32: 0x1D28895D,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5k.bin",
                size: 0x1000,
                crc32: 0x7961599C,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3j_b.bin",
                size: 0x800,
                crc32: 0x4743FE92,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "v_5h_b.bin",
                size: 0x800,
                crc32: 0x12C8C95D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v_5k_b.bin",
                size: 0x800,
                crc32: 0x3684F914,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "l_4m_b.bin",
                size: 0x800,
                crc32: 0x59F8054D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4n_b.bin",
                size: 0x800,
                crc32: 0x672E4714,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4r_b.bin",
                size: 0x800,
                crc32: 0xFEAA59EE,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4s_b.bin",
                size: 0x800,
                crc32: 0x20F2EF7E,
                offset: 0x1800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c-2k.bpr",
                size: 0x100,
                crc32: 0xE273EDE5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c-2j.bpr",
                size: 0x100,
                crc32: 0xD6412358,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v-5e.bpr",
                size: 0x100,
                crc32: 0xB869B8F5,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `dkongjo1`.
pub static DKONGJO1_DESC: RomSetDesc = RomSetDesc {
    shortname: "dkongjo1",
    parent: Some("dkong"),
    bios: None,
    description: "Donkey Kong (Japan set 3)",
    year: "1981",
    manufacturer: "Nintendo",
    driver_id: "dkong",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_060_606_060_61,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: DKONGJO1_REGIONS,
};

static DKONGF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "dk_f.5et",
                size: 0x1000,
                crc32: 0x00B7EFAF,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dk_f.5ct",
                size: 0x1000,
                crc32: 0x88AF9B69,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dk_f.5bt",
                size: 0x1000,
                crc32: 0xDE74AD91,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dk_f.5at",
                size: 0x1000,
                crc32: 0x6A6BD420,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3j_b.bin",
                size: 0x800,
                crc32: 0x4743FE92,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "v_5h_b.bin",
                size: 0x800,
                crc32: 0x12C8C95D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v_3pt.bin",
                size: 0x800,
                crc32: 0x15E9C5E9,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "l_4m_b.bin",
                size: 0x800,
                crc32: 0x59F8054D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4n_b.bin",
                size: 0x800,
                crc32: 0x672E4714,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4r_b.bin",
                size: 0x800,
                crc32: 0xFEAA59EE,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4s_b.bin",
                size: 0x800,
                crc32: 0x20F2EF7E,
                offset: 0x1800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c-2k.bpr",
                size: 0x100,
                crc32: 0xE273EDE5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c-2j.bpr",
                size: 0x100,
                crc32: 0xD6412358,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v-5e.bpr",
                size: 0x100,
                crc32: 0xB869B8F5,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `dkongf`.
pub static DKONGF_DESC: RomSetDesc = RomSetDesc {
    shortname: "dkongf",
    parent: Some("dkong"),
    bios: None,
    description: "Donkey Kong Foundry (hack)",
    year: "2004",
    manufacturer: "hack (Jeff Kulczycki)",
    driver_id: "dkong",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_060_606_060_61,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: DKONGF_REGIONS,
};

static DKONGPE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c_5et_g.bin",
                size: 0x1000,
                crc32: 0xBA70B88B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5ct_gp.bin",
                size: 0x1000,
                crc32: 0x45AF403E,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5bt_gp.bin",
                size: 0x1000,
                crc32: 0x3A9783B7,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c_5at_gp.bin",
                size: 0x1000,
                crc32: 0x32BC20FF,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3i_b.bin",
                size: 0x800,
                crc32: 0x45A4ED06,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s_3j_b.bin",
                size: 0x800,
                crc32: 0x4743FE92,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "v_5h_bp.bin",
                size: 0x800,
                crc32: 0x007AA348,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v_3ptp.bin",
                size: 0x800,
                crc32: 0xA967AFF0,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "l_4m_bp.bin",
                size: 0x800,
                crc32: 0x766AE006,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4n_bp.bin",
                size: 0x800,
                crc32: 0x39E7CA4B,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4r_bp.bin",
                size: 0x800,
                crc32: 0x012F2F25,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_4s_bp.bin",
                size: 0x800,
                crc32: 0x84EB5BFB,
                offset: 0x1800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c-2k.bpr",
                size: 0x100,
                crc32: 0xE273EDE5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c-2j.bpr",
                size: 0x100,
                crc32: 0xD6412358,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v-5e.bpr",
                size: 0x100,
                crc32: 0xB869B8F5,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `dkongpe`.
pub static DKONGPE_DESC: RomSetDesc = RomSetDesc {
    shortname: "dkongpe",
    parent: Some("dkong"),
    bios: None,
    description: "Donkey Kong: Pauline Edition Rev 5 (2013-04-22)",
    year: "2013",
    manufacturer: "hack (Clay Cowgill and Mike Mika)",
    driver_id: "dkong",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_060_606_060_61,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: DKONGPE_REGIONS,
};

/// All registered parent and clone ROM set descriptors for this driver.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &DKONG_DESC,
    &DKONGHRD_DESC,
    &DKONGO_DESC,
    &DKONGJ_DESC,
    &DKONGJO_DESC,
    &DKONGJO1_DESC,
    &DKONGF_DESC,
    &DKONGPE_DESC,
];
