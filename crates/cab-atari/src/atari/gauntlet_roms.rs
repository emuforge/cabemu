//! Gauntlet's ROM sets, from MAME 0.289's `atari/gauntlet.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static GAUNTLET: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x80000,
        0x00,
        &[
            rom("136037-1307.9a", 0x8000, 0x46fe8743, 0x0, RomFlags::SKIP_1),
            rom("136037-1308.9b", 0x8000, 0x276e15c4, 0x1, RomFlags::SKIP_1),
            rom("136037-205.10a", 0x4000, 0x6d99ed51, 0x38000, RomFlags::SKIP_1),
            rom("136037-206.10b", 0x4000, 0x545ead91, 0x38001, RomFlags::SKIP_1),
            rom("136037-1409.7a", 0x8000, 0x6fb8419c, 0x40000, RomFlags::SKIP_1),
            rom("136037-1410.7b", 0x8000, 0x931bd2a0, 0x40001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "audiocpu",
        0x10000,
        0x00,
        &[
            rom("136037-120.16r", 0x4000, 0x6ee7f3cc, 0x4000, RomFlags::NONE),
            rom("136037-119.16s", 0x8000, 0xfa19861f, 0x8000, RomFlags::NONE),
        ],
    ),
    region("chars", 0x4000, 0x00, &[rom("136037-104.6p", 0x4000, 0x6c276a1d, 0x0, RomFlags::NONE)]),
    region(
        "spr_tiles",
        0x40000,
        0x00,
        &[
            rom("136037-111.1a", 0x8000, 0x91700f33, 0x0, RomFlags::NONE),
            rom("136037-112.1b", 0x8000, 0x869330be, 0x8000, RomFlags::NONE),
            rom("136037-113.1l", 0x8000, 0xd497d0a8, 0x10000, RomFlags::NONE),
            rom("136037-114.1mn", 0x8000, 0x29ef9882, 0x18000, RomFlags::NONE),
            rom("136037-115.2a", 0x8000, 0x9510b898, 0x20000, RomFlags::NONE),
            rom("136037-116.2b", 0x8000, 0x11e0ac5b, 0x28000, RomFlags::NONE),
            rom("136037-117.2l", 0x8000, 0x29a5db41, 0x30000, RomFlags::NONE),
            rom("136037-118.2mn", 0x8000, 0x8bf3b263, 0x38000, RomFlags::NONE),
        ],
    ),
    region(
        "proms",
        0x500,
        0x00,
        &[
            rom("74s472-136037-101.7u", 0x200, 0x2964f76f, 0x0, RomFlags::NONE),
            rom("74s472-136037-102.5l", 0x200, 0x4d4fec6c, 0x200, RomFlags::NONE),
            rom("74s287-136037-103.4r", 0x100, 0x6c5ccf08, 0x400, RomFlags::NONE),
        ],
    ),
];
pub static GAUNT2: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x80000,
        0x00,
        &[
            rom("136037-1307.9a", 0x8000, 0x46fe8743, 0x0, RomFlags::SKIP_1),
            rom("136037-1308.9b", 0x8000, 0x276e15c4, 0x1, RomFlags::SKIP_1),
            rom("136043-1105.10a", 0x4000, 0x45dfda47, 0x38000, RomFlags::SKIP_1),
            rom("136043-1106.10b", 0x4000, 0x343c029c, 0x38001, RomFlags::SKIP_1),
            rom("136043-1109.7a", 0x8000, 0x58a0a9a3, 0x40000, RomFlags::SKIP_1),
            rom("136043-1110.7b", 0x8000, 0x658f0da8, 0x40001, RomFlags::SKIP_1),
            rom("136043-1121.6a", 0x8000, 0xae301bba, 0x50000, RomFlags::SKIP_1),
            rom("136043-1122.6b", 0x8000, 0xe94aaa8a, 0x50001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "audiocpu",
        0x10000,
        0x00,
        &[
            rom("136043-1120.16r", 0x4000, 0x5c731006, 0x4000, RomFlags::NONE),
            rom("136043-1119.16s", 0x8000, 0xdc3591e7, 0x8000, RomFlags::NONE),
        ],
    ),
    region(
        "chars",
        0x4000,
        0x00,
        &[rom("136043-1104.6p", 0x4000, 0xbddc3dfc, 0x0, RomFlags::NONE)],
    ),
    region(
        "spr_tiles",
        0x60000,
        0x00,
        &[
            rom("136043-1111.1a", 0x8000, 0x09df6e23, 0x0, RomFlags::NONE),
            rom("136037-112.1b", 0x8000, 0x869330be, 0x8000, RomFlags::NONE),
            rom("136043-1123.1c", 0x4000, 0xe4c98f01, 0x10000, RomFlags::NONE),
            rom("136043-1113.1l", 0x8000, 0x33cb476e, 0x18000, RomFlags::NONE),
            rom("136037-114.1mn", 0x8000, 0x29ef9882, 0x20000, RomFlags::NONE),
            rom("136043-1124.1p", 0x4000, 0xc4857879, 0x28000, RomFlags::NONE),
            rom("136043-1115.2a", 0x8000, 0xf71e2503, 0x30000, RomFlags::NONE),
            rom("136037-116.2b", 0x8000, 0x11e0ac5b, 0x38000, RomFlags::NONE),
            rom("136043-1125.2c", 0x4000, 0xd9c2c2d1, 0x40000, RomFlags::NONE),
            rom("136043-1117.2l", 0x8000, 0x9e30b2e9, 0x48000, RomFlags::NONE),
            rom("136037-118.2mn", 0x8000, 0x8bf3b263, 0x50000, RomFlags::NONE),
            rom("136043-1126.2p", 0x4000, 0xa32c732a, 0x58000, RomFlags::NONE),
        ],
    ),
    region(
        "proms",
        0x500,
        0x00,
        &[
            rom("74s472-136037-101.7u", 0x200, 0x2964f76f, 0x0, RomFlags::NONE),
            rom("74s472-136037-102.5l", 0x200, 0x4d4fec6c, 0x200, RomFlags::NONE),
            rom("82s129-136043-1103.4r", 0x100, 0x32ae1fa9, 0x400, RomFlags::NONE),
        ],
    ),
];
pub static VINDCTR2: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x80000,
        0x00,
        &[
            rom("136059-1186.9a", 0x8000, 0xaf138263, 0x0, RomFlags::SKIP_1),
            rom("136059-1187.9b", 0x8000, 0x44baff64, 0x1, RomFlags::SKIP_1),
            rom("136059-1196.10a", 0x4000, 0xc92bf6dd, 0x38000, RomFlags::SKIP_1),
            rom("136059-1197.10b", 0x4000, 0xd7ace347, 0x38001, RomFlags::SKIP_1),
            rom("136059-3188.7a", 0x8000, 0x10f558d2, 0x40000, RomFlags::SKIP_1),
            rom("136059-3189.7b", 0x8000, 0x302e24b6, 0x40001, RomFlags::SKIP_1),
            rom("136059-2190.6a", 0x8000, 0xe7dc2b74, 0x50000, RomFlags::SKIP_1),
            rom("136059-2191.6b", 0x8000, 0xed8ed86e, 0x50001, RomFlags::SKIP_1),
            rom("136059-2192.5a", 0x8000, 0xeec2c93d, 0x60000, RomFlags::SKIP_1),
            rom("136059-2193.5b", 0x8000, 0x3fbee9aa, 0x60001, RomFlags::SKIP_1),
            rom("136059-1194.3a", 0x8000, 0xe6bcf458, 0x70000, RomFlags::SKIP_1),
            rom("136059-1195.3b", 0x8000, 0xb9bf245d, 0x70001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "audiocpu",
        0x10000,
        0x00,
        &[
            rom("136059-1160.16s", 0x4000, 0xeef0a003, 0x4000, RomFlags::NONE),
            rom("136059-1161.16r", 0x8000, 0x68c74337, 0x8000, RomFlags::NONE),
        ],
    ),
    region(
        "chars",
        0x4000,
        0x00,
        &[rom("136059-1198.6p", 0x4000, 0xf99b631a, 0x0, RomFlags::NONE)],
    ),
    region(
        "spr_tiles",
        0xC0000,
        0x00,
        &[
            rom("136059-1162.1a", 0x8000, 0xdd3833ad, 0x0, RomFlags::NONE),
            rom("136059-1166.1b", 0x8000, 0xe2db50a0, 0x8000, RomFlags::NONE),
            rom("136059-1170.1c", 0x8000, 0xf050ab43, 0x10000, RomFlags::NONE),
            rom("136059-1174.1d", 0x8000, 0xb6704bd1, 0x18000, RomFlags::NONE),
            rom("136059-1178.1ef", 0x8000, 0xd3006f05, 0x20000, RomFlags::NONE),
            rom("136059-1182.1j", 0x8000, 0x9046e985, 0x28000, RomFlags::NONE),
            rom("136059-1163.1l", 0x8000, 0xd505b04a, 0x30000, RomFlags::NONE),
            rom("136059-1167.1mn", 0x8000, 0x1869c76d, 0x38000, RomFlags::NONE),
            rom("136059-1171.1p", 0x8000, 0x1b229c2b, 0x40000, RomFlags::NONE),
            rom("136059-1175.1r", 0x8000, 0x73c41aca, 0x48000, RomFlags::NONE),
            rom("136059-1179.1st", 0x8000, 0x9b7cb0ef, 0x50000, RomFlags::NONE),
            rom("136059-1183.1u", 0x8000, 0x393bba42, 0x58000, RomFlags::NONE),
            rom("136059-1164.2a", 0x8000, 0x50e76162, 0x60000, RomFlags::NONE),
            rom("136059-1168.2b", 0x8000, 0x35c78469, 0x68000, RomFlags::NONE),
            rom("136059-1172.2c", 0x8000, 0x314ac268, 0x70000, RomFlags::NONE),
            rom("136059-1176.2d", 0x8000, 0x061d79db, 0x78000, RomFlags::NONE),
            rom("136059-1180.2ef", 0x8000, 0x89c1fe16, 0x80000, RomFlags::NONE),
            rom("136059-1184.2j", 0x8000, 0x541209d3, 0x88000, RomFlags::NONE),
            rom("136059-1165.2l", 0x8000, 0x9484ba65, 0x90000, RomFlags::NONE),
            rom("136059-1169.2mn", 0x8000, 0x132d3337, 0x98000, RomFlags::NONE),
            rom("136059-1173.2p", 0x8000, 0x98de2426, 0xA0000, RomFlags::NONE),
            rom("136059-1177.2r", 0x8000, 0x9d0824f8, 0xA8000, RomFlags::NONE),
            rom("136059-1181.2st", 0x8000, 0x9e62b27c, 0xB0000, RomFlags::NONE),
            rom("136059-1185.2u", 0x8000, 0x9d62f6b7, 0xB8000, RomFlags::NONE),
        ],
    ),
    region(
        "proms",
        0x500,
        0x00,
        &[
            rom("74s472-136037-101.7u", 0x200, 0x2964f76f, 0x0, RomFlags::NONE),
            rom("74s472-136037-102.5l", 0x200, 0x4d4fec6c, 0x200, RomFlags::NONE),
            rom("74s287-136037-103.4r", 0x100, 0x6c5ccf08, 0x400, RomFlags::NONE),
        ],
    ),
];
