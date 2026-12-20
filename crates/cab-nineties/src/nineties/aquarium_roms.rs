//! ROM sets, from MAME 0.289's `src/mame/excellent/aquarium.cpp`.

use cab_rom::RomSetDesc;

use super::aquarium::DRIVER_ID;
use cab_gaelco::romset;

romset! { AQUARIUM, "aquarium", None, "Aquarium (US)", "1996", "Excellent System", DRIVER_ID, [320, 256, 60.0, Horizontal], 2, 2, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["aquar3.13h", 0x80000, 0xf197991e, 0x0, SWAP_16]
    ];
    "audiocpu", 0x40000, 0x00, [
        ["excellent_5.10c", 0x40000, 0xfa555be1, 0x0, NONE]
    ];
    "mid", 0x80000, 0x00, [
        ["excellent_1.15b", 0x80000, 0x575df6ac, 0x0, SWAP_16]
    ];
    "mid_hi", 0x20000, 0x00, [
        ["excellent_6.15d", 0x20000, 0x9065b146, 0x0, NONE]
    ];
    "bak", 0x80000, 0x00, [
        ["excellent_8.14g", 0x80000, 0x915520c4, 0x0, SWAP_16]
    ];
    "bak_hi", 0x20000, 0x00, [
        ["excellent_7.17g", 0x20000, 0xb96b2b82, 0x0, NONE]
    ];
    "txt", 0x60000, 0x00, [
        ["excellent_2.17e", 0x20000, 0xaa071b05, 0x0, SWAP_16]
    ];
    "spritegen", 0x200000, 0x00, [
        ["d23c8000.1f", 0x100000, 0x14758b3c, 0x0, SWAP_16]
    ];
    "oki", 0x100000, 0x00, [
        ["excellent_4.7d", 0x80000, 0x9a4af531, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&AQUARIUM];
