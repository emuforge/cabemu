//! Bad Lands' ROM sets, from MAME 0.289's `atari/badlands.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static BADLANDS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x40000,
        0x00,
        &[
            rom("136074-1008.20f", 0x10000, 0xa3da5774, 0x0, RomFlags::SKIP_1),
            rom("136074-1006.27f", 0x10000, 0xaa03b4f3, 0x1, RomFlags::SKIP_1),
            rom("136074-1009.17f", 0x10000, 0x0e2e807f, 0x20000, RomFlags::SKIP_1),
            rom("136074-1007.24f", 0x10000, 0x99a20c2c, 0x20001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "audiocpu",
        0x10000,
        0x00,
        &[rom("136074-1018.9c", 0x10000, 0xa05fd146, 0x0, RomFlags::NONE)],
    ),
    region(
        "tiles",
        0x60000,
        0x00,
        &[
            rom("136074-1012.4n", 0x10000, 0x5d124c6c, 0x0, RomFlags::NONE),
            rom("136074-1013.2n", 0x10000, 0xb1ec90d6, 0x10000, RomFlags::NONE),
            rom("136074-1014.4s", 0x10000, 0x248a6845, 0x20000, RomFlags::NONE),
            rom("136074-1015.2s", 0x10000, 0x792296d8, 0x30000, RomFlags::NONE),
            rom("136074-1016.4u", 0x10000, 0x878f7c66, 0x40000, RomFlags::NONE),
            rom("136074-1017.2u", 0x10000, 0xad0071a3, 0x50000, RomFlags::NONE),
        ],
    ),
    region(
        "sprites",
        0x30000,
        0x00,
        &[
            rom("136074-1010.14r", 0x10000, 0xc15f629e, 0x0, RomFlags::NONE),
            rom("136074-1011.10r", 0x10000, 0xfb0b6717, 0x10000, RomFlags::NONE),
            rom("136074-1019.14t", 0x10000, 0x0e26bff6, 0x20000, RomFlags::NONE),
        ],
    ),
    region(
        "plds",
        0xC00,
        0x00,
        &[
            rom("136074-1001.26c", 0x117, 0x04c3be6a, 0x0, RomFlags::OPTIONAL),
            rom("136074-1002.21r", 0x117, 0xf68bf41d, 0x200, RomFlags::OPTIONAL),
            rom("136074-1003.16s", 0x117, 0xa288bbd0, 0x400, RomFlags::OPTIONAL),
            rom("136074-1004.9n", 0x117, 0x5ffbdaad, 0x600, RomFlags::OPTIONAL),
            rom("136074-1005.12e", 0x117, 0x9df77c79, 0x800, RomFlags::OPTIONAL),
            rom("136074-2000.26r", 0x117, 0xfb8fb3d0, 0xA00, RomFlags::OPTIONAL),
        ],
    ),
];
