//! ROM sets, from MAME 0.289's `src/mame/atari/sprint4.cpp`.

use cab_rom::RomSetDesc;

use super::roms::romset;
use super::sprint4::DRIVER_ID;

romset! { SPRINT4, "sprint4", None, "Sprint 4 (Rev 03)", "1977", "Atari", DRIVER_ID, [256, 224, 60.114504, Rotate180], 4, 2, false, true, {
    "maincpu", 0x8000, 0x00, [
        ["30034-03.p1", 0x800, 0xa55aef81, 0x2800, NONE]
        ["30035-03.j1", 0x800, 0x90c1abee, 0x6800, NONE]
        ["30036-03.n1", 0x800, 0x55a0749f, 0x3000, NONE]
        ["30037-03.k1", 0x800, 0x7730ec67, 0x7000, NONE]
        ["30038-03.m1", 0x800, 0x142a4603, 0x3800, NONE]
        ["30039-03.l1", 0x800, 0xd3ffa2fc, 0x7800, NONE]
    ];
    "gfx1", 0x1000, 0x00, [
        ["30025-01.j6", 0x800, 0x748ca960, 0x0, NONE]
        ["30026-01.h6", 0x800, 0xa50253d4, 0x800, NONE]
    ];
    "gfx2", 0xc00, 0x00, [
        ["30028-03.n6", 0x400, 0xd3337030, 0x0, NONE]
        ["30029-03.m6", 0x400, 0x77e04ba4, 0x400, NONE]
        ["30030-03.l6", 0x400, 0xaa1b45ab, 0x800, NONE]
    ];
    "user1", 0x200, 0x00, [
        ["30024-01.p8", 0x200, 0xe71d2e22, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SPRINT4];
