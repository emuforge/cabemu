//! Rampart's ROM sets, from MAME 0.289's `atari/rampart.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static RAMPART: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x100000,
        0x00,
        &[
            rom("136082-1033.13l", 0x80000, 0x5c36795f, 0x0, RomFlags::SKIP_1),
            rom("136082-1032.13j", 0x80000, 0xec7bc38c, 0x1, RomFlags::SKIP_1),
            rom("136082-2031.13l", 0x10000, 0x07650c7e, 0x0, RomFlags::SKIP_1),
            rom("136082-2030.13h", 0x10000, 0xe2bf2a26, 0x1, RomFlags::SKIP_1),
        ],
    ),
    region(
        "gfx",
        0x20000,
        0x00,
        &[rom("136082-1009.2n", 0x20000, 0x23b95f59, 0x0, RomFlags::NONE)],
    ),
    region(
        "oki",
        0x40000,
        0x00,
        &[
            rom("136082-1007.2d", 0x20000, 0xc96a0fc3, 0x0, RomFlags::NONE),
            rom("136082-1008.1d", 0x20000, 0x518218d9, 0x20000, RomFlags::NONE),
        ],
    ),
    region(
        "eeprom",
        0x800,
        0x00,
        &[rom("rampart-eeprom.bin", 0x800, 0x0be57615, 0x0, RomFlags::NONE)],
    ),
    region(
        "plds",
        0xC00,
        0x00,
        &[
            rom("gal16v8-136082-1000.1j", 0x117, 0x18f82b38, 0x0, RomFlags::OPTIONAL),
            rom("gal16v8-136082-1001.4l", 0x117, 0x74d75d68, 0x200, RomFlags::OPTIONAL),
            rom("gal16v8-136082-1002.7k", 0x117, 0xf593401f, 0x400, RomFlags::OPTIONAL),
            rom("gal20v8-136082-1003.8j", 0x157, 0x67bb9705, 0x600, RomFlags::OPTIONAL),
            rom("gal20v8-136082-1004.8m", 0x157, 0x0001ed7d, 0x800, RomFlags::OPTIONAL),
            rom("gal16v8-136082-1006.12c", 0x117, 0x1f3b735d, 0xA00, RomFlags::OPTIONAL),
        ],
    ),
];
pub static RAMPART2P: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x100000,
        0x00,
        &[
            rom("136082-1033.13l", 0x80000, 0x5c36795f, 0x0, RomFlags::SKIP_1),
            rom("136082-1032.13j", 0x80000, 0xec7bc38c, 0x1, RomFlags::SKIP_1),
            rom("136082-2051.13kl", 0x20000, 0xd4e26d0f, 0x0, RomFlags::SKIP_1),
            rom("136082-2050.13h", 0x20000, 0xed2a49bd, 0x1, RomFlags::SKIP_1),
        ],
    ),
    region(
        "gfx",
        0x20000,
        0x00,
        &[rom("136082-1019.2n", 0x20000, 0xefa38bef, 0x0, RomFlags::NONE)],
    ),
    region(
        "oki",
        0x40000,
        0x00,
        &[
            rom("136082-1007.2d", 0x20000, 0xc96a0fc3, 0x0, RomFlags::NONE),
            rom("136082-1008.1d", 0x20000, 0x518218d9, 0x20000, RomFlags::NONE),
        ],
    ),
    region(
        "eeprom",
        0x800,
        0x00,
        &[rom("rampart-eeprom.bin", 0x800, 0x0be57615, 0x0, RomFlags::NONE)],
    ),
    region(
        "plds",
        0xC00,
        0x00,
        &[
            rom("gal16v8-136082-1000.1j", 0x117, 0x18f82b38, 0x0, RomFlags::OPTIONAL),
            rom("gal16v8-136082-1001.4l", 0x117, 0x74d75d68, 0x200, RomFlags::OPTIONAL),
            rom("gal16v8-136082-1002.7k", 0x117, 0xf593401f, 0x400, RomFlags::OPTIONAL),
            rom("gal20v8-136082-1003.8j", 0x157, 0x67bb9705, 0x600, RomFlags::OPTIONAL),
            rom("gal20v8-136082-1004.8m", 0x157, 0x0001ed7d, 0x800, RomFlags::OPTIONAL),
            rom("gal16v8-136082-1056.12c", 0x117, 0xbd70bf25, 0xA00, RomFlags::OPTIONAL),
        ],
    ),
];
