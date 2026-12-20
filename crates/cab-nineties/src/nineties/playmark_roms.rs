//! ROM sets, from MAME 0.289's `src/mame/playmark/playmark.cpp`.

use cab_rom::RomSetDesc;

use super::playmark::DRIVER_ID;
use cab_gaelco::romset;

romset! { HRDTIMES, "hrdtimes", None, "Hard Times (set 1)", "1994", "Playmark", DRIVER_ID, [320, 224, 58.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["31.u67", 0x80000, 0x53eb041b, 0x0, SKIP_1]
        ["32.u66", 0x80000, 0xf2c6b382, 0x1, SKIP_1]
    ];
    "audiopic", 0x1000, 0x00, [
        ["pic16c57.bin", 0x1000, 0xdb307198, 0x0, NONE]
    ];
    "tiles", 0x200000, 0x00, [
        ["33.u36", 0x80000, 0xd1239ce5, 0x0, SKIP_1]
        ["37.u42", 0x80000, 0xaa692005, 0x1, SKIP_1]
        ["34.u39", 0x80000, 0xe4108c59, 0x100000, SKIP_1]
        ["38.u45", 0x80000, 0xff7cacf3, 0x100001, SKIP_1]
    ];
    "sprites", 0x200000, 0x00, [
        ["36.u86", 0x80000, 0xf2fc1ca3, 0x0, SKIP_1]
        ["40.u85", 0x80000, 0x368c15f4, 0x1, SKIP_1]
        ["35.u84", 0x80000, 0x7bde46ec, 0x100000, SKIP_1]
        ["39.u83", 0x80000, 0xa0bae586, 0x100001, SKIP_1]
    ];
    "oki", 0x80000, 0x00, [
        ["30.io13", 0x80000, 0xfa5e50ae, 0x0, NONE]
    ];
} }

romset! { HRDTIMESA, "hrdtimesa", Some("hrdtimes"), "Hard Times (set 2)", "1994", "Playmark", DRIVER_ID, [320, 224, 58.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["u67.bin", 0x80000, 0x3e1334cb, 0x0, SKIP_1]
        ["u66.bin", 0x80000, 0x041ec30a, 0x1, SKIP_1]
    ];
    "audiopic", 0x1000, 0x00, [
        ["pic16c57.bin", 0x1000, 0xdb307198, 0x0, NONE]
    ];
    "tiles", 0x200000, 0x00, [
        ["fh1_playmark_ht", 0x100000, 0x3cca02b0, 0x0, NONE]
        ["fh2_playmark_ht", 0x100000, 0xed699acd, 0x100000, NONE]
    ];
    "sprites", 0x200000, 0x00, [
        ["mh1_playmark_ht", 0x100000, 0x927e5989, 0x0, NONE]
        ["mh2_playmark_ht", 0x100000, 0xe76f001b, 0x100000, NONE]
    ];
    "oki", 0x80000, 0x00, [
        ["io13.bin", 0x80000, 0xfa5e50ae, 0x0, NONE]
    ];
} }

romset! { WBEACHVL, "wbeachvl", None, "World Beach Volley (set 1, PIC16C57 audio CPU)", "1995", "Playmark", DRIVER_ID, [320, 240, 58.0, Horizontal], 4, 3, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["wbv_02.bin", 0x40000, 0xc7cca29e, 0x0, SKIP_1]
        ["wbv_03.bin", 0x40000, 0xdb4e69d5, 0x1, SKIP_1]
    ];
    "audiopic", 0x1009, 0x00, [
        ["pic16c57", 0x1009, 0x35439064, 0x0, NONE]
    ];
    "tiles", 0x600000, 0x00, [
        ["wbv_10.bin", 0x80000, 0x50680f0b, 0x0, NONE]
        ["wbv_04.bin", 0x80000, 0xdf9cbff1, 0x80000, NONE]
        ["wbv_11.bin", 0x80000, 0xe59ad0d1, 0x100000, NONE]
        ["wbv_05.bin", 0x80000, 0x51245c3c, 0x180000, NONE]
        ["wbv_12.bin", 0x80000, 0x36b87d0b, 0x200000, NONE]
        ["wbv_06.bin", 0x80000, 0x9eb808ef, 0x280000, NONE]
        ["wbv_13.bin", 0x80000, 0x7021107b, 0x300000, NONE]
        ["wbv_07.bin", 0x80000, 0x4fff9fe8, 0x380000, NONE]
        ["wbv_14.bin", 0x80000, 0x0595e675, 0x400000, NONE]
        ["wbv_08.bin", 0x80000, 0x07e4b416, 0x480000, NONE]
        ["wbv_15.bin", 0x80000, 0x4e1a82d2, 0x500000, NONE]
        ["wbv_09.bin", 0x20000, 0x894ce354, 0x580000, NONE]
    ];
    "oki", 0x100000, 0x00, [
        ["wbv_01.bin", 0x100000, 0xac33f25f, 0x0, NONE]
    ];
} }

