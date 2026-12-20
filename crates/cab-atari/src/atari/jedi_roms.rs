//! Return of the Jedi's ROM sets, from MAME 0.289's `atari/jedi.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static JEDI: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x1C000,
        0x00,
        &[
            rom("136030-221.14f", 0x4000, 0x414d05e3, 0x8000, RomFlags::NONE),
            rom("136030-222.13f", 0x4000, 0x7b3f21be, 0xC000, RomFlags::NONE),
            rom("136030-123.13d", 0x4000, 0x877f554a, 0x10000, RomFlags::NONE),
            rom("136030-124.13b", 0x4000, 0xe72d41db, 0x14000, RomFlags::NONE),
            rom("136030-122.13a", 0x4000, 0xcce7ced5, 0x18000, RomFlags::NONE),
        ],
    ),
    region(
        "audiocpu",
        0x10000,
        0x00,
        &[
            rom("136030-133.01c", 0x4000, 0x6c601c69, 0x8000, RomFlags::NONE),
            rom("136030-134.01a", 0x4000, 0x5e36c564, 0xC000, RomFlags::NONE),
        ],
    ),
    region(
        "tx_gfx",
        0x2000,
        0x00,
        &[rom("136030-215.11t", 0x2000, 0x3e49491f, 0x0, RomFlags::NONE)],
    ),
    region(
        "bg_gfx",
        0x10000,
        0x00,
        &[
            rom("136030-126.06r", 0x8000, 0x9c55ece8, 0x0, RomFlags::NONE),
            rom("136030-127.06n", 0x8000, 0x4b09dcc5, 0x8000, RomFlags::NONE),
        ],
    ),
    region(
        "spr_gfx",
        0x20000,
        0x00,
        &[
            rom("136030-130.01h", 0x8000, 0x2646a793, 0x0, RomFlags::NONE),
            rom("136030-131.01f", 0x8000, 0x60107350, 0x8000, RomFlags::NONE),
            rom("136030-128.01m", 0x8000, 0x24663184, 0x10000, RomFlags::NONE),
            rom("136030-129.01k", 0x8000, 0xac86b98c, 0x18000, RomFlags::NONE),
        ],
    ),
    region(
        "proms",
        0x1000,
        0x00,
        &[
            rom("136030-117.bin", 0x400, 0x9831bd55, 0x0, RomFlags::NONE),
            rom("136030-118.bin", 0x400, 0x261fbfe7, 0x800, RomFlags::NONE),
        ],
    ),
];
