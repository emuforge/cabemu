//! ROM sets, from MAME 0.289's `src/mame/gaelco/blmbycar.cpp`.

use cab_rom::RomSetDesc;

use super::abm::DRIVER_ID;
use super::common::romset;

romset! { BLMBYCAR, "blmbycar", None, "Blomby Car (Version 1P0)", "1994", "ABM & Gecas", DRIVER_ID, [384, 256, 60.0, Horizontal], 2, 1, false, true, {
    "maincpu", 0x100000, 0x00, [
        ["bcrom4.bin", 0x80000, 0x06d490ba, 0x0, SKIP_1]
        ["bcrom6.bin", 0x80000, 0x33aca664, 0x1, SKIP_1]
    ];
    "sprites", 0x200000, 0x00, [
        ["bc_rom7", 0x80000, 0xe55ca79b, 0x0, NONE]
        ["bc_rom8", 0x80000, 0xcdf38c96, 0x80000, NONE]
        ["bc_rom9", 0x80000, 0x0337ab3d, 0x100000, NONE]
        ["bc_rom10", 0x80000, 0x5458917e, 0x180000, NONE]
    ];
    "oki", 0x100000, 0x00, [
        ["bc_rom1", 0x80000, 0xac6f8ba1, 0x0, NONE]
        ["bc_rom2", 0x80000, 0xa4bc31bf, 0x80000, NONE]
    ];
} }

romset! { BLMBYCARU, "blmbycaru", Some("blmbycar"), "Blomby Car (Version 1P0, not encrypted)", "1994", "ABM & Gecas", DRIVER_ID, [384, 256, 60.0, Horizontal], 2, 1, false, true, {
    "maincpu", 0x100000, 0x00, [
        ["bc_rom4", 0x80000, 0x76f054a2, 0x0, SKIP_1]
        ["bc_rom6", 0x80000, 0x2570b4c5, 0x1, SKIP_1]
    ];
    "sprites", 0x200000, 0x00, [
        ["bc_rom7", 0x80000, 0xe55ca79b, 0x0, NONE]
        ["bc_rom8", 0x80000, 0xcdf38c96, 0x80000, NONE]
        ["bc_rom9", 0x80000, 0x0337ab3d, 0x100000, NONE]
        ["bc_rom10", 0x80000, 0x5458917e, 0x180000, NONE]
    ];
    "oki", 0x100000, 0x00, [
        ["bc_rom1", 0x80000, 0xac6f8ba1, 0x0, NONE]
        ["bc_rom2", 0x80000, 0xa4bc31bf, 0x80000, NONE]
    ];
} }

romset! { WATRBALL, "watrball", None, "Water Balls", "1996", "ABM", DRIVER_ID, [384, 240, 60.0, Horizontal], 2, 2, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["rom4.bin", 0x20000, 0xbfbfa720, 0x0, SKIP_1]
        ["rom6.bin", 0x20000, 0xacff9b01, 0x1, SKIP_1]
    ];
    "sprites", 0x200000, 0x00, [
        ["rom7.bin", 0x80000, 0xe7e5c311, 0x0, NONE]
        ["rom8.bin", 0x80000, 0xfd27ce6e, 0x80000, NONE]
        ["rom9.bin", 0x80000, 0x122cc0ad, 0x100000, NONE]
        ["rom10.bin", 0x80000, 0x22a2a706, 0x180000, NONE]
    ];
    "oki", 0x100000, 0x00, [
        ["rom1.bin", 0x80000, 0x7f88dee7, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&BLMBYCAR, &BLMBYCARU, &WATRBALL];
