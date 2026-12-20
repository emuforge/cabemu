//! Atari Tetris's ROM sets, from MAME 0.289's `atari/atetris.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static ATETRIS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        0x00,
        &[rom("136066-1100.45f", 0x10000, 0x2acbdb09, 0x0, RomFlags::NONE)],
    ),
    region(
        "tiles",
        0x10000,
        0x00,
        &[rom("136066-1101.35a", 0x10000, 0x84a1939f, 0x0, RomFlags::NONE)],
    ),
];
