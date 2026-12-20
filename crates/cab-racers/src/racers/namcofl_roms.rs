//! ROM sets, from MAME 0.289's `src/mame/namco/namcofl.cpp`.

use cab_rom::RomSetDesc;

use super::namcofl::DRIVER_ID;
use super::roms::romset;

romset! { SPEEDRCR, "speedrcr", None, "Speed Racer", "1995", "Namco", DRIVER_ID, [288, 224, 59.659091, Horizontal], 1, 4, false, true, {
    "maincpu", 0x100000, 0x00, [
        ["se2_mp_ea4.19a", 0x80000, 0x95ab3fd7, 0x0, GROUP_2_SKIP_2]
        ["se2_mp_oa4.18a", 0x80000, 0x5b5ef1eb, 0x2, GROUP_2_SKIP_2]
    ];
    "data", 0x200000, 0x00, [
        ["se1_dat0.13a", 0x80000, 0xcc5d6ff5, 0x0, SKIP_3]
        ["se1_dat1.14a", 0x80000, 0xddc8b306, 0x1, SKIP_3]
        ["se1_dat2.15a", 0x80000, 0x2a29abbb, 0x2, SKIP_3]
        ["se1_dat3.16a", 0x80000, 0x49849aff, 0x3, SKIP_3]
    ];
    "c75data", 0x80000, 0x00, [
        ["se1_spr.21l", 0x80000, 0x850a27ac, 0x0, NONE]
    ];
    "c169roz", 0x200000, 0x00, [
        ["se1_rch0.19j", 0x100000, 0xa0827288, 0x0, NONE]
        ["se1_rch1.18j", 0x100000, 0xaf7609ad, 0x100000, NONE]
    ];
    "c123tmap", 0x400000, 0x00, [
        ["se1_sch0.21p", 0x100000, 0x7b5cfad0, 0x0, NONE]
        ["se1_sch1.20p", 0x100000, 0x5086e0d3, 0x100000, NONE]
        ["se1_sch2.19p", 0x100000, 0xe59a731e, 0x200000, NONE]
        ["se1_sch3.18p", 0x100000, 0xf817027a, 0x300000, NONE]
    ];
    "c355spr", 0x800000, 0x00, [
        ["se1obj0l.ic1", 0x200000, 0x17585218, 0x0, GROUP_2_SKIP_2]
        ["se1obj0u.ic2", 0x200000, 0xd14b1236, 0x2, GROUP_2_SKIP_2]
        ["se1obj1l.ic3", 0x200000, 0xc4809fd5, 0x400000, GROUP_2_SKIP_2]
        ["se1obj1u.ic4", 0x200000, 0x0beefa56, 0x400002, GROUP_2_SKIP_2]
    ];
    "c169roz:mask", 0x80000, 0x00, [
        ["se1_rsh.14k", 0x80000, 0xf6408a1f, 0x0, NONE]
    ];
    "c123tmap:mask", 0x80000, 0x00, [
        ["se1_ssh.18u", 0x80000, 0xcb534142, 0x0, NONE]
    ];
    "c352", 0x1000000, 0x00, [
        ["se1_voi.23s", 0x400000, 0x0cfa2d8a, 0x0, NONE]
    ];
    "nvram", 0x2000, 0x00, [
        ["speedrcr.nv", 0x2000, 0x58b41c70, 0x0, NONE]
    ];
} }

romset! { FINALAPR, "finalapr", None, "Final Lap R (Rev. B)", "1994", "Namco", DRIVER_ID, [288, 224, 59.659091, Horizontal], 1, 4, false, true, {
    "maincpu", 0x100000, 0x00, [
        ["flr2_mp_eb.19a", 0x80000, 0x8bfe615f, 0x0, GROUP_2_SKIP_2]
        ["flr2_mp_ob.18a", 0x80000, 0x91c14e4f, 0x2, GROUP_2_SKIP_2]
    ];
    "c75data", 0x80000, 0x00, [
        ["flr1_spr.21l", 0x20000, 0x69bb0f5e, 0x0, NONE]
    ];
    "c169roz", 0x200000, 0x00, [
        ["flr1_rch0.19j", 0x100000, 0xf413f50d, 0x0, NONE]
        ["flr1_rch1.18j", 0x100000, 0x4654d519, 0x100000, NONE]
    ];
    "c123tmap", 0x400000, 0x00, [
        ["flr1_sch0.21p", 0x100000, 0x7169efca, 0x0, NONE]
        ["flr1_sch1.20p", 0x100000, 0xaa233a02, 0x100000, NONE]
        ["flr1_sch2.19p", 0x100000, 0x9b6b7abd, 0x200000, NONE]
        ["flr1_sch3.18p", 0x100000, 0x50a14f54, 0x300000, NONE]
    ];
    "c355spr", 0x800000, 0x00, [
        ["flr1_obj0l.ic1", 0x200000, 0x364a902c, 0x0, GROUP_2_SKIP_2]
        ["flr1_obj0u.ic2", 0x200000, 0xa5c7b80e, 0x2, GROUP_2_SKIP_2]
        ["flr1_obj1l.ic3", 0x200000, 0x51fd8de7, 0x400000, GROUP_2_SKIP_2]
        ["flr1_obj1u.ic4", 0x200000, 0x1737aa3c, 0x400002, GROUP_2_SKIP_2]
    ];
    "c169roz:mask", 0x80000, 0x00, [
        ["flr1_rsh.14k", 0x80000, 0x037c0983, 0x0, NONE]
    ];
    "c123tmap:mask", 0x80000, 0x00, [
        ["flr1_ssh.18u", 0x80000, 0xf70cb2bf, 0x0, NONE]
    ];
    "c352", 0x1000000, 0x00, [
        ["flr1_voi.23s", 0x200000, 0xff6077cd, 0x0, NONE]
    ];
    "nvram", 0x2000, 0x00, [
        ["finalapr.nv", 0x2000, 0xd51d65fe, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SPEEDRCR, &FINALAPR];
