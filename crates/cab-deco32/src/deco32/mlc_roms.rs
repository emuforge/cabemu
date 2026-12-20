//! ROM sets of `mlc.rs`, from MAME 0.289's `deco_mlc.cpp` (BSD-3-Clause, Bryan McPhail).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::mlc::{ARM_ID, SH2_ID};

const AVENGRGS: RomSetDesc = RomSetDesc {
    shortname: "avengrgs",
    parent: None,
    bios: None,
    description: "Avengers In Galactic Storm (US/Europe 1.0)",
    year: "1995",
    manufacturer: "Data East Corporation",
    driver_id: SH2_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: AVENGRGS_REGIONS,
};

/// The boards' sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    AVENGRGS,
    RomSetDesc {
        shortname: "skullfng",
        description: "Skull Fang (Europe 1.13)",
        year: "1996",
        driver_id: ARM_ID,
        screen: ScreenSpec { orientation: Orientation::Rotate270, ..AVENGRGS.screen },
        buttons: 3,
        regions: SKULLFNG_REGIONS,
        ..AVENGRGS
    },
    RomSetDesc {
        shortname: "hoops96",
        description: "Hoops '96 (Europe/Asia 2.0)",
        year: "1996",
        driver_id: ARM_ID,
        players: 4,
        buttons: 3,
        regions: HOOPS96_REGIONS,
        ..AVENGRGS
    },
    RomSetDesc {
        shortname: "stadhr96",
        description: "Stadium Hero '96 (Europe, EAJ, Tuning license)",
        year: "1996",
        driver_id: ARM_ID,
        buttons: 3,
        regions: STADHR96_REGIONS,
        ..AVENGRGS
    },
];

