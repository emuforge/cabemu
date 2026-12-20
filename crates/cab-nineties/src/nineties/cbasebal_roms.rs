//! ROM sets, from MAME 0.289's `src/mame/capcom/cbasebal.cpp`.

use cab_rom::RomSetDesc;

use super::cbasebal::DRIVER_ID;
use cab_gaelco::romset;

romset! { CBASEBAL, "cbasebal", None, "Capcom Baseball (Japan)", "1989", "Capcom", DRIVER_ID, [384, 224, 60.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x90000, 0x00, [
        ["cbj10.11j", 0x8000, 0xbbff0acc, 0x0, NONE]
        ["cbj07.16f", 0x20000, 0x8111d13f, 0x10000, NONE]
        ["cbj06.14f", 0x20000, 0x9aaa0e37, 0x30000, NONE]
        ["cbj05.13f", 0x20000, 0xd0089f37, 0x50000, NONE]
    ];
    "text", 0x10000, 0x00, [
        ["cbj13.16m", 0x10000, 0x2359fa0a, 0x0, NONE]
    ];
    "tiles", 0x80000, 0x00, [
        ["cbj02.1f", 0x20000, 0xd6740535, 0x0, NONE]
        ["cbj03.2f", 0x20000, 0x88098dcd, 0x20000, NONE]
        ["cbj08.1j", 0x20000, 0x5f3344bf, 0x40000, NONE]
        ["cbj09.2j", 0x20000, 0xaafffdae, 0x60000, NONE]
    ];
    "sprites", 0x80000, 0x00, [
        ["cbj11.1m", 0x20000, 0xbdc1507d, 0x0, NONE]
        ["cbj12.2m", 0x20000, 0x973f3efe, 0x20000, NONE]
        ["cbj14.1n", 0x20000, 0x765dabaa, 0x40000, NONE]
        ["cbj15.2n", 0x20000, 0x74756de5, 0x60000, NONE]
    ];
    "oki", 0x80000, 0x00, [
        ["cbj01.1e", 0x20000, 0x1d8968bd, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&CBASEBAL];
