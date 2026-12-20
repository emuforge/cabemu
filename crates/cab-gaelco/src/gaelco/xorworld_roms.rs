//! ROM sets, from MAME 0.289's `src/mame/gaelco/xorworld.cpp`.

use cab_rom::RomSetDesc;

use super::common::romset;
use super::xorworld::DRIVER_ID;

romset! { XORWORLD, "xorworld", None, "Xor World (ver 1.2, checksum DB5D0F, prototype)", "1990", "Gaelco", DRIVER_ID, [256, 224, 60.0, Horizontal], 2, 2, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["c13.bin", 0x10000, 0x615a864d, 0x0, SKIP_1]
        ["b13.bin", 0x10000, 0x632e8ee5, 0x1, SKIP_1]
    ];
    "gfx", 0x20000, 0x00, [
        ["d9.bin", 0x10000, 0xda8d4d65, 0x0, NONE]
        ["d10.bin", 0x10000, 0x3b1d6f24, 0x10000, NONE]
    ];
    "proms", 0x300, 0x00, [
        ["b4.bin", 0x100, 0x75e468af, 0x0, NONE]
        ["b7.bin", 0x100, 0x7e1cd146, 0x100, NONE]
        ["b5.bin", 0x100, 0xc1b9d9f9, 0x200, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&XORWORLD];
