//! Xybots' ROM sets, from MAME 0.289's `atari/xybots.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static XYBOTS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x90000,
        0x00,
        &[
            rom("136054-2112.17cd", 0x10000, 0x16d64748, 0x0, RomFlags::SKIP_1),
            rom("136054-2113.19cd", 0x10000, 0x2677d44a, 0x1, RomFlags::SKIP_1),
            rom("136054-2114.17b", 0x8000, 0xd31890cb, 0x20000, RomFlags::SKIP_1),
            rom("136054-2115.19b", 0x8000, 0x750ab1b0, 0x20001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "jsa:cpu",
        0x10000,
        0x00,
        &[rom("136054-1116.2k", 0x10000, 0x3b9f155d, 0x0, RomFlags::NONE)],
    ),
    region(
        "tiles",
        0x40000,
        0x00,
        &[
            rom("136054-2102.12l", 0x8000, 0xc1309674, 0x0, RomFlags::NONE),
            rom("136054-2103.11l", 0x10000, 0x907c024d, 0x10000, RomFlags::NONE),
            rom("136054-2117.8l", 0x10000, 0x0cc9b42d, 0x30000, RomFlags::NONE),
        ],
    ),
    region(
        "sprites",
        0x80000,
        0x00,
        &[
            rom("136054-1105.2e", 0x10000, 0x315a4274, 0x0, RomFlags::NONE),
            rom("136054-1106.2ef", 0x10000, 0x3d8c1dd2, 0x10000, RomFlags::NONE),
            rom("136054-1107.2f", 0x10000, 0xb7217da5, 0x20000, RomFlags::NONE),
            rom("136054-1108.2fj", 0x10000, 0x77ac65e1, 0x30000, RomFlags::NONE),
            rom("136054-1109.2jk", 0x10000, 0x1b482c53, 0x40000, RomFlags::NONE),
            rom("136054-1110.2k", 0x10000, 0x99665ff4, 0x50000, RomFlags::NONE),
            rom("136054-1111.2l", 0x10000, 0x416107ee, 0x60000, RomFlags::NONE),
        ],
    ),
    region(
        "chars",
        0x2000,
        0x00,
        &[rom("136054-1101.5c", 0x2000, 0x59c028a2, 0x0, RomFlags::NONE)],
    ),
];
