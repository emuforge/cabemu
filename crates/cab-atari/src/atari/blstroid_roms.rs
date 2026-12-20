//! Blasteroids' ROM sets, from MAME 0.289's `atari/blstroid.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static BLSTROID: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x40000,
        0x00,
        &[
            rom("136057-4123.6c", 0x10000, 0xd14badc4, 0x0, RomFlags::SKIP_1),
            rom("136057-4121.6b", 0x10000, 0xae3e93e8, 0x1, RomFlags::SKIP_1),
            rom("136057-4124.4c", 0x10000, 0xfd2365df, 0x20000, RomFlags::SKIP_1),
            rom("136057-4122.4b", 0x10000, 0xc364706e, 0x20001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "jsa:cpu",
        0x10000,
        0x00,
        &[rom("136057-1135.2k", 0x10000, 0xbaa8b5fe, 0x0, RomFlags::NONE)],
    ),
    region(
        "tiles",
        0x40000,
        0x00,
        &[
            rom("136057-1101.1l", 0x10000, 0x3c2daa5b, 0x0, RomFlags::NONE),
            rom("136057-1102.1m", 0x10000, 0xf84f0b97, 0x10000, RomFlags::NONE),
            rom("136057-1103.3l", 0x10000, 0xae5274f0, 0x20000, RomFlags::NONE),
            rom("136057-1104.3m", 0x10000, 0x4bb72060, 0x30000, RomFlags::NONE),
        ],
    ),
    region(
        "sprites",
        0x100000,
        0x00,
        &[
            rom("136057-1105.5m", 0x10000, 0x50e0823f, 0x0, RomFlags::NONE),
            rom("136057-1107.67m", 0x10000, 0x729de7a9, 0x10000, RomFlags::NONE),
            rom("136057-1109.8m", 0x10000, 0x090e42ab, 0x20000, RomFlags::NONE),
            rom("136057-1111.10m", 0x10000, 0x1ff79e67, 0x30000, RomFlags::NONE),
            rom("136057-1113.11m", 0x10000, 0x4be1d504, 0x40000, RomFlags::NONE),
            rom("136057-1115.13m", 0x10000, 0xe4409310, 0x50000, RomFlags::NONE),
            rom("136057-1117.14m", 0x10000, 0x7aaca15e, 0x60000, RomFlags::NONE),
            rom("136057-1119.16m", 0x10000, 0x33690379, 0x70000, RomFlags::NONE),
            rom("136057-1106.5n", 0x10000, 0x2720ee71, 0x80000, RomFlags::NONE),
            rom("136057-1108.67n", 0x10000, 0x2faecd15, 0x90000, RomFlags::NONE),
            rom("136057-1110.8n", 0x10000, 0xa15e79e1, 0xA0000, RomFlags::NONE),
            rom("136057-1112.10n", 0x10000, 0x4d5fc284, 0xB0000, RomFlags::NONE),
            rom("136057-1114.11n", 0x10000, 0xa70fc6e6, 0xC0000, RomFlags::NONE),
            rom("136057-1116.13n", 0x10000, 0xf423b4f8, 0xD0000, RomFlags::NONE),
            rom("136057-1118.14n", 0x10000, 0x56fa3d16, 0xE0000, RomFlags::NONE),
            rom("136057-1120.16n", 0x10000, 0xf257f738, 0xF0000, RomFlags::NONE),
        ],
    ),
];
