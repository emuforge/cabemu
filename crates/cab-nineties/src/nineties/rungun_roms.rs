//! ROM sets, from MAME 0.289's `src/mame/konami/rungun.cpp`.

use cab_rom::RomSetDesc;

use super::rungun::DRIVER_ID;
use cab_gaelco::romset;

romset! { RUNGUN, "rungun", None, "Run and Gun (ver EAA 1993 10.8)", "1993", "Konami", DRIVER_ID, [416, 224, 59.1856, Horizontal], 2, 3, false, false, {
    "maincpu", 0x300000, 0x00, [
        ["247eaa03.bin", 0x80000, 0xf5c91ec0, 0x0, SKIP_1]
        ["247eaa04.bin", 0x80000, 0x0e62471f, 0x1, SKIP_1]
        ["247b01.23n", 0x100000, 0x2d774f27, 0x100000, SKIP_1]
        ["247b02.21n", 0x100000, 0xd088c9de, 0x100001, SKIP_1]
    ];
    "soundcpu", 0x30000, 0x00, [
        ["247a05", 0x20000, 0x64e85430, 0x0, NONE]
    ];
    "gfx1", 0x400000, 0x00, [
        ["247a13", 0x200000, 0xc5a8ef29, 0x0, NONE]
    ];
    "k055673", 0x800000, 0x00, [
        ["247-a11", 0x200000, 0xc3f60854, 0x0, NONE]
        ["247-a08", 0x200000, 0x3e315eef, 0x200000, NONE]
        ["247-a09", 0x200000, 0x5ca7bc06, 0x400000, NONE]
        ["247-a10", 0x200000, 0xa5ccd243, 0x600000, NONE]
    ];
    "gfx3", 0x20000, 0x00, [
        ["247-a12", 0x20000, 0x57a8d26e, 0x0, NONE]
    ];
    "k054539", 0x400000, 0x00, [
        ["247-a06", 0x200000, 0xb8b2a67e, 0x0, NONE]
        ["247-a07", 0x200000, 0x0108142d, 0x200000, NONE]
    ];
    "eeprom", 0x80, 0x00, [
        ["rungun.nv", 0x80, 0x7bbf0e3c, 0x0, NONE]
    ];
} }

romset! { RUNGUND, "rungund", Some("rungun"), "Run and Gun (ver EAA 1993 10.8) (dual screen with demux adapter)", "1993", "Konami", DRIVER_ID, [832, 224, 59.1856, Horizontal], 4, 3, false, false, {
    "maincpu", 0x300000, 0x00, [
        ["247eaa03.bin", 0x80000, 0xf5c91ec0, 0x0, SKIP_1]
        ["247eaa04.bin", 0x80000, 0x0e62471f, 0x1, SKIP_1]
        ["247b01.23n", 0x100000, 0x2d774f27, 0x100000, SKIP_1]
        ["247b02.21n", 0x100000, 0xd088c9de, 0x100001, SKIP_1]
    ];
    "soundcpu", 0x30000, 0x00, [
        ["247a05", 0x20000, 0x64e85430, 0x0, NONE]
    ];
    "gfx1", 0x400000, 0x00, [
        ["247a13", 0x200000, 0xc5a8ef29, 0x0, NONE]
    ];
    "k055673", 0x800000, 0x00, [
        ["247-a11", 0x200000, 0xc3f60854, 0x0, NONE]
        ["247-a08", 0x200000, 0x3e315eef, 0x200000, NONE]
        ["247-a09", 0x200000, 0x5ca7bc06, 0x400000, NONE]
        ["247-a10", 0x200000, 0xa5ccd243, 0x600000, NONE]
    ];
    "gfx3", 0x20000, 0x00, [
        ["247-a12", 0x20000, 0x57a8d26e, 0x0, NONE]
    ];
    "k054539", 0x400000, 0x00, [
        ["247-a06", 0x200000, 0xb8b2a67e, 0x0, NONE]
        ["247-a07", 0x200000, 0x0108142d, 0x200000, NONE]
    ];
    "eeprom", 0x80, 0x00, [
        ["rungun.nv", 0x80, 0x7bbf0e3c, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&RUNGUN, &RUNGUND];
