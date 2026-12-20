//! System 2's ROM sets, from MAME 0.289's `atari/atarisy2.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static PAPERBOY: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x90000,
        0x00,
        &[
            rom("cpu_l07.rv3", 0x4000, 0x4024bb9b, 0x8000, RomFlags::SKIP_1),
            rom("cpu_n07.rv3", 0x4000, 0x0260901a, 0x8001, RomFlags::SKIP_1),
            rom("cpu_f06.rv2", 0x4000, 0x3fea86ac, 0x10000, RomFlags::SKIP_1),
            rom("cpu_n06.rv2", 0x4000, 0x711b17ba, 0x10001, RomFlags::SKIP_1),
            rom("cpu_j06.rv1", 0x4000, 0xa754b12d, 0x30000, RomFlags::SKIP_1),
            rom("cpu_p06.rv1", 0x4000, 0x89a1ff9c, 0x30001, RomFlags::SKIP_1),
            rom("cpu_k06.rv1", 0x4000, 0x290bb034, 0x50000, RomFlags::SKIP_1),
            rom("cpu_r06.rv1", 0x4000, 0x826993de, 0x50001, RomFlags::SKIP_1),
            rom("cpu_l06.rv2", 0x4000, 0x8a754466, 0x70000, RomFlags::SKIP_1),
            rom("cpu_s06.rv2", 0x4000, 0x224209f9, 0x70001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "audiocpu",
        0x10000,
        0x00,
        &[
            rom("cpu_a02.rv3", 0x4000, 0xba251bc4, 0x4000, RomFlags::NONE),
            rom("cpu_b02.rv2", 0x4000, 0xe4e7a8b9, 0x8000, RomFlags::NONE),
            rom("cpu_c02.rv2", 0x4000, 0xd44c2aa2, 0xC000, RomFlags::NONE),
        ],
    ),
    region(
        "tiles",
        0x20000,
        0x00,
        &[
            rom("vid_a06.rv1", 0x8000, 0xb32ffddf, 0x0, RomFlags::NONE),
            rom("vid_b06.rv1", 0x4000, 0x301b849d, 0xC000, RomFlags::NONE),
            rom("vid_c06.rv1", 0x8000, 0x7bb59d68, 0x10000, RomFlags::NONE),
            rom("vid_d06.rv1", 0x4000, 0x1a1d4ba8, 0x1C000, RomFlags::NONE),
        ],
    ),
    region(
        "sprites",
        0x40000,
        0x00,
        &[
            rom("vid_l06.rv1", 0x8000, 0x067ef202, 0x0, RomFlags::NONE),
            rom("vid_k06.rv1", 0x8000, 0x76b977c4, 0x8000, RomFlags::NONE),
            rom("vid_j06.rv1", 0x8000, 0x2a3cc8d0, 0x10000, RomFlags::NONE),
            rom("vid_h06.rv1", 0x8000, 0x6763a321, 0x18000, RomFlags::NONE),
            rom("vid_s06.rv1", 0x8000, 0x0a321b7b, 0x20000, RomFlags::NONE),
            rom("vid_p06.rv1", 0x8000, 0x5bd089ee, 0x28000, RomFlags::NONE),
            rom("vid_n06.rv1", 0x8000, 0xc34a517d, 0x30000, RomFlags::NONE),
            rom("vid_m06.rv1", 0x8000, 0xdf723956, 0x38000, RomFlags::NONE),
        ],
    ),
    region("chars", 0x2000, 0x00, &[rom("vid_t06.rv1", 0x2000, 0x60d7aebb, 0x0, RomFlags::NONE)]),
    region(
        "eeprom",
        0x200,
        0x00,
        &[rom("paperboy-eeprom.bin", 0x200, 0x756b90cc, 0x0, RomFlags::NONE)],
    ),
];
pub static DEGREES_SPRITES: [u8; 32] = [
    4, 0, 5, 1, 6, 2, 7, 3, 12, 8, 13, 9, 14, 10, 15, 11, 20, 16, 21, 17, 22, 18, 23, 19, 28, 24,
    29, 25, 30, 26, 31, 27,
];

