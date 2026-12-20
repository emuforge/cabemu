//! Sun Electronics' Ikki, Markham and Strength & Skill ROM sets, from MAME 0.289's `src/mame/sunelectronics/ikki.cpp`, `src/mame/sunelectronics/markham.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Ikki (Japan).
pub static IKKI: RomSetDesc = RomSetDesc {
    shortname: "ikki",
    parent: None,
    bios: None,
    description: "Ikki (Japan)",
    year: "1985",
    manufacturer: "Sun Electronics",
    driver_id: "ikki",
    screen: ScreenSpec {
        width: 240,
        height: 224,
        refresh_hz: 59.637405,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("tvg17_1", 0xC000, 0x4000, 0xCB28167C),
                rom("tvg17_2", 0x2000, 0x2000, 0x756C7450),
                rom("tvg17_3", 0x4000, 0x2000, 0x91F0A8B6),
                rom("tvg17_4", 0x6000, 0x2000, 0x696FCF7D),
            ],
        ),
        region("sub", 0x10000, 0x00, &[rom("tvg17_5", 0x0, 0x2000, 0x22BDB40E)]),
        region(
            "sprites",
            0xc000,
            0x00,
            &[
                rom("tvg17_8", 0x0, 0x4000, 0x45C9087A),
                rom("tvg17_7", 0x4000, 0x4000, 0x0E9EFEBA),
                rom("tvg17_6", 0x8000, 0x4000, 0xDC8AA269),
            ],
        ),
        region(
            "tiles",
            0xc000,
            0x00,
            &[
                rom("tvg17_11", 0x0, 0x4000, 0x35012775),
                rom("tvg17_10", 0x4000, 0x4000, 0x2E510B4E),
                rom("tvg17_9", 0x8000, 0x4000, 0xC594F3C5),
            ],
        ),
        region(
            "proms",
            0x700,
            0x00,
            &[
                rom("prom17_3", 0x0, 0x100, 0xDBCD3BEC),
                rom("prom17_4", 0x100, 0x100, 0x9EB7B6CF),
                rom("prom17_5", 0x200, 0x100, 0x9B30A7F3),
                rom("prom17_6", 0x300, 0x200, 0x962E619D),
                rom("prom17_7", 0x500, 0x200, 0xB1F5148C),
            ],
        ),
        region(
            "videoattr_proms",
            0x200,
            0x00,
            &[rom("prom17_1", 0x0, 0x100, 0xCA0AF30C), rom("prom17_2", 0x100, 0x100, 0xF3C55174)],
        ),
    ],
};

/// Markham.
pub static MARKHAM: RomSetDesc = RomSetDesc {
    shortname: "markham",
    parent: None,
    bios: None,
    description: "Markham",
    year: "1983",
    manufacturer: "Sun Electronics",
    driver_id: "ikki",
    screen: ScreenSpec {
        width: 240,
        height: 224,
        refresh_hz: 59.637405,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("tv3.9", 0x0, 0x2000, 0x59391637),
                rom("tvg4.10", 0x2000, 0x2000, 0x1837BCCE),
                rom("tvg5.11", 0x4000, 0x2000, 0x651DA602),
            ],
        ),
        region(
            "subcpu",
            0x10000,
            0x00,
            &[rom("tvg1.5", 0x0, 0x2000, 0xC5299766), rom("tvg2.6", 0x4000, 0x2000, 0xB216300A)],
        ),
        region(
            "gfx1",
            0x6000,
            0x00,
            &[
                rom("tvg6.84", 0x0, 0x2000, 0xAB933AE5),
                rom("tvg7.85", 0x2000, 0x2000, 0xCE8EDDA7),
                rom("tvg8.86", 0x4000, 0x2000, 0x74D1536A),
            ],
        ),
        region(
            "gfx2",
            0x6000,
            0x00,
            &[
                rom("tvg9.87", 0x0, 0x2000, 0x42168675),
                rom("tvg10.88", 0x2000, 0x2000, 0xFA9FEB67),
                rom("tvg11.89", 0x4000, 0x2000, 0x71F3DD49),
            ],
        ),
        region(
            "proms",
            0x700,
            0x00,
            &[
                rom("14-3.99", 0x0, 0x100, 0x89D09126),
                rom("14-4.100", 0x100, 0x100, 0xE1CAFE6C),
                rom("14-5.101", 0x200, 0x100, 0x2D444FA6),
                rom("14-1.61", 0x300, 0x200, 0x3AD8306D),
                rom("14-2.115", 0x500, 0x200, 0x12A4F1FF),
            ],
        ),
    ],
};

/// Strength & Skill.
pub static STRNSKIL: RomSetDesc = RomSetDesc {
    shortname: "strnskil",
    parent: None,
    bios: None,
    description: "Strength & Skill",
    year: "1984",
    manufacturer: "Sun Electronics",
    driver_id: "ikki",
    screen: ScreenSpec {
        width: 240,
        height: 224,
        refresh_hz: 59.637405,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("tvg3.7", 0xC000, 0x4000, 0x31FD793A),
                rom("tvg4.8", 0x2000, 0x2000, 0xC58315B5),
                rom("tvg5.9", 0x4000, 0x2000, 0x29E7DED5),
                rom("tvg6.10", 0x6000, 0x2000, 0x8B126A4B),
            ],
        ),
        region(
            "subcpu",
            0x10000,
            0x00,
            &[rom("tvg1.2", 0x0, 0x2000, 0xB586B753), rom("tvg2.3", 0x2000, 0x2000, 0x8BD71BB6)],
        ),
        region(
            "gfx1",
            0x6000,
            0x00,
            &[
                rom("tvg7.90", 0x0, 0x2000, 0xEE3BD593),
                rom("tvg8.92", 0x2000, 0x2000, 0x1B265360),
                rom("tvg9.94", 0x4000, 0x2000, 0x776C7CA6),
            ],
        ),
        region(
            "gfx2",
            0x6000,
            0x00,
            &[
                rom("tvg12.102", 0x0, 0x2000, 0x68B9D888),
                rom("tvg11.101", 0x2000, 0x2000, 0x7F2179FF),
                rom("tvg10.100", 0x4000, 0x2000, 0x321AD963),
            ],
        ),
        region(
            "proms",
            0x800,
            0x00,
            &[
                rom("15-3.prm", 0x0, 0x100, 0xDBCD3BEC),
                rom("15-4.prm", 0x100, 0x100, 0x9EB7B6CF),
                rom("15-5.prm", 0x200, 0x100, 0x9B30A7F3),
                rom("15-1.prm", 0x300, 0x200, 0xD4F5B3D7),
                rom("15-2.prm", 0x500, 0x200, 0xCDFFEDE9),
            ],
        ),
        region("scroll_prom", 0x100, 0x00, &[rom("15-6.prm", 0x0, 0x100, 0xEC4FAF5B)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&IKKI, &MARKHAM, &STRNSKIL];
