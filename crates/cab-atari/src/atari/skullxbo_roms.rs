//! Skull & Crossbones' ROM sets, from MAME 0.289's `atari/skullxbo.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static SKULLXBO: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x80000,
        0x00,
        &[
            rom("136072-5150.228a", 0x10000, 0x9546d88b, 0x0, RomFlags::SKIP_1),
            rom("136072-5151.228c", 0x10000, 0xb9ed8bd4, 0x1, RomFlags::SKIP_1),
            rom("136072-5152.213a", 0x10000, 0xc07e44fc, 0x20000, RomFlags::SKIP_1),
            rom("136072-5153.213c", 0x10000, 0xfef8297f, 0x20001, RomFlags::SKIP_1),
            rom("136072-1154.200a", 0x10000, 0xde4101a3, 0x40000, RomFlags::SKIP_1),
            rom("136072-1155.200c", 0x10000, 0x78c0f6ad, 0x40001, RomFlags::SKIP_1),
            rom("136072-1156.185a", 0x8000, 0xcde16b55, 0x70000, RomFlags::SKIP_1),
            rom("136072-1157.185c", 0x8000, 0x31c77376, 0x70001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "jsa:cpu",
        0x10000,
        0x00,
        &[rom("136072-1149.1b", 0x10000, 0x8d730e7a, 0x0, RomFlags::NONE)],
    ),
    region(
        "sprites",
        0x190000,
        0x00,
        &[
            rom("136072-1102.13r", 0x10000, 0x90becdfa, 0x0, RomFlags::NONE),
            rom("136072-1104.28r", 0x10000, 0x33609071, 0x10000, RomFlags::NONE),
            rom("136072-1106.41r", 0x10000, 0x71962e9f, 0x20000, RomFlags::NONE),
            rom("136072-1101.13p", 0x10000, 0x4d41701e, 0x30000, RomFlags::NONE),
            rom("136072-1103.28p", 0x10000, 0x3011da3b, 0x40000, RomFlags::NONE),
            rom("136072-1108.53r", 0x10000, 0x386c7edc, 0x50000, RomFlags::NONE),
            rom("136072-1110.67r", 0x10000, 0xa54d16e6, 0x60000, RomFlags::NONE),
            rom("136072-1112.81r", 0x10000, 0x669411f6, 0x70000, RomFlags::NONE),
            rom("136072-1107.53p", 0x10000, 0xcaaeb57a, 0x80000, RomFlags::NONE),
            rom("136072-1109.67p", 0x10000, 0x61cb4e28, 0x90000, RomFlags::NONE),
            rom("136072-1114.95r", 0x10000, 0xe340d5a1, 0xA0000, RomFlags::NONE),
            rom("136072-1116.109r", 0x10000, 0xf25b8aca, 0xB0000, RomFlags::NONE),
            rom("136072-1118.123r", 0x10000, 0x8cf73585, 0xC0000, RomFlags::NONE),
            rom("136072-1113.95p", 0x10000, 0x899b59af, 0xD0000, RomFlags::NONE),
            rom("136072-1115.109p", 0x10000, 0xcf4fd19a, 0xE0000, RomFlags::NONE),
            rom("136072-1120.137r", 0x10000, 0xfde7c03d, 0xF0000, RomFlags::NONE),
            rom("136072-1122.151r", 0x10000, 0x6ff6a9f2, 0x100000, RomFlags::NONE),
            rom("136072-1124.165r", 0x10000, 0xf11909f1, 0x110000, RomFlags::NONE),
            rom("136072-1119.137p", 0x10000, 0x6f8003a1, 0x120000, RomFlags::NONE),
            rom("136072-1121.151p", 0x10000, 0x8ff0a1ec, 0x130000, RomFlags::NONE),
            rom("136072-1125.123n", 0x10000, 0x3aa7c756, 0x140000, RomFlags::NONE),
            rom("136072-1126.137n", 0x10000, 0xcb82c9aa, 0x150000, RomFlags::NONE),
            rom("136072-1128.151n", 0x10000, 0xdce32863, 0x160000, RomFlags::NONE),
        ],
    ),
    region(
        "playfield",
        0xA0000,
        0x00,
        &[
            rom("136072-2129.180p", 0x10000, 0x36b1a578, 0x0, RomFlags::NONE),
            rom("136072-2131.193p", 0x10000, 0x7b7c04a1, 0x10000, RomFlags::NONE),
            rom("136072-2133.208p", 0x10000, 0xe03fe4d9, 0x20000, RomFlags::NONE),
            rom("136072-2135.221p", 0x10000, 0x7d497110, 0x30000, RomFlags::NONE),
            rom("136072-2137.235p", 0x10000, 0xf91e7872, 0x40000, RomFlags::NONE),
            rom("136072-2130.180r", 0x10000, 0xb25368cc, 0x50000, RomFlags::NONE),
            rom("136072-2132.193r", 0x10000, 0x112f2d20, 0x60000, RomFlags::NONE),
            rom("136072-2134.208r", 0x10000, 0x84884ed6, 0x70000, RomFlags::NONE),
            rom("136072-2136.221r", 0x10000, 0xbc028690, 0x80000, RomFlags::NONE),
            rom("136072-2138.235r", 0x10000, 0x60cec955, 0x90000, RomFlags::NONE),
        ],
    ),
    region(
        "chars",
        0x8000,
        0x00,
        &[rom("136072-2141.250k", 0x8000, 0x60d6d6df, 0x0, RomFlags::NONE)],
    ),
    region(
        "jsa:oki1",
        0x40000,
        0x00,
        &[
            rom("136072-1145.7k", 0x10000, 0xd9475d58, 0x0, RomFlags::NONE),
            rom("136072-1146.7j", 0x10000, 0x133e6aef, 0x10000, RomFlags::NONE),
            rom("136072-1147.7e", 0x10000, 0xba4d556e, 0x20000, RomFlags::NONE),
            rom("136072-1148.7d", 0x10000, 0xc48df49a, 0x30000, RomFlags::NONE),
        ],
    ),
];
