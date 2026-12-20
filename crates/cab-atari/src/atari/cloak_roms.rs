//! Cloak & Dagger's ROM sets, from MAME 0.289's `atari/cloak.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static CLOAK: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        0x00,
        &[
            rom("136023-501.bin", 0x2000, 0xc2dbef1b, 0x4000, RomFlags::NONE),
            rom("136023-502.bin", 0x2000, 0x316d0c7b, 0x6000, RomFlags::NONE),
            rom("136023-503.bin", 0x4000, 0xb9c291a6, 0x8000, RomFlags::NONE),
            rom("136023-504.bin", 0x4000, 0xd014a1c0, 0xC000, RomFlags::NONE),
        ],
    ),
    region(
        "slave",
        0x10000,
        0x00,
        &[
            rom("136023-509.bin", 0x2000, 0x46c021a4, 0x2000, RomFlags::NONE),
            rom("136023-510.bin", 0x2000, 0x8c9cf017, 0x4000, RomFlags::NONE),
            rom("136023-511.bin", 0x2000, 0x66fd8a34, 0x6000, RomFlags::NONE),
            rom("136023-512.bin", 0x2000, 0x48c8079e, 0x8000, RomFlags::NONE),
            rom("136023-513.bin", 0x2000, 0x13f1cbab, 0xA000, RomFlags::NONE),
            rom("136023-514.bin", 0x2000, 0x6f8c7991, 0xC000, RomFlags::NONE),
            rom("136023-515.bin", 0x2000, 0x835438a0, 0xE000, RomFlags::NONE),
        ],
    ),
    region(
        "chars",
        0x2000,
        0x00,
        &[
            rom("136023-105.bin", 0x1000, 0xee443909, 0x0, RomFlags::NONE),
            rom("136023-106.bin", 0x1000, 0xd708b132, 0x1000, RomFlags::NONE),
        ],
    ),
    region(
        "sprites",
        0x2000,
        0x00,
        &[
            rom("136023-107.bin", 0x1000, 0xc42c84a4, 0x0, RomFlags::NONE),
            rom("136023-108.bin", 0x1000, 0x4fe13d58, 0x1000, RomFlags::NONE),
        ],
    ),
    region("proms", 0x100, 0x00, &[rom("136023-116.3n", 0x100, 0xef2668e5, 0x0, RomFlags::NONE)]),
];
