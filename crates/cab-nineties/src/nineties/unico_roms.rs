//! ROM sets, from MAME 0.289's `src/mame/unico/unico.cpp`.

use cab_rom::RomSetDesc;

use super::unico::DRIVER_ID;
use cab_gaelco::romset;

romset! { BURGLARX, "burglarx", None, "Burglar X", "1997", "Unico", DRIVER_ID, [384, 224, 60.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["bx-rom2.pgm", 0x80000, 0xf81120c8, 0x0, SKIP_1]
        ["bx-rom3.pgm", 0x80000, 0x080b4e82, 0x1, SKIP_1]
    ];
    "sprites", 0x400000, 0x00, [
        ["bx-rom4", 0x80000, 0xf74ce31f, 0x0, SKIP_1]
        ["bx-rom10", 0x80000, 0x6f56ca23, 0x1, SKIP_1]
        ["bx-rom9", 0x80000, 0x33f29d79, 0x100000, SKIP_1]
        ["bx-rom8", 0x80000, 0x24367092, 0x100001, SKIP_1]
        ["bx-rom7", 0x80000, 0xaff6bdea, 0x200000, SKIP_1]
        ["bx-rom6", 0x80000, 0x246afed2, 0x200001, SKIP_1]
        ["bx-rom11", 0x80000, 0x898d176a, 0x300000, SKIP_1]
        ["bx-rom5", 0x80000, 0xfdee1423, 0x300001, SKIP_1]
    ];
    "tiles", 0x400000, 0x00, [
        ["bx-rom14", 0x80000, 0x30413373, 0x0, SKIP_1]
        ["bx-rom18", 0x80000, 0x8e7fc99f, 0x1, SKIP_1]
        ["bx-rom19", 0x80000, 0xd40eabcd, 0x100000, SKIP_1]
        ["bx-rom15", 0x80000, 0x78833c75, 0x100001, SKIP_1]
        ["bx-rom17", 0x80000, 0xf169633f, 0x200000, SKIP_1]
        ["bx-rom12", 0x80000, 0x71eb160f, 0x200001, SKIP_1]
        ["bx-rom13", 0x80000, 0xda34bbb5, 0x300000, SKIP_1]
        ["bx-rom16", 0x80000, 0x55b28ef9, 0x300001, SKIP_1]
    ];
    "oki", 0x80000, 0x00, [
        ["bx-rom1.snd", 0x80000, 0x8ae67138, 0x0, NONE]
    ];
} }

romset! { ZEROPNT, "zeropnt", None, "Zero Point (set 1)", "1998", "Unico", DRIVER_ID, [384, 224, 60.0, Horizontal], 2, 1, true, false, {
    "maincpu", 0x100000, 0x00, [
        ["unico_2.rom2", 0x80000, 0x1e599509, 0x0, SKIP_1]
        ["unico_3.rom3", 0x80000, 0x588aeef7, 0x1, SKIP_1]
    ];
    "sprites", 0x800000, 0x00, [
        ["unico_zpobj_z01.bin", 0x200000, 0x1f2768a3, 0x0, NONE]
        ["unico_zpobj_z02.bin", 0x200000, 0xde34f33a, 0x200000, NONE]
        ["unico_zpobj_z03.bin", 0x200000, 0xd7a657f7, 0x400000, NONE]
        ["unico_zpobj_z04.bin", 0x200000, 0x3aec2f8d, 0x600000, NONE]
    ];
    "tiles", 0x800000, 0x00, [
        ["unico_zpscr_z06.bin", 0x200000, 0xe1e53cf0, 0x0, NONE]
        ["unico_zpscr_z05.bin", 0x200000, 0x0d7d4850, 0x200000, NONE]
        ["unico_zpscr_z07.bin", 0x200000, 0xbb178f32, 0x400000, NONE]
        ["unico_zpscr_z08.bin", 0x200000, 0x672f02e5, 0x600000, NONE]
    ];
    "oki", 0x100000, 0x00, [
        ["unico_1.rom1", 0x80000, 0xfd2384fa, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&BURGLARX, &ZEROPNT];
