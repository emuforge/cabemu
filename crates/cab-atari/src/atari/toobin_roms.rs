//! Toobin's ROM sets, from MAME 0.289's `atari/toobin.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{RomFlags, RomRegionDesc};

use super::roms::{region, rom};

pub static TOOBIN: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x80000,
        0x00,
        &[
            rom("3133-1j.061", 0x10000, 0x79a92d02, 0x0, RomFlags::SKIP_1),
            rom("3137-1f.061", 0x10000, 0xe389ef60, 0x1, RomFlags::SKIP_1),
            rom("3134-2j.061", 0x10000, 0x3dbe9a48, 0x20000, RomFlags::SKIP_1),
            rom("3138-2f.061", 0x10000, 0xa17fb16c, 0x20001, RomFlags::SKIP_1),
            rom("3135-4j.061", 0x10000, 0xdc90b45c, 0x40000, RomFlags::SKIP_1),
            rom("3139-4f.061", 0x10000, 0x6f8a719a, 0x40001, RomFlags::SKIP_1),
            rom("1136-5j.061", 0x10000, 0x5ae3eeac, 0x60000, RomFlags::SKIP_1),
            rom("1140-5f.061", 0x10000, 0xdacbbd94, 0x60001, RomFlags::SKIP_1),
        ],
    ),
    region(
        "jsa:cpu",
        0x10000,
        0x00,
        &[rom("1141-2k.061", 0x10000, 0xc0dcce1a, 0x0, RomFlags::NONE)],
    ),
    region(
        "tiles",
        0x80000,
        0x00,
        &[
            rom("1101-1a.061", 0x10000, 0x02696f15, 0x0, RomFlags::NONE),
            rom("1102-2a.061", 0x10000, 0x4bed4262, 0x10000, RomFlags::NONE),
            rom("1103-4a.061", 0x10000, 0xe62b037f, 0x20000, RomFlags::NONE),
            rom("1104-5a.061", 0x10000, 0xfa05aee6, 0x30000, RomFlags::NONE),
            rom("1105-1b.061", 0x10000, 0xab1c5578, 0x40000, RomFlags::NONE),
            rom("1106-2b.061", 0x10000, 0x4020468e, 0x50000, RomFlags::NONE),
            rom("1107-4b.061", 0x10000, 0xfe6f6aed, 0x60000, RomFlags::NONE),
            rom("1108-5b.061", 0x10000, 0x26fe71e1, 0x70000, RomFlags::NONE),
        ],
    ),
    region(
        "sprites",
        0x200000,
        0x00,
        &[
            rom("1143-10a.061", 0x20000, 0x211c1049, 0x0, RomFlags::NONE),
            rom("1144-13a.061", 0x20000, 0xef62ed2c, 0x20000, RomFlags::NONE),
            rom("1145-16a.061", 0x20000, 0x067ecb8a, 0x40000, RomFlags::NONE),
            rom("1146-18a.061", 0x20000, 0xfea6bc92, 0x60000, RomFlags::NONE),
            rom("1125-21a.061", 0x10000, 0xc37f24ac, 0x80000, RomFlags::NONE),
            rom("1126-23a.061", 0x10000, 0x015257f0, 0x90000, RomFlags::NONE),
            rom("1127-24a.061", 0x10000, 0xd05417cb, 0xA0000, RomFlags::NONE),
            rom("1128-25a.061", 0x10000, 0xfba3e203, 0xB0000, RomFlags::NONE),
            rom("1147-10b.061", 0x20000, 0xca4308cf, 0x100000, RomFlags::NONE),
            rom("1148-13b.061", 0x20000, 0x23ddd45c, 0x120000, RomFlags::NONE),
            rom("1149-16b.061", 0x20000, 0xd77cd1d0, 0x140000, RomFlags::NONE),
            rom("1150-18b.061", 0x20000, 0xa37157b8, 0x160000, RomFlags::NONE),
            rom("1129-21b.061", 0x10000, 0x294aaa02, 0x180000, RomFlags::NONE),
            rom("1130-23b.061", 0x10000, 0xdd610817, 0x190000, RomFlags::NONE),
            rom("1131-24b.061", 0x10000, 0xe8e2f919, 0x1A0000, RomFlags::NONE),
            rom("1132-25b.061", 0x10000, 0xc79f8ffc, 0x1B0000, RomFlags::NONE),
        ],
    ),
    region("chars", 0x4000, 0x00, &[rom("1142-20h.061", 0x4000, 0xa6ab551f, 0x0, RomFlags::NONE)]),
];
