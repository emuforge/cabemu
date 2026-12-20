//! ROM sets, from MAME 0.289's `src/mame/unico/silkroad.cpp`.

use cab_rom::RomSetDesc;

use super::silkroad::DRIVER_ID;
use cab_gaelco::romset;

romset! { SILKROAD, "silkroad", None, "The Legend of Silkroad", "1999", "Unico", DRIVER_ID, [380, 224, 60.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x200000, 0x00, [
        ["rom02.bin", 0x100000, 0x4e5200fc, 0x0, GROUP_2_SKIP_2]
        ["rom03.bin", 0x100000, 0x73ccc78c, 0x2, GROUP_2_SKIP_2]
    ];
    "gfx", 0x1800000, 0x00, [
        ["rom12.rom12", 0x200000, 0x96393d04, 0x0, NONE]
        ["rom08.rom08", 0x200000, 0x23f1d462, 0x800000, NONE]
        ["rom04.rom04", 0x200000, 0xd9f0bbd7, 0x1000000, NONE]
        ["rom13.rom13", 0x200000, 0x4ca1698e, 0x200000, NONE]
        ["rom09.rom09", 0x200000, 0xef0b5bf4, 0xa00000, NONE]
        ["rom05.rom05", 0x200000, 0x512d6e25, 0x1200000, NONE]
        ["rom14.rom14", 0x200000, 0xd00b19c4, 0x400000, NONE]
        ["rom10.rom10", 0x200000, 0x7d324280, 0xc00000, NONE]
        ["rom06.rom06", 0x200000, 0x3ac26060, 0x1400000, NONE]
        ["rom07.rom07", 0x200000, 0x9fc6ff9d, 0x600000, NONE]
        ["rom11.rom11", 0x200000, 0x11abaf1c, 0xe00000, NONE]
        ["rom15.rom15", 0x200000, 0x26a3b168, 0x1600000, NONE]
    ];
    "oki1", 0x80000, 0x00, [
        ["rom00.bin", 0x80000, 0xb10ba7ab, 0x0, NONE]
    ];
    "oki2", 0x40000, 0x00, [
        ["rom01.bin", 0x40000, 0xdb8cb455, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SILKROAD];
