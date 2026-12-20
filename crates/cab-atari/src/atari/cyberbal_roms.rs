//! Cyberball's ROM sets, from MAME 0.289's `atari/cyberbal.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static CYBERBAL: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x40000,
        0x00,
        &[
            rom("136064-4123.1m", 0x10000, 0xfb872740, 0x0, RomFlags::SKIP_1),
            rom("136064-4124.1kl", 0x10000, 0x87babad9, 0x1, RomFlags::SKIP_1),
        ],
    ),
    region(
        "sac:cpu",
        0x10000,
        0x00,
        &[rom("136064-2131.2f", 0x10000, 0xbd7e3d84, 0x0, RomFlags::NONE)],
    ),
    region(
        "extra",
        0x40000,
        0x00,
        &[
            rom("136064-2127.3cd", 0x10000, 0x3e5feb1f, 0x0, RomFlags::SKIP_1),
            rom("136064-2128.1b", 0x10000, 0x4e642cc3, 0x1, RomFlags::SKIP_1),
            rom("136064-1129.1cd", 0x10000, 0xdb11d2f0, 0x20000, RomFlags::SKIP_1),
            rom("136064-1130.3b", 0x10000, 0xfd86b8aa, 0x20001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "sac:dac",
        0x40000,
        0x00,
        &[
            rom("136064-1132.3cd", 0x10000, 0xca5ce8d8, 0x0, RomFlags::SKIP_1),
            rom("136064-1133.1b", 0x10000, 0xffeb8746, 0x1, RomFlags::SKIP_1),
            rom("136064-1134.1cd", 0x10000, 0xbcbd4c00, 0x20000, RomFlags::SKIP_1),
            rom("136064-1135.3b", 0x10000, 0xd520f560, 0x20001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "sprites",
        0x140000,
        0x00,
        &[
            rom("136064-1105.15a", 0x10000, 0xe770eb3e, 0x0, RomFlags::NONE),
            rom("136064-1109.16a", 0x10000, 0x40db00da, 0x10000, RomFlags::NONE),
            rom("136064-2113.18a", 0x10000, 0x52bb08fb, 0x20000, RomFlags::NONE),
            rom("136064-1117.19a", 0x10000, 0x0a11d877, 0x30000, RomFlags::NONE),
            rom("136064-1106.11a", 0x10000, 0x6f53c7c1, 0x50000, RomFlags::NONE),
            rom("136064-1110.12a", 0x10000, 0x5de609e5, 0x60000, RomFlags::NONE),
            rom("136064-2114.13a", 0x10000, 0xe6f95010, 0x70000, RomFlags::NONE),
            rom("136064-1118.14a", 0x10000, 0x47f56ced, 0x80000, RomFlags::NONE),
            rom("136064-1107.15c", 0x10000, 0xc8f1f7ff, 0xA0000, RomFlags::NONE),
            rom("136064-1111.16c", 0x10000, 0x6bf0bf98, 0xB0000, RomFlags::NONE),
            rom("136064-2115.18c", 0x10000, 0xc3168603, 0xC0000, RomFlags::NONE),
            rom("136064-1119.19c", 0x10000, 0x7ff29d09, 0xD0000, RomFlags::NONE),
            rom("136064-1108.11c", 0x10000, 0x99629412, 0xF0000, RomFlags::NONE),
            rom("136064-1112.12c", 0x10000, 0xaa198cb7, 0x100000, RomFlags::NONE),
            rom("136064-2116.13c", 0x10000, 0x6cf79a67, 0x110000, RomFlags::NONE),
            rom("136064-1120.14c", 0x10000, 0x40bdf767, 0x120000, RomFlags::NONE),
        ],
    ),
    region(
        "tiles",
        0x40000,
        0x00,
        &[
            rom("136064-1101.9lm", 0x10000, 0xa64b4da8, 0x0, RomFlags::NONE),
            rom("136064-1102.8lm", 0x10000, 0xca91ec1b, 0x10000, RomFlags::NONE),
            rom("136064-1103.11lm", 0x10000, 0xee29d1d1, 0x20000, RomFlags::NONE),
            rom("136064-1104.10lm", 0x10000, 0x882649f8, 0x30000, RomFlags::NONE),
        ],
    ),
    region(
        "chars",
        0x20000,
        0x00,
        &[
            rom("136064-1121.15n", 0x10000, 0x0ca1e3b3, 0x0, RomFlags::NONE),
            rom("136064-1122.16n", 0x10000, 0x882f4e1c, 0x10000, RomFlags::NONE),
        ],
    ),
    region(
        "plds",
        0xA00,
        0x00,
        &[
            rom("gal16v8-136064-1031.b21", 0x117, 0xe7e4ab09, 0x0, RomFlags::OPTIONAL),
            rom("gal16v8-136064-1027.d52", 0x117, 0xfbd6afcd, 0x200, RomFlags::OPTIONAL),
            rom("gal16v8-136064-1028.b56", 0x117, 0x12d1a257, 0x400, RomFlags::OPTIONAL),
            rom("gal16v8-136064-1029.d58", 0x117, 0xfd39d238, 0x600, RomFlags::OPTIONAL),
            rom("gal16v8-136064-1030.d91", 0x117, 0x84102588, 0x800, RomFlags::OPTIONAL),
        ],
    ),
    region(
        "eeprom",
        0x200,
        0x00,
        &[rom("cyberbal-eeprom.bin", 0x200, 0xc6f256b2, 0x0, RomFlags::NONE)],
    ),
];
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
pub static CYBERBALT: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x40000,
        0x00,
        &[
            rom("136073-2007.1m", 0x10000, 0xadfa9e23, 0x0, RomFlags::SKIP_1),
            rom("136073-2008.1kl", 0x10000, 0xc9191452, 0x1, RomFlags::SKIP_1),
            rom("136073-2009.3m", 0x10000, 0x88bfc6dd, 0x20000, RomFlags::SKIP_1),
            rom("136073-2010.3kl", 0x10000, 0x3a121f29, 0x20001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "sac:cpu",
        0x10000,
        0x00,
        &[rom("136073-1029.2f", 0x10000, 0xafee87e1, 0x0, RomFlags::NONE)],
    ),
    region(
        "extra",
        0x40000,
        0x00,
        &[
            rom("136073-2011.3cd", 0x10000, 0xbb5c5926, 0x0, RomFlags::SKIP_1),
            rom("136073-2012.1b", 0x10000, 0xa045f5f3, 0x1, RomFlags::SKIP_1),
            rom("136073-1013.1cd", 0x10000, 0x11d287c9, 0x20000, RomFlags::SKIP_1),
            rom("136073-1014.3b", 0x10000, 0xbe15db42, 0x20001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "sac:dac",
        0x40000,
        0x00,
        &[
            rom("136064-1132.3cd", 0x10000, 0xca5ce8d8, 0x0, RomFlags::SKIP_1),
            rom("136064-1133.1b", 0x10000, 0xffeb8746, 0x1, RomFlags::SKIP_1),
            rom("136064-1134.1cd", 0x10000, 0xbcbd4c00, 0x20000, RomFlags::SKIP_1),
            rom("136064-1135.3b", 0x10000, 0xd520f560, 0x20001, RomFlags::SKIP_1),
        ],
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
            rom("136073-1001.9lm", 0x10000, 0xdbbad153, 0x0, RomFlags::NONE),
            rom("136073-1002.8lm", 0x10000, 0x76e0d008, 0x10000, RomFlags::NONE),
            rom("136073-1003.11lm", 0x10000, 0xddca9ca2, 0x20000, RomFlags::NONE),
            rom("136073-1004.10lm", 0x10000, 0xaa495b6f, 0x30000, RomFlags::NONE),
        ],
    ),
    region(
        "chars",
        0x20000,
        0x00,
        &[
            rom("136073-1005.15n", 0x10000, 0x833b4768, 0x0, RomFlags::NONE),
            rom("136073-1006.16n", 0x10000, 0x4976cffd, 0x10000, RomFlags::NONE),
        ],
    ),
    region(
        "eeprom",
        0x800,
        0x00,
        &[rom("cyberbalt-eeprom.bin", 0x800, 0x0743c0a6, 0x0, RomFlags::NONE)],
    ),
];