pub static DEGREES: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x90000,
        0x00,
        &[
            rom("136047-3126.7lm", 0x4000, 0x43abd367, 0x8000, RomFlags::SKIP_1),
            rom("136047-3127.7mn", 0x4000, 0x772e1e5b, 0x8001, RomFlags::SKIP_1),
            rom("136047-3128.6fh", 0x10000, 0xbf6f425b, 0x10000, RomFlags::SKIP_1),
            rom("136047-4131.6mn", 0x10000, 0x2ea8a20f, 0x10001, RomFlags::SKIP_1),
            rom("136047-1129.6hj", 0x10000, 0xeabf0b01, 0x30000, RomFlags::SKIP_1),
            rom("136047-1132.6p", 0x10000, 0xa24f333e, 0x30001, RomFlags::SKIP_1),
            rom("136047-1130.6k", 0x10000, 0x93fba845, 0x50000, RomFlags::SKIP_1),
            rom("136047-1133.6r", 0x10000, 0x53c177be, 0x50001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "audiocpu",
        0x10000,
        0x00,
        &[
            rom("136047-2134.2a", 0x4000, 0x0db4ca28, 0x4000, RomFlags::NONE),
            rom("136047-1135.2b", 0x4000, 0xb1f157d0, 0x8000, RomFlags::NONE),
            rom("136047-2136.2cd", 0x4000, 0x00b06bec, 0xC000, RomFlags::NONE),
        ],
    ),
    region(
        "tiles",
        0x40000,
        0x00,
        &[
            rom("136047-1121.6a", 0x8000, 0x7adb5f9a, 0x0, RomFlags::NONE),
            rom("136047-1122.6b", 0x8000, 0x41b60141, 0x8000, RomFlags::NONE),
            rom("136047-1123.7a", 0x8000, 0x501881d5, 0x10000, RomFlags::NONE),
            rom("136047-1124.7b", 0x8000, 0x096f2574, 0x18000, RomFlags::NONE),
            rom("136047-1117.6c", 0x8000, 0x5a55f149, 0x20000, RomFlags::NONE),
            rom("136047-1118.6d", 0x8000, 0x9bb2429e, 0x28000, RomFlags::NONE),
            rom("136047-1119.7d", 0x8000, 0x8f7b20e5, 0x30000, RomFlags::NONE),
            rom("136047-1120.7c", 0x8000, 0x46af6d35, 0x38000, RomFlags::NONE),
        ],
    ),
    region(
        "sprites",
        0x100000,
        0x00,
        &[
            rom("136047-1109.6t", 0x10000, 0x0a46b693, 0x0, RomFlags::NONE),
            rom("136047-1110.6sr", 0x10000, 0x457d7e38, 0x10000, RomFlags::NONE),
            rom("136047-1111.6p", 0x10000, 0xffad0a5b, 0x20000, RomFlags::NONE),
            rom("136047-1112.6n", 0x10000, 0x06664580, 0x30000, RomFlags::NONE),
            rom("136047-1113.6m", 0x10000, 0x7445dc0f, 0x40000, RomFlags::NONE),
            rom("136047-1114.6l", 0x10000, 0x23eaceb0, 0x50000, RomFlags::NONE),
            rom("136047-1115.6kj", 0x10000, 0x0cc8de53, 0x60000, RomFlags::NONE),
            rom("136047-1116.6jh", 0x10000, 0x2d8f1369, 0x70000, RomFlags::NONE),
            rom("136047-1101.5t", 0x10000, 0x2ac77b80, 0x80000, RomFlags::NONE),
            rom("136047-1102.5sr", 0x10000, 0xf19c3b06, 0x90000, RomFlags::NONE),
            rom("136047-1103.5p", 0x10000, 0x78f9ab90, 0xA0000, RomFlags::NONE),
            rom("136047-1104.5n", 0x10000, 0x77ce4a7f, 0xB0000, RomFlags::NONE),
            rom("136047-1105.5m", 0x10000, 0xbef5a025, 0xC0000, RomFlags::NONE),
            rom("136047-1106.5l", 0x10000, 0x92a159c8, 0xD0000, RomFlags::NONE),
            rom("136047-1107.5kj", 0x10000, 0x0a94a3ef, 0xE0000, RomFlags::NONE),
            rom("136047-1108.5jh", 0x10000, 0x9815eda6, 0xF0000, RomFlags::NONE),
        ],
    ),
    region(
        "chars",
        0x4000,
        0x00,
        &[rom("136047-1125.4t", 0x4000, 0x6b7e2328, 0x0, RomFlags::NONE)],
    ),
    region("eeprom", 0x200, 0x00, &[rom("720-eeprom.bin", 0x200, 0x5d2acf11, 0x0, RomFlags::NONE)]),
];
pub static SSPRINT_TILES: [u8; 12] = [4, 0, 1, 6, 2, 3, 12, 8, 9, 14, 10, 11];

