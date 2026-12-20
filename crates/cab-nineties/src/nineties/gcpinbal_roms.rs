//! ROM sets, from MAME 0.289's `src/mame/excellent/gcpinbal.cpp`.

use cab_rom::RomSetDesc;

use super::gcpinbal::DRIVER_ID;
use cab_gaelco::romset;

romset! { GCPINBAL, "gcpinbal", None, "Grand Cross (v1.02F)", "1994", "Excellent System", DRIVER_ID, [320, 224, 60.0, Rotate270], 1, 6, false, false, {
    "maincpu", 0x200000, 0x00, [
        ["2_excellent.u43", 0x80000, 0xd174bd7f, 0x0, SWAP_16]
        ["3_excellent.u45", 0x80000, 0x0511ad56, 0x100000, SWAP_16]
        ["4_excellent.u46", 0x80000, 0xe0f3a1b4, 0x180000, SWAP_16]
    ];
    "bg0", 0x200000, 0x00, [
        ["u1", 0x100000, 0xafa459bb, 0x0, SWAP_16]
        ["u6", 0x100000, 0xc3f024e5, 0x100000, SWAP_16]
    ];
    "fg0", 0x20000, 0x00, [
        ["1_excellent.u10", 0x20000, 0x79321550, 0x0, SWAP_16]
    ];
    "spritegen", 0x200000, 0x00, [
        ["u13", 0x200000, 0x62f3952f, 0x0, SWAP_16]
    ];
    "oki", 0x80000, 0x00, [
        ["u55", 0x80000, 0xb3063351, 0x0, NONE]
    ];
    "essnd", 0x200000, 0x00, [
        ["u56", 0x200000, 0x092b2c0f, 0x0, NONE]
    ];
} }

romset! { PWRFLIP, "pwrflip", None, "Power Flipper Pinball Shooting (v1.33)", "1994", "Excellent System", DRIVER_ID, [320, 224, 60.0, Rotate270], 1, 6, false, false, {
    "maincpu", 0x200000, 0x00, [
        ["p.f_1.33.u43", 0x80000, 0xd760c987, 0x0, SWAP_16]
        ["p.f.u45", 0x80000, 0x6ad1a457, 0x100000, SWAP_16]
        ["p.f.u46", 0x80000, 0xe0f3a1b4, 0x180000, SWAP_16]
    ];
    "bg0", 0x200000, 0x00, [
        ["u1", 0x100000, 0xafa459bb, 0x0, SWAP_16]
        ["u6", 0x100000, 0xc3f024e5, 0x100000, SWAP_16]
    ];
    "fg0", 0x20000, 0x00, [
        ["p.f.u10", 0x20000, 0x50e34549, 0x0, SWAP_16]
    ];
    "spritegen", 0x200000, 0x00, [
        ["u13", 0x200000, 0x62f3952f, 0x0, SWAP_16]
    ];
    "oki", 0x80000, 0x00, [
        ["u55", 0x80000, 0xb3063351, 0x0, NONE]
    ];
    "essnd", 0x200000, 0x00, [
        ["u56", 0x200000, 0x092b2c0f, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&GCPINBAL, &PWRFLIP];