static AVENGRGS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "sf_00-0.7k",
                size: 0x80000,
                crc32: 0x7d20_e2df,
                offset: 0x2,
                flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
            },
            RomEntry {
                name: "sf_01-0.7l",
                size: 0x80000,
                crc32: 0xf37c_0a01,
                offset: 0x0,
                flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1800000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mcg-00.1j",
                size: 0x200000,
                crc32: 0x9912_9d9a,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcg-02.1f",
                size: 0x200000,
                crc32: 0x29af_9866,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcg-01.1d",
                size: 0x200000,
                crc32: 0x3638_861b,
                offset: 0x400001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcg-03.7m",
                size: 0x200000,
                crc32: 0x4a0c_965f,
                offset: 0x400000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcg-08.7p",
                size: 0x200000,
                crc32: 0xc253_943e,
                offset: 0x800001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcg-09.7n",
                size: 0x200000,
                crc32: 0x8fb9_870b,
                offset: 0x800000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcg-04.3j",
                size: 0x200000,
                crc32: 0xa495_4c0e,
                offset: 0xc00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcg-06.3f",
                size: 0x200000,
                crc32: 0x0157_1cf6,
                offset: 0xc00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcg-05.3d",
                size: 0x200000,
                crc32: 0x182c_2b49,
                offset: 0x1000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcg-07.8m",
                size: 0x200000,
                crc32: 0xd09a_3635,
                offset: 0x1000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcg-10.8p",
                size: 0x200000,
                crc32: 0x1383_f524,
                offset: 0x1400001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcg-11.8n",
                size: 0x200000,
                crc32: 0x8f7f_c281,
                offset: 0x1400000,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "sf_02-0.6j",
            size: 0x80000,
            crc32: 0xc985_85dd,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x800000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mcg-12.5a",
                size: 0x200000,
                crc32: 0xbef9_b28f,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcg-13.9k",
                size: 0x200000,
                crc32: 0x9230_1551,
                offset: 0x200000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcg-14.6a",
                size: 0x200000,
                crc32: 0xc0d8_b5f0,
                offset: 0x400000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "avengrgs.nv",
            size: 0x80,
            crc32: 0xc0e8_4b4e,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static SKULLFNG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "sw00-0.2a",
                size: 0x80000,
                crc32: 0x9658_d9ce,
                offset: 0x0,
                flags: RomFlags::GROUP_2_SKIP_2,
            },
            RomEntry {
                name: "sw01-0.2b",
                size: 0x80000,
                crc32: 0xc0d8_3d14,
                offset: 0x2,
                flags: RomFlags::GROUP_2_SKIP_2,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0xc00000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mch-00.2e",
                size: 0x200000,
                crc32: 0xd5cc_4238,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mch-01.8m",
                size: 0x200000,
                crc32: 0xd37c_f0cd,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mch-02.4e",
                size: 0x200000,
                crc32: 0x4046_314d,
                offset: 0x400001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mch-03.10m",
                size: 0x200000,
                crc32: 0x1dea_8f6c,
                offset: 0x400000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mch-04.6e",
                size: 0x200000,
                crc32: 0x4869_dfe8,
                offset: 0x800001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mch-05.11m",
                size: 0x200000,
                crc32: 0xef0b_54ba,
                offset: 0x800000,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "sw02-0.6h",
            size: 0x80000,
            crc32: 0x0d3a_e757,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x800000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mch-06.6a",
                size: 0x200000,
                crc32: 0xb2ef_e4ae,
                offset: 0x200000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mch-07.11j",
                size: 0x200000,
                crc32: 0xbc1a_50a1,
                offset: 0x400000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "skullfng.eeprom",
            size: 0x80,
            crc32: 0x240d_882e,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static HOOPS96_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "sz00-0.2a",
                size: 0x80000,
                crc32: 0x971b_4376,
                offset: 0x0,
                flags: RomFlags::GROUP_2_SKIP_2,
            },
            RomEntry {
                name: "sz01-0.2b",
                size: 0x80000,
                crc32: 0xb967_9d7b,
                offset: 0x2,
                flags: RomFlags::GROUP_2_SKIP_2,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0xc00000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mce-00.2e",
                size: 0x200000,
                crc32: 0x11b9_bd96,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mce-01.8m",
                size: 0x200000,
                crc32: 0x6817_d0c6,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mce-02.4e",
                size: 0x200000,
                crc32: 0xbe7f_f8ba,
                offset: 0x400001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mce-03.10m",
                size: 0x200000,
                crc32: 0x756c_282e,
                offset: 0x400000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mce-04.8n",
                size: 0x200000,
                crc32: 0x91da_9b4f,
                offset: 0x800000,
                flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x80000,
        fill_byte: 0xff,
        entries: &[RomEntry {
            name: "rr02-0.6h",
            size: 0x20000,
            crc32: 0x9490_041c,
            offset: 0x20000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mce-05.6a",
            size: 0x400000,
            crc32: 0xe7a9_355a,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "hoops.nv",
            size: 0x80,
            crc32: 0x67b1_8457,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static STADHR96_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "sh-eaj.2a",
                size: 0x80000,
                crc32: 0x10d1_496a,
                offset: 0x0,
                flags: RomFlags::GROUP_2_SKIP_2,
            },
            RomEntry {
                name: "sh-eaj.2b",
                size: 0x80000,
                crc32: 0x608a_9144,
                offset: 0x2,
                flags: RomFlags::GROUP_2_SKIP_2,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1800000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mcm-00.2e",
                size: 0x400000,
                crc32: 0xc191_9c3c,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcm-01.8m",
                size: 0x400000,
                crc32: 0x2255_d47d,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcm-02.4e",
                size: 0x400000,
                crc32: 0x38c3_9822,
                offset: 0x800001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcm-03.10m",
                size: 0x400000,
                crc32: 0x4bd8_4ca7,
                offset: 0x800000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcm-04.6e",
                size: 0x400000,
                crc32: 0x7c0b_d84c,
                offset: 0x1000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mcm-05.11m",
                size: 0x400000,
                crc32: 0x476f_03d7,
                offset: 0x1000000,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "sh-eaf.6h",
            size: 0x80000,
            crc32: 0xf074_a5c8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcm-06.6a",
            size: 0x400000,
            crc32: 0xfbc1_78f3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "eeprom-stadhr96.bin",
            size: 0x80,
            crc32: 0x7786_1793,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];
