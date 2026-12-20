//! ROM sets, from MAME 0.289's `src/mame/playmark/sslam.cpp`.

use cab_rom::RomSetDesc;

use super::sslam::DRIVER_ID;
use cab_gaelco::romset;

romset! { SSLAM, "sslam", None, "Super Slam (set 1)", "1993", "Playmark", DRIVER_ID, [304, 240, 58.0, Horizontal], 4, 3, false, false, {
    "maincpu", 0x1000000, 0x00, [
        ["2.u67", 0x80000, 0x1ce52917, 0x0, SKIP_1]
        ["1.u56", 0x80000, 0x59bec8ae, 0x1, SKIP_1]
    ];
    "gfx1", 0x200000, 0x00, [
        ["7.u45", 0x80000, 0x64ecdde9, 0x0, NONE]
        ["6.u39", 0x80000, 0x6928065c, 0x80000, NONE]
        ["5.u42", 0x80000, 0x8d18bdc6, 0x100000, NONE]
        ["4.u36", 0x80000, 0x8e15fb9d, 0x180000, NONE]
    ];
    "gfx2", 0x200000, 0x00, [
        ["8.u83", 0x80000, 0x19bb89dd, 0x0, NONE]
        ["9.u84", 0x80000, 0xd50d86c7, 0x80000, NONE]
        ["10.u85", 0x80000, 0x681b8ac8, 0x100000, NONE]
        ["11.u86", 0x80000, 0xe41f89e3, 0x180000, NONE]
    ];
    "oki", 0xc0000, 0x00, [
        ["3.u13", 0x80000, 0xd0a9245f, 0x0, NONE]
    ];
} }

romset! { SSLAMA, "sslama", Some("sslam"), "Super Slam (set 2)", "1993", "Playmark", DRIVER_ID, [304, 240, 58.0, Horizontal], 4, 3, false, false, {
    "maincpu", 0x1000000, 0x00, [
        ["2.u67", 0x80000, 0x1ce52917, 0x0, SKIP_1]
        ["it_22.bin", 0x80000, 0x51c56828, 0x1, SKIP_1]
    ];
    "gfx1", 0x200000, 0x00, [
        ["7.u45", 0x80000, 0x64ecdde9, 0x0, NONE]
        ["6.u39", 0x80000, 0x6928065c, 0x80000, NONE]
        ["5.u42", 0x80000, 0x8d18bdc6, 0x100000, NONE]
        ["4.u36", 0x80000, 0x8e15fb9d, 0x180000, NONE]
    ];
    "gfx2", 0x200000, 0x00, [
        ["8.u83", 0x80000, 0x19bb89dd, 0x0, NONE]
        ["9.u84", 0x80000, 0xd50d86c7, 0x80000, NONE]
        ["10.u85", 0x80000, 0x681b8ac8, 0x100000, NONE]
        ["11.u86", 0x80000, 0xe41f89e3, 0x180000, NONE]
    ];
    "oki", 0xc0000, 0x00, [
        ["3.u13", 0x80000, 0xd0a9245f, 0x0, NONE]
    ];
} }

romset! { SSLAMB, "sslamb", Some("sslam"), "Super Slam (set 3)", "1993", "Playmark", DRIVER_ID, [304, 240, 58.0, Horizontal], 4, 3, false, false, {
    "maincpu", 0x1000000, 0x00, [
        ["21.u67", 0x80000, 0xa7c57d58, 0x0, SKIP_1]
        ["22.u68", 0x80000, 0x782ecd53, 0x1, SKIP_1]
    ];
    "gfx1", 0x200000, 0x00, [
        ["7.u45", 0x80000, 0x64ecdde9, 0x0, NONE]
        ["6.u39", 0x80000, 0x6928065c, 0x80000, NONE]
        ["5.u42", 0x80000, 0x8d18bdc6, 0x100000, NONE]
        ["4.u36", 0x80000, 0x8e15fb9d, 0x180000, NONE]
    ];
    "gfx2", 0x200000, 0x00, [
        ["8.u83", 0x80000, 0x19bb89dd, 0x0, NONE]
        ["9.u84", 0x80000, 0xd50d86c7, 0x80000, NONE]
        ["10.u85", 0x80000, 0x681b8ac8, 0x100000, NONE]
        ["11.u86", 0x80000, 0xe41f89e3, 0x180000, NONE]
    ];
    "oki", 0xc0000, 0x00, [
        ["3.u13", 0x80000, 0xd0a9245f, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SSLAM, &SSLAMA, &SSLAMB];
