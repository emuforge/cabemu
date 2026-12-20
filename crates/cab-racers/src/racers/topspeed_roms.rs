//! ROM sets, from MAME 0.289's `src/mame/taito/topspeed.cpp`.

use cab_rom::RomSetDesc;

use super::roms::romset;
use super::topspeed::DRIVER_ID;

romset! { TOPSPEED, "topspeed", None, "Top Speed (World, rev 1)", "1987", "Taito", DRIVER_ID, [320, 240, 60.0532, Horizontal], 1, 2, false, true, {
    "maincpu", 0x100000, 0x00, [
        ["b14-67-1.9", 0x10000, 0x23f17616, 0x0, SKIP_1]
        ["b14-68-1.11", 0x10000, 0x835659d9, 0x1, SKIP_1]
        ["b14-54.24", 0x20000, 0x172924d5, 0x80000, SKIP_1]
        ["b14-52.26", 0x20000, 0xe1b5b2a1, 0x80001, SKIP_1]
        ["b14-55.23", 0x20000, 0xa1f15499, 0xc0000, SKIP_1]
        ["b14-53.25", 0x20000, 0x04a04f5f, 0xc0001, SKIP_1]
    ];
    "subcpu", 0x20000, 0x00, [
        ["b14-69.80", 0x10000, 0xd652e300, 0x0, SKIP_1]
        ["b14-70.81", 0x10000, 0xb720592b, 0x1, SKIP_1]
    ];
    "audiocpu", 0x14000, 0x00, [
        ["b14-25.67", 0x10000, 0x9eab28ef, 0x0, NONE]
    ];
    "motorcpu", 0x8000, 0x00, [
        ["27c256.ic17", 0x8000, 0xe52dfee1, 0x0, NONE]
    ];
    "pc080sn", 0x40000, 0x00, [
        ["b14-06.52", 0x20000, 0xb4e2536e, 0x0, SKIP_1]
        ["b14-07.54", 0x20000, 0xc6025fff, 0x1, SKIP_1]
    ];
    "sprites", 0x200000, 0x00, [
        ["b14-48.16", 0x20000, 0x30c7f265, 0x1c0000, NONE]
        ["b14-49.12", 0x20000, 0x32ba4265, 0x1e0000, NONE]
        ["b14-50.8", 0x20000, 0xec1ef311, 0x180000, NONE]
        ["b14-51.4", 0x20000, 0x35041c5f, 0x1a0000, NONE]
        ["b14-44.15", 0x20000, 0x9f6c030e, 0x140000, NONE]
        ["b14-45.11", 0x20000, 0x63e4ce03, 0x160000, NONE]
        ["b14-46.7", 0x20000, 0xd489adf2, 0x100000, NONE]
        ["b14-47.3", 0x20000, 0xb3a1f75b, 0x120000, NONE]
        ["b14-40.14", 0x20000, 0xfa2a3cb3, 0xc0000, NONE]
        ["b14-41.10", 0x20000, 0x09455a14, 0xe0000, NONE]
        ["b14-42.6", 0x20000, 0xab51f53c, 0x80000, NONE]
        ["b14-43.2", 0x20000, 0x1e6d2b38, 0xa0000, NONE]
        ["b14-36.13", 0x20000, 0x20a7c1b8, 0x40000, NONE]
        ["b14-37.9", 0x20000, 0x801b703b, 0x60000, NONE]
        ["b14-38.5", 0x20000, 0xde0c213e, 0x0, NONE]
        ["b14-39.1", 0x20000, 0x798c28c5, 0x20000, NONE]
    ];
    "user1", 0x10000, 0x00, [
        ["b14-30.88", 0x10000, 0xdccb0c7f, 0x0, NONE]
    ];
    "user2", 0x2000, 0x00, [
        ["b14-31.90", 0x2000, 0x5c6b013d, 0x0, NONE]
    ];
    "adpcm_0", 0x10000, 0x00, [
        ["b14-28.103", 0x10000, 0xdf11d0ae, 0x0, NONE]
    ];
    "adpcm_1", 0x10000, 0x00, [
        ["b14-29.109", 0x10000, 0x7ad983e7, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&TOPSPEED];
