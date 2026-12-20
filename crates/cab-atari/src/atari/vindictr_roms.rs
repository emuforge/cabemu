//! Vindicators' ROM sets, from MAME 0.289's `atari/vindictr.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static VINDICTR: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x60000,
        0x00,
        &[
            rom("136059-5117.d1", 0x10000, 0x2e5135e4, 0x0, RomFlags::SKIP_1),
            rom("136059-5118.d3", 0x10000, 0xe357fa79, 0x1, RomFlags::SKIP_1),
            rom("136059-5119.f1", 0x10000, 0x0deb7330, 0x20000, RomFlags::SKIP_1),
            rom("136059-5120.f3", 0x10000, 0xa6ae4753, 0x20001, RomFlags::SKIP_1),
            rom("136059-5121.k1", 0x10000, 0x96b150c5, 0x40000, RomFlags::SKIP_1),
            rom("136059-5122.k3", 0x10000, 0x6415d312, 0x40001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "jsa:cpu",
        0x10000,
        0x00,
        &[rom("136059-1124.2k", 0x10000, 0xd2212c0a, 0x0, RomFlags::NONE)],
    ),
    region(
        "sprites_pf",
        0x100000,
        0x00,
        &[
            rom("136059-1104.12p", 0x20000, 0x062f8e52, 0x0, RomFlags::NONE),
            rom("136059-1116.19p", 0x10000, 0x0e4366fa, 0x20000, RomFlags::NONE),
            rom("136059-1103.8p", 0x20000, 0x09123b57, 0x40000, RomFlags::NONE),
            rom("136059-1115.2p", 0x10000, 0x6b757bca, 0x60000, RomFlags::NONE),
            rom("136059-1102.12r", 0x20000, 0xa5268c4f, 0x80000, RomFlags::NONE),
            rom("136059-1114.19r", 0x10000, 0x609f619e, 0xA0000, RomFlags::NONE),
            rom("136059-1101.8r", 0x20000, 0x2d07fdaa, 0xC0000, RomFlags::NONE),
            rom("136059-1113.2r", 0x10000, 0x0a2aba63, 0xE0000, RomFlags::NONE),
        ],
    ),
    region(
        "chars",
        0x4000,
        0x00,
        &[rom("136059-1123.16n", 0x4000, 0xf99b631a, 0x0, RomFlags::NONE)],
    ),
    region(
        "plds",
        0x800,
        0x00,
        &[
            rom("pal16l8a-136059-1150.c3", 0x104, 0x09d02b00, 0x0, RomFlags::OPTIONAL),
            rom("pal16l8a-136059-1151.d17", 0x104, 0x797dcde7, 0x200, RomFlags::OPTIONAL),
            rom("pal16l8a-136059-1152.e17", 0x104, 0x56634c58, 0x400, RomFlags::OPTIONAL),
            rom("pal16r6a-136059-1153.n7", 0x104, 0x61076033, 0x600, RomFlags::OPTIONAL),
        ],
    ),
];