romset! { WBEACHVL2, "wbeachvl2", Some("wbeachvl"), "World Beach Volley (set 2)", "1995", "Playmark", DRIVER_ID, [320, 240, 58.0, Horizontal], 4, 3, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["2.bin", 0x40000, 0x8993487e, 0x0, SKIP_1]
        ["3.bin", 0x40000, 0x15904789, 0x1, SKIP_1]
    ];
    "audiopic", 0x1009, 0x00, [
        ["pic16c57", 0x1009, 0x35439064, 0x0, NONE]
    ];
    "tiles", 0x600000, 0x00, [
        ["wbv_10.bin", 0x80000, 0x50680f0b, 0x0, NONE]
        ["wbv_04.bin", 0x80000, 0xdf9cbff1, 0x80000, NONE]
        ["wbv_11.bin", 0x80000, 0xe59ad0d1, 0x100000, NONE]
        ["wbv_05.bin", 0x80000, 0x51245c3c, 0x180000, NONE]
        ["wbv_12.bin", 0x80000, 0x36b87d0b, 0x200000, NONE]
        ["wbv_06.bin", 0x80000, 0x9eb808ef, 0x280000, NONE]
        ["wbv_13.bin", 0x80000, 0x7021107b, 0x300000, NONE]
        ["wbv_07.bin", 0x80000, 0x4fff9fe8, 0x380000, NONE]
        ["wbv_14.bin", 0x80000, 0x0595e675, 0x400000, NONE]
        ["wbv_08.bin", 0x80000, 0x07e4b416, 0x480000, NONE]
        ["wbv_15.bin", 0x80000, 0x4e1a82d2, 0x500000, NONE]
        ["wbv_09.bin", 0x20000, 0x894ce354, 0x580000, NONE]
    ];
    "oki", 0x100000, 0x00, [
        ["wbv_01.bin", 0x100000, 0xac33f25f, 0x0, NONE]
    ];
} }

romset! { WBEACHVL3, "wbeachvl3", Some("wbeachvl"), "World Beach Volley (set 3)", "1995", "Playmark", DRIVER_ID, [320, 240, 58.0, Horizontal], 4, 3, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["2.u16", 0x40000, 0xf0f4c282, 0x0, SKIP_1]
        ["3.u15", 0x40000, 0x99775c21, 0x1, SKIP_1]
    ];
    "audiopic", 0x1009, 0x00, [
        ["pic16c57", 0x1009, 0x35439064, 0x0, NONE]
    ];
    "tiles", 0x600000, 0x00, [
        ["wbv_10.bin", 0x80000, 0x50680f0b, 0x0, NONE]
        ["wbv_04.bin", 0x80000, 0xdf9cbff1, 0x80000, NONE]
        ["wbv_11.bin", 0x80000, 0xe59ad0d1, 0x100000, NONE]
        ["wbv_05.bin", 0x80000, 0x51245c3c, 0x180000, NONE]
        ["wbv_12.bin", 0x80000, 0x36b87d0b, 0x200000, NONE]
        ["wbv_06.bin", 0x80000, 0x9eb808ef, 0x280000, NONE]
        ["wbv_13.bin", 0x80000, 0x7021107b, 0x300000, NONE]
        ["wbv_07.bin", 0x80000, 0x4fff9fe8, 0x380000, NONE]
        ["wbv_14.bin", 0x80000, 0x0595e675, 0x400000, NONE]
        ["wbv_08.bin", 0x80000, 0x07e4b416, 0x480000, NONE]
        ["wbv_15.bin", 0x80000, 0x4e1a82d2, 0x500000, NONE]
        ["wbv_09.bin", 0x20000, 0x894ce354, 0x580000, NONE]
    ];
    "oki", 0x100000, 0x00, [
        ["wbv_01.bin", 0x100000, 0xac33f25f, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&HRDTIMES, &HRDTIMESA, &WBEACHVL, &WBEACHVL2, &WBEACHVL3];