pub static SSPRINT: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x90000,
        0x00,
        &[
            rom("136042-330.7l", 0x4000, 0xee312027, 0x8000, RomFlags::SKIP_1),
            rom("136042-331.7n", 0x4000, 0x2ef15354, 0x8001, RomFlags::SKIP_1),
            rom("136042-329.6f", 0x8000, 0xed1d6205, 0x10000, RomFlags::SKIP_1),
            rom("136042-325.6n", 0x8000, 0xaecaa2bf, 0x10001, RomFlags::SKIP_1),
            rom("136042-127.6k", 0x8000, 0xde6c4db9, 0x50000, RomFlags::SKIP_1),
            rom("136042-123.6r", 0x8000, 0xaff23b5a, 0x50001, RomFlags::SKIP_1),
            rom("136042-126.6l", 0x8000, 0x92f5392c, 0x70000, RomFlags::SKIP_1),
            rom("136042-122.6s", 0x8000, 0x0381f362, 0x70001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "audiocpu",
        0x10000,
        0x00,
        &[
            rom("136042-419.2bc", 0x4000, 0xb277915a, 0x8000, RomFlags::NONE),
            rom("136042-420.2d", 0x4000, 0x170b2c53, 0xC000, RomFlags::NONE),
        ],
    ),
    region(
        "tiles",
        0x80000,
        0x00,
        &[
            rom("136042-105.6a", 0x10000, 0x911499fe, 0x0, RomFlags::NONE),
            rom("136042-106.6b", 0x8000, 0xa39b25ed, 0x10000, RomFlags::NONE),
            rom("136042-101.7a", 0x10000, 0x6d015c72, 0x18000, RomFlags::NONE),
            rom("136042-102.7b", 0x8000, 0x54e21f0a, 0x28000, RomFlags::NONE),
            rom("136042-107.6c", 0x10000, 0xb7ded658, 0x30000, RomFlags::NONE),
            rom("136042-108.6de", 0x8000, 0x4a804a4c, 0x40000, RomFlags::NONE),
            rom("136042-104.7de", 0x10000, 0x339644ed, 0x48000, RomFlags::NONE),
            rom("136042-103.7c", 0x8000, 0x64d473a8, 0x58000, RomFlags::NONE),
        ],
    ),
    region(
        "sprites",
        0x40000,
        0x00,
        &[
            rom("136042-113.6l", 0x8000, 0xf869b0fc, 0x0, RomFlags::NONE),
            rom("136042-112.6k", 0x8000, 0xabcbc114, 0x8000, RomFlags::NONE),
            rom("136042-110.6jh", 0x8000, 0x9e91e734, 0x10000, RomFlags::NONE),
            rom("136042-109.6fh", 0x8000, 0x3a051f36, 0x18000, RomFlags::NONE),
            rom("136042-117.6rs", 0x8000, 0xb15c1b90, 0x20000, RomFlags::NONE),
            rom("136042-116.6pr", 0x8000, 0x1dcdd5aa, 0x28000, RomFlags::NONE),
            rom("136042-115.6n", 0x8000, 0xfb5677d9, 0x30000, RomFlags::NONE),
            rom("136042-114.6m", 0x8000, 0x35e70a8d, 0x38000, RomFlags::NONE),
        ],
    ),
    region("chars", 0x4000, 0x00, &[rom("136042-118.6t", 0x4000, 0x8489d113, 0x0, RomFlags::NONE)]),
    region(
        "eeprom",
        0x200,
        0x00,
        &[rom("ssprint-eeprom.bin", 0x200, 0x9301ed27, 0x0, RomFlags::NONE)],
    ),
];
pub static CSPRINT_TILES: [u8; 10] = [0, 1, 6, 2, 3, 8, 9, 14, 10, 11];

