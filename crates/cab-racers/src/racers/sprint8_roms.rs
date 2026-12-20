//! ROM sets, from MAME 0.289's `src/mame/atari/sprint8.cpp`.

use cab_rom::RomSetDesc;

use super::roms::romset;
use super::sprint8::DRIVER_ID;

romset! { SPRINT8, "sprint8", None, "Sprint 8", "1977", "Atari", DRIVER_ID, [496, 232, 60.0, Horizontal], 8, 2, false, true, {
    "maincpu", 0x10000, 0x00, [
        ["7313.j1", 0x800, 0x1231f944, 0x2400, NONE]
        ["7314.h1", 0x800, 0xc77c0d49, 0x2c00, NONE]
        ["7314.h1", 0x800, 0xc77c0d49, 0xf800, NONE]
    ];
    "tiles", 0x200, 0x00, [
        ["7315-01.n6", 0x200, 0xe2f603d0, 0x0, NONE]
    ];
    "cars", 0x100, 0x00, [
        ["7316-01.j5", 0x100, 0x32c028e3, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SPRINT8];
