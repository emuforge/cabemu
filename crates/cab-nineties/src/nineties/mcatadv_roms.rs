//! ROM sets, from MAME 0.289's `src/mame/misc/mcatadv.cpp`.

use cab_rom::RomSetDesc;

use super::mcatadv::DRIVER_ID;
use cab_gaelco::romset;

romset! { MCATADV, "mcatadv", None, "Magical Cat Adventure", "1993", "Wintechno", DRIVER_ID, [320, 224, 60.0, Horizontal], 2, 2, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["mca-u30e", 0x80000, 0xc62fbb65, 0x0, SKIP_1]
        ["mca-u29e", 0x80000, 0xcf21227c, 0x1, SKIP_1]
    ];
    "soundcpu", 0x20000, 0x00, [
        ["u9.bin", 0x20000, 0xfda05171, 0x0, NONE]
    ];
    "sprdata", 0x800000, 0xff, [
        ["mca-u82.bin", 0x100000, 0x5f01d746, 0x0, SKIP_1]
        ["mca-u83.bin", 0x100000, 0x4e1be5a6, 0x1, SKIP_1]
        ["mca-u84.bin", 0x80000, 0xdf202790, 0x200000, SKIP_1]
        ["mca-u85.bin", 0x80000, 0xa85771d2, 0x200001, SKIP_1]
        ["mca-u86e", 0x80000, 0x017bf1da, 0x400000, SKIP_1]
        ["mca-u87e", 0x80000, 0xbc9dc9b9, 0x400001, SKIP_1]
    ];
    "bg0", 0x80000, 0x00, [
        ["mca-u58.bin", 0x80000, 0x3a8186e2, 0x0, NONE]
    ];
    "bg1", 0x280000, 0x00, [
        ["mca-u60.bin", 0x100000, 0xc8942614, 0x0, NONE]
        ["mca-u61.bin", 0x100000, 0x51af66c9, 0x100000, NONE]
        ["mca-u100", 0x80000, 0xb273f1b0, 0x200000, NONE]
    ];
    "ymsnd:adpcma", 0x80000, 0x00, [
        ["mca-u53.bin", 0x80000, 0x64c76e05, 0x0, NONE]
    ];
} }

romset! { NOST, "nost", None, "Nostradamus", "1993", "Face", DRIVER_ID, [320, 224, 60.0, Rotate270], 2, 1, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["nos-pe-u.bin", 0x80000, 0x4b080149, 0x0, SKIP_1]
        ["nos-po-u.bin", 0x80000, 0x9e3cd6d9, 0x1, SKIP_1]
    ];
    "soundcpu", 0x40000, 0x00, [
        ["nos-ps.u9", 0x40000, 0x832551e9, 0x0, NONE]
    ];
    "sprdata", 0x800000, 0xff, [
        ["nos-se-0.u82", 0x100000, 0x9d99108d, 0x0, SKIP_1]
        ["nos-so-0.u83", 0x100000, 0x7df0fc7e, 0x1, SKIP_1]
        ["nos-se-1.u84", 0x100000, 0xaad07607, 0x200000, SKIP_1]
        ["nos-so-1.u85", 0x100000, 0x83d0012c, 0x200001, SKIP_1]
        ["nos-se-2.u86", 0x80000, 0xd99e6005, 0x400000, SKIP_1]
        ["nos-so-2.u87", 0x80000, 0xf60e8ef3, 0x400001, SKIP_1]
    ];
    "bg0", 0x180000, 0x00, [
        ["nos-b0-0.u58", 0x100000, 0x0214b0f2, 0x0, NONE]
        ["nos-b0-1.u59", 0x80000, 0x3f8b6b34, 0x100000, NONE]
    ];
    "bg1", 0x180000, 0x00, [
        ["nos-b1-0.u60", 0x100000, 0xba6fd0c7, 0x0, NONE]
        ["nos-b1-1.u61", 0x80000, 0xdabd8009, 0x100000, NONE]
    ];
    "ymsnd:adpcma", 0x100000, 0x00, [
        ["nossn-00.u53", 0x100000, 0x3bd1bcbc, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&MCATADV, &NOST];