pub static CSPRINT: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x90000,
        0x00,
        &[
            rom("136045-3126.7l", 0x4000, 0x1dcf8b98, 0x8000, RomFlags::SKIP_1),
            rom("136045-2127.7n", 0x4000, 0xbdcbe42c, 0x8001, RomFlags::SKIP_1),
            rom("136045-2125.6f", 0x8000, 0x76cc68b9, 0x10000, RomFlags::SKIP_1),
            rom("136045-2122.6n", 0x8000, 0x87dda6e5, 0x10001, RomFlags::SKIP_1),
            rom("136045-1124.6k", 0x8000, 0x47efca1f, 0x50000, RomFlags::SKIP_1),
            rom("136045-1121.6r", 0x8000, 0x6ca404bb, 0x50001, RomFlags::SKIP_1),
            rom("136045-1123.6l", 0x8000, 0x0a4d216a, 0x70000, RomFlags::SKIP_1),
            rom("136045-1120.6s", 0x8000, 0x103f3fde, 0x70001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "audiocpu",
        0x10000,
        0x00,
        &[
            rom("136045-1118.2bc", 0x4000, 0xeba41b2f, 0x8000, RomFlags::NONE),
            rom("136045-1119.2d", 0x4000, 0x9e49043a, 0xC000, RomFlags::NONE),
        ],
    ),
    region(
        "tiles",
        0x80000,
        0x00,
        &[
            rom("136045-1105.6a", 0x8000, 0x3773bfbb, 0x0, RomFlags::NONE),
            rom("136045-1106.6b", 0x8000, 0x13a24886, 0x8000, RomFlags::NONE),
            rom("136045-1101.7a", 0x10000, 0x5a55f931, 0x10000, RomFlags::NONE),
            rom("136045-1102.7b", 0x8000, 0x37548a60, 0x20000, RomFlags::NONE),
            rom("136045-1107.6c", 0x8000, 0xe35e354e, 0x28000, RomFlags::NONE),
            rom("136045-1108.6de", 0x8000, 0x361db8b7, 0x30000, RomFlags::NONE),
            rom("136045-1104.7de", 0x10000, 0xd1f8fe7b, 0x38000, RomFlags::NONE),
            rom("136045-1103.7c", 0x8000, 0x8f8c9692, 0x48000, RomFlags::NONE),
        ],
    ),
    region(
        "sprites",
        0x40000,
        0x00,
        &[
            rom("136045-1112.6l", 0x8000, 0xf869b0fc, 0x0, RomFlags::NONE),
            rom("136045-1111.6k", 0x8000, 0xabcbc114, 0x8000, RomFlags::NONE),
            rom("136045-1110.6hj", 0x8000, 0x9e91e734, 0x10000, RomFlags::NONE),
            rom("136045-1109.6fh", 0x8000, 0x3a051f36, 0x18000, RomFlags::NONE),
            rom("136045-1116.6rs", 0x8000, 0xb15c1b90, 0x20000, RomFlags::NONE),
            rom("136045-1115.6pr", 0x8000, 0x1dcdd5aa, 0x28000, RomFlags::NONE),
            rom("136045-1114.6n", 0x8000, 0xfb5677d9, 0x30000, RomFlags::NONE),
            rom("136045-1113.6m", 0x8000, 0x35e70a8d, 0x38000, RomFlags::NONE),
        ],
    ),
    region(
        "chars",
        0x4000,
        0x00,
        &[rom("136045-1117.6t", 0x4000, 0x82da786d, 0x0, RomFlags::NONE)],
    ),
    region(
        "eeprom",
        0x200,
        0x00,
        &[rom("csprint-eeprom.bin", 0x200, 0xce1c7319, 0x0, RomFlags::NONE)],
    ),
];
pub static APB_TILES: [u8; 14] = [0, 5, 1, 6, 2, 7, 3, 8, 13, 9, 14, 10, 15, 11];

pub static APB_SPRITES: [u8; 32] = [
    4, 0, 5, 1, 6, 2, 7, 3, 12, 8, 13, 9, 14, 10, 15, 11, 20, 16, 21, 17, 22, 18, 23, 19, 28, 24,
    29, 25, 30, 26, 31, 27,
];

