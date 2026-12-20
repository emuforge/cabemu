//! ROM sets, from MAME 0.289's `src/mame/atari/sprint2.cpp`.

use cab_rom::RomSetDesc;

use super::roms::romset;
use super::sprint1::DRIVER_ID;

romset! { SPRINT1, "sprint1", None, "Sprint 1", "1978", "Atari (Kee Games)", DRIVER_ID, [512, 224, 60.114504, Horizontal], 1, 1, false, true, {
    "maincpu", 0x10000, 0x00, [
        ["6290-01.b1", 0x800, 0x41fc985e, 0x2000, NONE]
        ["6291-01.c1", 0x800, 0x07f7a920, 0x2800, NONE]
        ["6442-01.d1", 0x800, 0xe9ff0124, 0x3000, NONE]
        ["6443-01.e1", 0x800, 0xd6bb00d0, 0x3800, NONE]
    ];
    "tiles", 0x400, 0x00, [
        ["6396-01.p4", 0x200, 0x801b42dd, 0x200, NONE]
        ["6397-01.r4", 0x200, 0x135ba1aa, 0x0, NONE]
    ];
    "sprites", 0x400, 0x00, [
        ["6399-01.j6", 0x200, 0x63d685b2, 0x200, NONE]
        ["6398-01.k6", 0x200, 0xc9e1017e, 0x0, NONE]
    ];
    "proms", 0x120, 0x00, [
        ["6400-01.m2", 0x100, 0xb8094b4c, 0x0, NONE]
        ["6401-01.e2", 0x20, 0x857df8db, 0x100, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SPRINT1];
