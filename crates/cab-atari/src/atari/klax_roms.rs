//! Klax's ROM sets, from MAME 0.289's `atari/klax.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static KLAX: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x40000,
        0x00,
        &[
            rom("136075-6006.3n", 0x10000, 0xe8991709, 0x0, RomFlags::SKIP_1),
            rom("136075-6005.1n", 0x10000, 0x72b8c510, 0x1, RomFlags::SKIP_1),
            rom("136075-6008.3k", 0x10000, 0xc7c91a9d, 0x20000, RomFlags::SKIP_1),
            rom("136075-6007.1k", 0x10000, 0xd2021a88, 0x20001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "tiles",
        0x40000,
        0x00,
        &[
            rom("136075-2010.17x", 0x10000, 0x15290a0d, 0x0, RomFlags::SKIP_1),
            rom("136075-2009.17u", 0x10000, 0x6368dbaf, 0x1, RomFlags::SKIP_1),
            rom("136075-2012.12x", 0x10000, 0xc0d9eb0f, 0x20000, RomFlags::SKIP_1),
            rom("136075-2011.12u", 0x10000, 0xe83cca91, 0x20001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "sprites",
        0x20000,
        0x00,
        &[
            rom("136075-2014.17y", 0x10000, 0x5c551e92, 0x0, RomFlags::SKIP_1),
            rom("136075-2013.17w", 0x10000, 0x36764bbc, 0x1, RomFlags::SKIP_1),
        ],
    ),
    region(
        "oki",
        0x40000,
        0x00,
        &[
            rom("136075-1015.14b", 0x10000, 0x4d24c768, 0x0, RomFlags::NONE),
            rom("136075-1016.12b", 0x10000, 0x12e9b4b7, 0x10000, RomFlags::NONE),
        ],
    ),
    region(
        "pals",
        0x573,
        0x00,
        &[
            rom("136075-1000.11c.bin", 0x117, 0xfb86e94a, 0x0, RomFlags::OPTIONAL),
            rom("136075-1001.18l.bin", 0x117, 0xcd21acfe, 0x0, RomFlags::OPTIONAL),
            rom("136075-1002.8w.bin", 0x117, 0x4a7b6c44, 0x0, RomFlags::OPTIONAL),
            rom("136075-1003.9w.bin", 0x117, 0x72f7f904, 0x0, RomFlags::OPTIONAL),
            rom("136075-1004.6w.bin", 0x117, 0x6cd3270d, 0x0, RomFlags::OPTIONAL),
        ],
    ),
];
