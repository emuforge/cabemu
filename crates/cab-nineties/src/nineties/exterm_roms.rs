//! ROM sets, from MAME 0.289's `src/mame/gottlieb/exterm.cpp`.

use cab_rom::RomSetDesc;

use super::exterm::DRIVER_ID;
use cab_gaelco::romset;

romset! { EXTERM, "exterm", None, "Exterminator", "1989", "Premier Technology", DRIVER_ID, [256, 240, 59.5579, Horizontal], 2, 4, false, true, {
    "maincpu", 0x200000, 0x00, [
        ["v101bg0", 0x10000, 0x8c8e72cf, 0x0, SKIP_1]
        ["v101bg1", 0x10000, 0xcc2da0d8, 0x1, SKIP_1]
        ["v101bg2", 0x10000, 0x2dcb3653, 0x20000, SKIP_1]
        ["v101bg3", 0x10000, 0x4aedbba0, 0x20001, SKIP_1]
        ["v101bg4", 0x10000, 0x576922d4, 0x40000, SKIP_1]
        ["v101bg5", 0x10000, 0xa54a4bc2, 0x40001, SKIP_1]
        ["v101bg6", 0x10000, 0x7584a676, 0x60000, SKIP_1]
        ["v101bg7", 0x10000, 0xa4f24ff6, 0x60001, SKIP_1]
        ["v101bg8", 0x10000, 0xfda165d6, 0x80000, SKIP_1]
        ["v101bg9", 0x10000, 0xe112a4c4, 0x80001, SKIP_1]
        ["v101bg10", 0x10000, 0xf1a5cf54, 0xa0000, SKIP_1]
        ["v101bg11", 0x10000, 0x8677e754, 0xa0001, SKIP_1]
        ["v101fg0", 0x10000, 0x38230d7d, 0x180000, SKIP_1]
        ["v101fg1", 0x10000, 0x22a2bd61, 0x180001, SKIP_1]
        ["v101fg2", 0x10000, 0x9420e718, 0x1a0000, SKIP_1]
        ["v101fg3", 0x10000, 0x84992aa2, 0x1a0001, SKIP_1]
        ["v101fg4", 0x10000, 0x38da606b, 0x1c0000, SKIP_1]
        ["v101fg5", 0x10000, 0x842de63a, 0x1c0001, SKIP_1]
        ["v101p0", 0x10000, 0x6c8ee79a, 0x1e0000, SKIP_1]
        ["v101p1", 0x10000, 0x557bfc84, 0x1e0001, SKIP_1]
    ];
    "p5sound:audiocpu", 0x10000, 0x00, [
        ["v101d1", 0x8000, 0x83268b7d, 0x8000, NONE]
    ];
    "p5sound:speechcpu", 0x10000, 0x00, [
        ["v101y1", 0x8000, 0xcbeaa837, 0x8000, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&EXTERM];
