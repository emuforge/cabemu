//! ROM sets, from MAME 0.289's `src/mame/suna/suna16.cpp`.

use cab_rom::RomSetDesc;

use super::suna16::DRIVER_ID;
use cab_gaelco::romset;

romset! { BSSOCCER, "bssoccer", None, "Back Street Soccer (KRB-0031 PCB)", "1996", "SunA (Unico license)", DRIVER_ID, [256, 224, 60.0, Horizontal], 4, 3, false, false, {
    "maincpu", 0x200000, 0x00, [
        ["02", 0x80000, 0x32871005, 0x0, SKIP_1]
        ["01", 0x80000, 0xace00db6, 0x1, SKIP_1]
        ["04", 0x80000, 0x25ee404d, 0x100000, SKIP_1]
        ["03", 0x80000, 0x1a131014, 0x100001, SKIP_1]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["11", 0x10000, 0xdf7ae9bc, 0x0, NONE]
    ];
    "pcm1", 0x80000, 0x00, [
        ["13", 0x80000, 0x2b273dca, 0x0, NONE]
    ];
    "pcm2", 0x80000, 0x00, [
        ["12", 0x80000, 0x6b73b87b, 0x0, NONE]
    ];
    "gfx1", 0x300000, 0x00, [
        ["05", 0x80000, 0xa5245bd4, 0x0, SKIP_1]
        ["06", 0x80000, 0xd42ce84b, 0x1, SKIP_1]
        ["07", 0x80000, 0xfdb765c2, 0x100000, SKIP_1]
        ["08", 0x80000, 0x96cd2136, 0x100001, SKIP_1]
        ["09", 0x80000, 0x0e82277f, 0x200000, SKIP_1]
        ["10", 0x80000, 0x1ca94d21, 0x200001, SKIP_1]
    ];
} }

romset! { UBALLOON, "uballoon", None, "Ultra Balloon", "1996", "SunA (Unico license)", DRIVER_ID, [256, 224, 60.0, Horizontal], 2, 2, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["prg2.rom2", 0x80000, 0x72ab80ea, 0x0, SKIP_1]
        ["prg1.rom1", 0x80000, 0x27a04f55, 0x1, SKIP_1]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["audio1.rom7", 0x10000, 0xc771f2b4, 0x0, NONE]
    ];
    "pcm1", 0x20000, 0x00, [
        ["audio2.rom8", 0x20000, 0xc7f75347, 0x0, NONE]
    ];
    "gfx1", 0x200000, 0x00, [
        ["gfx3.rom3", 0x80000, 0xfd2ec297, 0x0, SKIP_1]
        ["gfx4.rom4", 0x80000, 0x718f3150, 0x1, SKIP_1]
        ["gfx5.rom5", 0x80000, 0x6307aa60, 0x100000, SKIP_1]
        ["gfx6.rom6", 0x80000, 0xaf7e057e, 0x100001, SKIP_1]
    ];
} }

romset! { BESTBEST, "bestbest", None, "Best Of Best", "1994", "SunA", DRIVER_ID, [256, 224, 59.1734, Horizontal], 2, 6, false, false, {
    "maincpu", 0x40000, 0x00, [
        ["4.bin", 0x20000, 0x06741994, 0x0, SKIP_1]
        ["2.bin", 0x20000, 0x42843dec, 0x1, SKIP_1]
    ];
    "user1", 0x100000, 0x00, [
        ["3.bin", 0x80000, 0xe2bb8f26, 0x0, SKIP_1]
        ["1.bin", 0x80000, 0xd365e20a, 0x1, SKIP_1]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["5.bin", 0x10000, 0xbb9265e6, 0x0, NONE]
    ];
    "pcm1", 0x10000, 0x00, [
        ["6.bin", 0x10000, 0xdd445f6b, 0x0, NONE]
    ];
    "gfx1", 0x200000, 0x00, [
        ["9.bin", 0x80000, 0xb11994ea, 0x0, SKIP_1]
        ["7.bin", 0x80000, 0x16188b73, 0x1, SKIP_1]
        ["10.bin", 0x80000, 0x37b41ef5, 0x100000, SKIP_1]
        ["8.bin", 0x80000, 0x765ce06b, 0x100001, SKIP_1]
    ];
    "gfx2", 0x400000, 0x00, [
        ["16.bin", 0x80000, 0xdc46cdea, 0x0, SKIP_1]
        ["14.bin", 0x80000, 0xc210fb53, 0x1, SKIP_1]
        ["17.bin", 0x80000, 0xc6fadd57, 0x100000, SKIP_1]
        ["15.bin", 0x80000, 0x3b1166c7, 0x100001, SKIP_1]
        ["13.bin", 0x80000, 0x23283ac4, 0x200000, SKIP_1]
        ["11.bin", 0x80000, 0x323eebc3, 0x200001, SKIP_1]
        ["18.bin", 0x80000, 0x674c4609, 0x300000, SKIP_1]
        ["12.bin", 0x80000, 0xca7c8176, 0x300001, SKIP_1]
    ];
    "proms", 0x200, 0x00, [
        ["82s129.5", 0x100, 0x10bfcebb, 0x0, NONE]
        ["82s129.6", 0x100, 0x10bfcebb, 0x100, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&BSSOCCER, &UBALLOON, &BESTBEST];
