//! Static ROM set manifests for Irem M47 Oli-Boo-Chu / Punching Kid
//! (`olibochu` and `punchkid`).
//!
//! ROM metadata extracted from audited MAME `mame0289` (`src/mame/irem/olibochu.cpp`, BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::olibochu::DRIVER_ID;

/// Oli-Boo-Chu screen timing (`18.432 MHz / 3`, `384x256` total, `256x240` visible @ `62.5 Hz`, ROT270).
const SCREEN_OLIBOCHU: ScreenSpec = ScreenSpec {
    width: 256,
    height: 240,
    refresh_hz: 6_144_000.0 / (384.0 * 256.0),
    orientation: Orientation::Rotate270,
};

static OLIBOCHU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "obc_1b.n3",
                size: 0x1000,
                crc32: 0xBF17F4F4,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_2b.m3",
                size: 0x1000,
                crc32: 0x63833B0D,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_3b.k3",
                size: 0x1000,
                crc32: 0xA4038E8B,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_4b.j3",
                size: 0x1000,
                crc32: 0xAAD4BEC4,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_5b.h3",
                size: 0x1000,
                crc32: 0x66EFA79F,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_6b.f3",
                size: 0x1000,
                crc32: 0x1123D1EF,
                offset: 0x5000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_7c.e3",
                size: 0x1000,
                crc32: 0x89C26FB4,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_8b.d3",
                size: 0x1000,
                crc32: 0xAF19E5A5,
                offset: 0x7000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "obc_17.j4",
                size: 0x1000,
                crc32: 0x57F07402,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_18.l4",
                size: 0x1000,
                crc32: 0x0A903E9C,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "obc_15.k1",
                size: 0x1000,
                crc32: 0xFB5DD281,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_16.m1",
                size: 0x1000,
                crc32: 0xC07614A5,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx8x8",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "obc_13.n6",
                size: 0x1000,
                crc32: 0xB4FCF9AF,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_14.n4",
                size: 0x1000,
                crc32: 0xAF54407E,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx16x16",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "obc_9.a6",
                size: 0x1000,
                crc32: 0xFA69E16E,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_10.a2",
                size: 0x1000,
                crc32: 0x10359F84,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_11.a4",
                size: 0x1000,
                crc32: 0x1D968F5F,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "obc_12.b2",
                size: 0x1000,
                crc32: 0xD8F0C157,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c-1.n2",
                size: 0x0020,
                crc32: 0xE488E831,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c-2.k6",
                size: 0x0100,
                crc32: 0x698A3BA0,
                offset: 0x0020,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c-3.d6",
                size: 0x0100,
                crc32: 0xEFC4E408,
                offset: 0x0120,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static PUNCHKID_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pka_1.n3",
                size: 0x1000,
                crc32: 0x18F1FA10,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_2.m3",
                size: 0x1000,
                crc32: 0x7766D9BE,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_3.k3",
                size: 0x1000,
                crc32: 0xBB90E21B,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_4.j3",
                size: 0x1000,
                crc32: 0xCE18A851,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_5.h3",
                size: 0x1000,
                crc32: 0x426C8254,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_6.f3",
                size: 0x1000,
                crc32: 0x288B223E,
                offset: 0x5000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_7.e3",
                size: 0x1000,
                crc32: 0xC689E057,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_8.d3",
                size: 0x1000,
                crc32: 0x61C118E0,
                offset: 0x7000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pka_17.j4",
                size: 0x1000,
                crc32: 0x57F07402,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_18.l4",
                size: 0x1000,
                crc32: 0x0A903E9C,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pka_15.k1",
                size: 0x1000,
                crc32: 0xFB5DD281,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_16.m1",
                size: 0x1000,
                crc32: 0xC07614A5,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx8x8",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pka_13.n6",
                size: 0x1000,
                crc32: 0x388F2BFD,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_14.n4",
                size: 0x1000,
                crc32: 0xB5BF456F,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx16x16",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pka_9.a6",
                size: 0x1000,
                crc32: 0xFA69E16E,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_10.a2",
                size: 0x1000,
                crc32: 0x10359F84,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_11.a4",
                size: 0x1000,
                crc32: 0x1D968F5F,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pka_12.b2",
                size: 0x1000,
                crc32: 0xD8F0C157,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c-1.n2",
                size: 0x0020,
                crc32: 0xE488E831,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c-2.k6",
                size: 0x0100,
                crc32: 0x698A3BA0,
                offset: 0x0020,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c-3.d6",
                size: 0x0100,
                crc32: 0xEFC4E408,
                offset: 0x0120,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static OLIBOCHU: RomSetDesc = RomSetDesc {
    shortname: "olibochu",
    parent: None,
    bios: None,
    description: "Oli-Boo-Chu (USA)",
    year: "1981",
    manufacturer: "Irem (GDI license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_OLIBOCHU,
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: OLIBOCHU_REGIONS,
};

static PUNCHKID: RomSetDesc = RomSetDesc {
    shortname: "punchkid",
    parent: Some("olibochu"),
    bios: None,
    description: "Punching Kid (Japan)",
    year: "1981",
    manufacturer: "Irem",
    driver_id: DRIVER_ID,
    screen: SCREEN_OLIBOCHU,
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PUNCHKID_REGIONS,
};

/// All Irem M47 Oli-Boo-Chu parent and clone ROM set descriptors (1 parent, 1 clone, 2 sets).
pub static ROM_SETS: &[&RomSetDesc] = &[&OLIBOCHU, &PUNCHKID];
