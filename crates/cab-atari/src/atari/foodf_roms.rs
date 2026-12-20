//! Food Fight's ROM sets, from MAME 0.289's `atari/foodf.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static FOODF: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        0x00,
        &[
            rom("136020-301.8c", 0x2000, 0xdfc3d5a8, 0x1, RomFlags::SKIP_1),
            rom("136020-302.9c", 0x2000, 0xef92dc5c, 0x0, RomFlags::SKIP_1),
            rom("136020-303.8d", 0x2000, 0x64b93076, 0x4001, RomFlags::SKIP_1),
            rom("136020-204.9d", 0x2000, 0xea596480, 0x4000, RomFlags::SKIP_1),
            rom("136020-305.8e", 0x2000, 0xe6cff1b1, 0x8001, RomFlags::SKIP_1),
            rom("136020-306.9e", 0x2000, 0x95159a3e, 0x8000, RomFlags::SKIP_1),
            rom("136020-307.8f", 0x2000, 0x17828dbb, 0xC001, RomFlags::SKIP_1),
            rom("136020-208.9f", 0x2000, 0x608690c9, 0xC000, RomFlags::SKIP_1),
        ],
    ),
    region(
        "tiles",
        0x2000,
        0x00,
        &[rom("136020-109.6lm", 0x2000, 0xc13c90eb, 0x0, RomFlags::NONE)],
    ),
    region(
        "sprites",
        0x4000,
        0x00,
        &[
            rom("136020-110.4e", 0x2000, 0x8870e3d6, 0x0, RomFlags::NONE),
            rom("136020-111.4d", 0x2000, 0x84372edf, 0x2000, RomFlags::NONE),
        ],
    ),
    region("proms", 0x100, 0x00, &[rom("136020-112.2p", 0x100, 0x0aa962d6, 0x0, RomFlags::NONE)]),
    region("nvram", 0x100, 0x00, &[rom("foodf.nv", 0x100, 0xa4186b13, 0x0, RomFlags::NONE)]),
];
