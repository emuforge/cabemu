//! ROM sets, from MAME 0.289's `src/mame/dataeast/battlera.cpp`.

use cab_rom::RomSetDesc;

use super::battlera::DRIVER_ID;
use cab_gaelco::romset;

romset! { BATTLERA, "battlera", None, "Battle Rangers (World)", "1988", "Data East Corporation", DRIVER_ID, [256, 242, 59.826, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["00_e1.bin", 0x10000, 0xaa1cbe69, 0x0, NONE]
        ["es01.rom", 0x10000, 0x9fea3189, 0x10000, NONE]
        ["02_e4.bin", 0x10000, 0xcd72f580, 0x20000, NONE]
        ["es05.rom", 0x10000, 0x551fa331, 0x80000, NONE]
        ["es06.rom", 0x10000, 0xab91aac8, 0x90000, NONE]
        ["es07.rom", 0x10000, 0x8d15a3d0, 0xa0000, NONE]
        ["es08.rom", 0x10000, 0x38f06039, 0xb0000, NONE]
        ["es09.rom", 0x10000, 0xb718c47d, 0xc0000, NONE]
        ["es10-1.rom", 0x10000, 0xd3cddc02, 0xd0000, NONE]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["es11.rom", 0x10000, 0xf5b29c9c, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&BATTLERA];
