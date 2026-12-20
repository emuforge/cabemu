//! ROM sets, from MAME 0.289's `src/mame/f32/silvmil.cpp`.

use cab_rom::RomSetDesc;

use super::silvmil::DRIVER_ID;
use cab_gaelco::romset;

romset! { SILVMIL, "silvmil", None, "Silver Millennium", "1995", "Para", DRIVER_ID, [320, 240, 60.0, Rotate270], 2, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["d-13_u3.bin", 0x40000, 0x46106c59, 0x0, SKIP_1]
        ["d-14_u2.bin", 0x40000, 0x65421eca, 0x1, SKIP_1]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["d-11_uz02.bin", 0x10000, 0xb41289e6, 0x0, NONE]
    ];
    "oki", 0x40000, 0x00, [
        ["d-12_uz1.bin", 0x40000, 0xa170d8a9, 0x0, NONE]
    ];
    // Whole files one after another; the driver spreads them as MAME's ROM_CONTINUE does.
    "tiles", 0x400000, 0x00, [
        ["d-16_u41.bin", 0x80000, 0xff5ea605, 0x0, NONE]
        ["d-15_u42.bin", 0x80000, 0x5f72d6cc, 0x80000, NONE]
        ["d-20_pat01.bin", 0x80000, 0xcc4d3b49, 0x100000, NONE]
        ["d-17_pat11.bin", 0x80000, 0x2facb3f1, 0x180000, NONE]
        ["d-17_pat02.bin", 0x80000, 0xaddc5261, 0x200000, NONE]
        ["d-18_pat12.bin", 0x80000, 0xa429b237, 0x280000, NONE]
        ["d-18_pat03.bin", 0x80000, 0x36b9c407, 0x300000, NONE]
        ["d-19_pat13.bin", 0x80000, 0xaf2507ce, 0x380000, NONE]
    ];
    "sprites", 0x200000, 0x00, [
        ["d-17_u53.bin", 0x80000, 0x4d177bda, 0x0, SKIP_1]
        ["d-18_u54.bin", 0x80000, 0x218c4471, 0x1, SKIP_1]
        ["d-19_u55.bin", 0x80000, 0x59507521, 0x100000, SKIP_1]
        ["d-20_u56.bin", 0x80000, 0xe67c2c7d, 0x100001, SKIP_1]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SILVMIL];
