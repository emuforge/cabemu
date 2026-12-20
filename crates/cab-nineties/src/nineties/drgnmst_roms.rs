//! ROM sets, from MAME 0.289's `src/mame/unico/drgnmst.cpp`.

use cab_rom::RomSetDesc;

use super::drgnmst::DRIVER_ID;
use cab_gaelco::romset;

romset! { DRGNMST, "drgnmst", None, "Dragon Master (set 1)", "1994", "Unico", DRIVER_ID, [384, 224, 60.0, Horizontal], 2, 6, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["dm1000e", 0x80000, 0x29467dac, 0x0, SKIP_1]
        ["dm1000o", 0x80000, 0xba48e9cf, 0x1, SKIP_1]
    ];
    "user1", 0x1000, 0x00, [
        ["pic16c55.hex", 0xb7b, 0xf17011e7, 0x0, NONE]
    ];
    "oki1", 0x140000, 0x00, [
        ["dm1001", 0x100000, 0x63566f7f, 0x0, NONE]
    ];
    "oki2", 0x200000, 0x00, [
        ["dm1002", 0x200000, 0x0f1a874e, 0x0, NONE]
    ];
    "gfx1", 0x800000, 0x00, [
        ["dm1003", 0x200000, 0x0ca10e81, 0x0, SKIP_1]
        ["dm1005", 0x200000, 0x4c2b1db5, 0x1, SKIP_1]
        ["dm1004", 0x80000, 0x1a9ac249, 0x400000, SKIP_1]
        ["dm1006", 0x80000, 0xc46da6fc, 0x400001, SKIP_1]
    ];
    "gfx2", 0x200000, 0x00, [
        ["dm1007", 0x100000, 0xd5ad81c4, 0x1, SKIP_1]
        ["dm1008", 0x100000, 0xb8572be3, 0x0, SKIP_1]
    ];
} }

romset! { MASTFURY, "mastfury", None, "Master's Fury", "1996", "Unico", DRIVER_ID, [384, 224, 60.0, Horizontal], 2, 6, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["master012.4m", 0x80000, 0x020a3c50, 0x0, SKIP_1]
        ["master013.4m", 0x80000, 0x1e7dd287, 0x1, SKIP_1]
    ];
    "oki", 0x40000, 0x00, [
        ["dmast96_voi1x", 0x40000, 0xfc5161a1, 0x0, NONE]
    ];
    "gfx1", 0x800000, 0x00, [
        ["dmast96_mvo1x", 0x200000, 0x9a597497, 0x0, SKIP_1]
        ["dmast96_mvo3x", 0x200000, 0xbe01b829, 0x1, SKIP_1]
        ["dmast96_mvo2x", 0x100000, 0x3eab296c, 0x400000, SKIP_1]
        ["dmast96_mvo4x", 0x100000, 0xd870b6ce, 0x400001, SKIP_1]
    ];
    "gfx2", 0x400000, 0x00, [
        ["mf0016-3", 0x200000, 0x0946bc61, 0x0, SKIP_1]
        ["mf0016-4", 0x200000, 0x8f5b7c82, 0x1, SKIP_1]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&DRGNMST, &MASTFURY];
