//! ROM sets, from MAME 0.289's `src/mame/taito/gunbustr.cpp`.

use cab_rom::RomSetDesc;

use super::gunbustr::DRIVER_ID;
use cab_gaelco::romset;

romset! { GUNBUSTR, "gunbustr", None, "Gunbuster (World)", "1992", "Taito", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 2, true, true, {
    "maincpu", 0x100000, 0x00, [
        ["d27-23.bin", 0x40000, 0xcd1037cc, 0x0, SKIP_3]
        ["d27-22.bin", 0x40000, 0x475949fc, 0x1, SKIP_3]
        ["d27-21.bin", 0x40000, 0x60950a8a, 0x2, SKIP_3]
        ["d27-27.bin", 0x40000, 0xfd7d3d4c, 0x3, SKIP_3]
    ];
    "taito_en:audiocpu", 0x140000, 0x00, [
        ["d27-25.bin", 0x20000, 0xc88203cf, 0x100000, SKIP_1]
        ["d27-24.bin", 0x20000, 0x084bd8bd, 0x100001, SKIP_1]
    ];
    "tc0480scp", 0x100000, 0x00, [
        ["d27-01.bin", 0x80000, 0xf41759ce, 0x0, GROUP_2_SKIP_2]
        ["d27-02.bin", 0x80000, 0x92ab6430, 0x2, GROUP_2_SKIP_2]
    ];
    "sprites", 0x400000, 0x00, [
        ["d27-04.bin", 0x100000, 0xff8b9234, 0x300000, SWAP_16]
        ["d27-05.bin", 0x100000, 0x96d7c1a5, 0x200000, SWAP_16]
        ["d27-06.bin", 0x100000, 0xbbb934db, 0x100000, SWAP_16]
        ["d27-07.bin", 0x100000, 0x8ab4854e, 0x0, SWAP_16]
    ];
    "spritemap", 0x80000, 0x00, [
        ["d27-03.bin", 0x80000, 0x23bf2000, 0x0, NONE]
    ];
    "taito_en:ensoniq", 0x800000, 0x00, [
        ["d27-08.bin", 0x100000, 0x7c147e30, 0x0, SKIP_1]
        ["d27-09.bin", 0x100000, 0x3e060304, 0x200000, SKIP_1]
        ["d27-10.bin", 0x100000, 0xed894fe1, 0x600000, SKIP_1]
    ];
    "eeprom", 0x80, 0x00, [
        ["eeprom-gunbustr.bin", 0x80, 0xef3685a1, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&GUNBUSTR];