pub static APB: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x90000,
        0x00,
        &[
            rom("136051-2126.7l", 0x4000, 0x8edf4726, 0x8000, RomFlags::SKIP_1),
            rom("136051-2127.7n", 0x4000, 0xe2b2aff2, 0x8001, RomFlags::SKIP_1),
            rom("136051-7128.6f", 0x10000, 0xc08504d2, 0x10000, RomFlags::SKIP_1),
            rom("136051-7129.6n", 0x10000, 0x79adb57f, 0x10001, RomFlags::SKIP_1),
            rom("136051-1130.6j", 0x10000, 0xf64c752e, 0x30000, RomFlags::SKIP_1),
            rom("136051-1131.6p", 0x10000, 0x0a506e04, 0x30001, RomFlags::SKIP_1),
            rom("136051-1132.6l", 0x10000, 0x6d0e7a4e, 0x70000, RomFlags::SKIP_1),
            rom("136051-1133.6s", 0x10000, 0xaf88d429, 0x70001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "audiocpu",
        0x10000,
        0x00,
        &[
            rom("136051-5134.2a", 0x4000, 0x1c8bdeed, 0x4000, RomFlags::NONE),
            rom("136051-5135.2bc", 0x4000, 0xed6adb91, 0x8000, RomFlags::NONE),
            rom("136051-5136.2d", 0x4000, 0x341f8486, 0xC000, RomFlags::NONE),
        ],
    ),
    region(
        "tiles",
        0x80000,
        0x00,
        &[
            rom("136051-1118.6a", 0x8000, 0x93752c49, 0x0, RomFlags::NONE),
            rom("136051-1120.6bc", 0x10000, 0x043086f8, 0x8000, RomFlags::NONE),
            rom("136051-1122.7a", 0x10000, 0x5ee79481, 0x18000, RomFlags::NONE),
            rom("136051-1124.7bc", 0x10000, 0x27760395, 0x28000, RomFlags::NONE),
            rom("136051-1117.6cd", 0x8000, 0xcfc3f8a3, 0x38000, RomFlags::NONE),
            rom("136051-1119.6de", 0x10000, 0x68850612, 0x40000, RomFlags::NONE),
            rom("136051-1121.7de", 0x10000, 0xc7977062, 0x50000, RomFlags::NONE),
            rom("136051-1123.7cd", 0x10000, 0x3c96c848, 0x60000, RomFlags::NONE),
        ],
    ),
    region(
        "sprites",
        0x100000,
        0x00,
        &[
            rom("136051-1105.6t", 0x10000, 0x9b78a88e, 0x0, RomFlags::NONE),
            rom("136051-1106.6rs", 0x10000, 0x4787ff58, 0x10000, RomFlags::NONE),
            rom("136051-1107.6pr", 0x10000, 0x0e85f2ac, 0x20000, RomFlags::NONE),
            rom("136051-1108.6n", 0x10000, 0x70ff9308, 0x30000, RomFlags::NONE),
            rom("136051-1113.6m", 0x10000, 0x4a445356, 0x40000, RomFlags::NONE),
            rom("136051-1114.6kl", 0x10000, 0xb9b27f3c, 0x50000, RomFlags::NONE),
            rom("136051-1115.6jk", 0x10000, 0xa7671dd8, 0x60000, RomFlags::NONE),
            rom("136051-1116.6h", 0x10000, 0x879fc7de, 0x70000, RomFlags::NONE),
            rom("136051-1101.5t", 0x10000, 0x0ef13513, 0x80000, RomFlags::NONE),
            rom("136051-1102.5rs", 0x10000, 0x401e06fd, 0x90000, RomFlags::NONE),
            rom("136051-1103.5pr", 0x10000, 0x50d820e8, 0xA0000, RomFlags::NONE),
            rom("136051-1104.5n", 0x10000, 0x912d878f, 0xB0000, RomFlags::NONE),
            rom("136051-1109.5m", 0x10000, 0x6716a408, 0xC0000, RomFlags::NONE),
            rom("136051-1110.5kl", 0x10000, 0x7e184981, 0xD0000, RomFlags::NONE),
            rom("136051-1111.5jk", 0x10000, 0x353a14fd, 0xE0000, RomFlags::NONE),
            rom("136051-1112.5h", 0x10000, 0x3af7c50f, 0xF0000, RomFlags::NONE),
        ],
    ),
    region(
        "chars",
        0x4000,
        0x00,
        &[rom("136051-1125.4t", 0x4000, 0x05a0341c, 0x0, RomFlags::NONE)],
    ),
];
