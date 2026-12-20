//! ROM sets, from MAME 0.289's `src/mame/gaelco/gaelco.cpp`.

use cab_rom::RomSetDesc;

use super::common::romset;
use super::type1::DRIVER_ID;

romset! { BIGKARNK, "bigkarnk", None, "Big Karnak (ver. 1.0, checksum 1e38c94)", "1991", "Gaelco", DRIVER_ID, [320, 240, 58.74, Horizontal], 2, 2, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["d16", 0x40000, 0x44fb9c73, 0x0, SKIP_1]
        ["d19", 0x40000, 0xff79dfdd, 0x1, SKIP_1]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["d5", 0x10000, 0x3b73b9c5, 0x0, NONE]
    ];
    "gfx", 0x200000, 0x00, [
        ["h5", 0x80000, 0x20e239ff, 0x0, NONE]
        ["h10", 0x80000, 0xab442855, 0x80000, NONE]
        ["h8", 0x80000, 0x83dce5a3, 0x100000, NONE]
        ["h6", 0x80000, 0x24e84b24, 0x180000, NONE]
    ];
    "oki", 0x40000, 0x00, [
        ["d1", 0x40000, 0x26444ad1, 0x0, NONE]
    ];
} }

romset! { SQUASH, "squash", None, "Squash (World, ver. 1.0, checksum 015aef61)", "1992", "Gaelco", DRIVER_ID, [320, 240, 57.42, Horizontal], 2, 2, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["squash.d18", 0x20000, 0xce7aae96, 0x0, SKIP_1]
        ["squash.d16", 0x20000, 0x8ffaedd7, 0x1, SKIP_1]
    ];
    "gfx", 0x200000, 0x00, [
        ["squash.c09", 0x80000, 0x0bb91c69, 0x180000, NONE]
        ["squash.c10", 0x80000, 0x892a035c, 0x100000, NONE]
        ["squash.c11", 0x80000, 0x9e19694d, 0x80000, NONE]
        ["squash.c12", 0x80000, 0x5c440645, 0x0, NONE]
    ];
    "oki", 0x80000, 0x00, [
        ["squash.d01", 0x80000, 0xa1b9651b, 0x0, NONE]
    ];
} }

romset! { THOOP, "thoop", None, "Thunder Hoop (ver. 1, checksum 02a09f7d)", "1992", "Gaelco", DRIVER_ID, [320, 240, 57.42, Horizontal], 2, 2, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["th18dea1.040", 0x80000, 0x59bad625, 0x0, SKIP_1]
        ["th161eb4.020", 0x40000, 0x6add61ed, 0x1, SKIP_1]
    ];
    "gfx", 0x400000, 0x00, [
        ["c09", 0x100000, 0x06f0edbf, 0x300000, NONE]
        ["c10", 0x100000, 0x2d227085, 0x200000, NONE]
        ["c11", 0x100000, 0x7403ef7e, 0x100000, NONE]
        ["c12", 0x100000, 0x29a5ca36, 0x0, NONE]
    ];
    "oki", 0x100000, 0x00, [
        ["sound", 0x100000, 0x99f80961, 0x0, NONE]
    ];
} }

romset! { BIOMTOY, "biomtoy", None, "Biomechanical Toy (ver. 1.0.1885, checksum 69f5e032)", "1995", "Gaelco / Zeus", DRIVER_ID, [320, 240, 57.42, Horizontal], 2, 2, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["18.d18", 0x80000, 0x4569ce64, 0x0, SKIP_1]
        ["16.d16", 0x80000, 0x739449bd, 0x1, SKIP_1]
    ];
    "gfx", 0x400000, 0x00, [
        ["h6", 0x80000, 0x9416a729, 0x80000, NONE]
        ["j6", 0x80000, 0xe923728b, 0x0, NONE]
        ["h7", 0x80000, 0x9c984d7b, 0x180000, NONE]
        ["j7", 0x80000, 0x0e18fac2, 0x100000, NONE]
        ["h9", 0x80000, 0x8c1f6718, 0x280000, NONE]
        ["j9", 0x80000, 0x1c93f050, 0x200000, NONE]
        ["h10", 0x80000, 0xaca1702b, 0x380000, NONE]
        ["j10", 0x80000, 0x8e3e96cc, 0x300000, NONE]
    ];
    "oki", 0x100000, 0x00, [
        ["c1", 0x80000, 0x0f02de7e, 0x0, NONE]
        ["c3", 0x80000, 0x914e4bbc, 0x80000, NONE]
    ];
} }

romset! { MANIACSP, "maniacsp", None, "Maniac Square (ver 1.0, checksum b602, prototype)", "1992", "Gaelco", DRIVER_ID, [320, 240, 57.42, Horizontal], 2, 2, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["d18", 0x20000, 0x740ecab2, 0x0, SKIP_1]
        ["d16", 0x20000, 0xc6c42729, 0x1, SKIP_1]
    ];
    "gfx", 0x200000, 0x00, [
        ["f3", 0x40000, 0xe7f6582b, 0x0, NONE]
        ["f2", 0x40000, 0xca43a5ae, 0x80000, NONE]
        ["f1", 0x40000, 0xfca112e8, 0x100000, NONE]
        ["f0", 0x40000, 0x6e829ee8, 0x180000, NONE]
    ];
    "oki", 0x80000, 0x00, [
        ["c1", 0x80000, 0x2557f2d6, 0x0, NONE]
    ];
} }

romset! { LASTKM, "lastkm", None, "Last KM (ver 1.0.0275, checksum 13bff751, prototype)", "1995", "Gaelco / Zeus", DRIVER_ID, [320, 240, 57.42, Horizontal], 1, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["prog-bici-e-8.11.95.d18", 0x80000, 0x1fc5fba0, 0x0, SKIP_1]
        ["prog-bici-o-8.11.95.d16", 0x80000, 0xb93e57e3, 0x1, SKIP_1]
    ];
    "gfx", 0x200000, 0x00, [
        ["bici-f3.h6", 0x80000, 0x0bf9f213, 0x0, NONE]
        ["bici-f2.h7", 0x80000, 0xc48d5376, 0x80000, NONE]
        ["bici-f1.h9", 0x80000, 0xe7958070, 0x100000, NONE]
        ["bici-f0.h10", 0x80000, 0x73d4b29f, 0x180000, NONE]
    ];
    "oki", 0x80000, 0x00, [
        ["sonido-bici-0-8.11.95.c1", 0x80000, 0x7380c963, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&BIGKARNK, &SQUASH, &THOOP, &BIOMTOY, &MANIACSP, &LASTKM];
