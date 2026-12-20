//! Cyberball's ROM sets, from MAME 0.289's `atari/cyberbal.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static CYBERBAL2P: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x80000,
        0x00,
        &[
            rom("136071-4019.10c", 0x10000, 0x20c6b09c, 0x0, RomFlags::SKIP_1),
            rom("136071-4020.10d", 0x10000, 0xeaa6c524, 0x1, RomFlags::SKIP_1),
            rom("136071-4021.21c", 0x10000, 0x89ffa885, 0x20000, RomFlags::SKIP_1),
            rom("136071-4022.21d", 0x10000, 0x35da3402, 0x20001, RomFlags::SKIP_1),
            rom("136071-2023.15c", 0x10000, 0xe541b08f, 0x40000, RomFlags::SKIP_1),
            rom("136071-2024.15d", 0x10000, 0x5a77ee95, 0x40001, RomFlags::SKIP_1),
            rom("136071-1025.27c", 0x10000, 0x95ff68c6, 0x60000, RomFlags::SKIP_1),
            rom("136071-1026.27d", 0x10000, 0xf61c4898, 0x60001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "jsa:cpu",
        0x10000,
        0x00,
        &[rom("136071-1042.1b", 0x10000, 0xe63cf125, 0x0, RomFlags::NONE)],
    ),
    region(
        "sprites",
        0x140000,
        0x00,
        &[
            rom("136071-1001.55l", 0x20000, 0x586ba107, 0x0, RomFlags::NONE),
            rom("136071-1005.43l", 0x20000, 0xa53e6248, 0x20000, RomFlags::NONE),
            rom("136071-1032.18a", 0x10000, 0x131f52a0, 0x40000, RomFlags::NONE),
            rom("136071-1002.55n", 0x20000, 0x0f71f86c, 0x50000, RomFlags::NONE),
            rom("136071-1006.43n", 0x20000, 0xdf0ab373, 0x70000, RomFlags::NONE),
            rom("136071-1033.13a", 0x10000, 0xb6270943, 0x90000, RomFlags::NONE),
            rom("136071-1003.90l", 0x20000, 0x1cf373a2, 0xA0000, RomFlags::NONE),
            rom("136071-1007.78l", 0x20000, 0xf2ffab24, 0xC0000, RomFlags::NONE),
            rom("136071-1034.18c", 0x10000, 0x6514f0bd, 0xE0000, RomFlags::NONE),
            rom("136071-1004.90n", 0x20000, 0x537f6de3, 0xF0000, RomFlags::NONE),
            rom("136071-1008.78n", 0x20000, 0x78525bbb, 0x110000, RomFlags::NONE),
            rom("136071-1035.13c", 0x10000, 0x1be3e5c8, 0x130000, RomFlags::NONE),
        ],
    ),
    region(
        "tiles",
        0x40000,
        0x00,
        &[
            rom("136071-1013.10k", 0x10000, 0xcdf6e3d6, 0x0, RomFlags::NONE),
            rom("136071-1014.16f", 0x10000, 0xec2fef3e, 0x10000, RomFlags::NONE),
            rom("136071-1015.16k", 0x10000, 0xe866848f, 0x20000, RomFlags::NONE),
            rom("136071-1016.10f", 0x10000, 0x9b9a393c, 0x30000, RomFlags::NONE),
        ],
    ),
    region(
        "chars",
        0x20000,
        0x00,
        &[
            rom("136071-1017.32n", 0x10000, 0xa4c116f9, 0x0, RomFlags::NONE),
            rom("136071-1018.32l", 0x10000, 0xe25d7847, 0x10000, RomFlags::NONE),
        ],
    ),
    region(
        "jsa:oki1",
        0x40000,
        0x00,
        &[
            rom("136071-1043.7k", 0x10000, 0x94f24575, 0x0, RomFlags::NONE),
            rom("136071-1044.7j", 0x10000, 0x87208e1e, 0x10000, RomFlags::NONE),
            rom("136071-1045.7e", 0x10000, 0xf82558b9, 0x20000, RomFlags::NONE),
            rom("136071-1046.7d", 0x10000, 0xd96437ad, 0x30000, RomFlags::NONE),
        ],
    ),
    region(
        "eeprom",
        0x800,
        0x00,
        &[rom("cyberbal2p-eeprom.bin", 0x800, 0x3753f0e2, 0x0, RomFlags::NONE)],
    ),
];
