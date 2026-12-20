//! ROM sets, from MAME 0.289's `src/mame/fuuki/fuukifg3.cpp`.

use cab_rom::RomSetDesc;

use super::fuukifg3::DRIVER_ID;
use cab_gaelco::romset;

romset! { ASURABLD, "asurabld", None, "Asura Blade - Sword of Dynasty (Japan)", "1998", "Fuuki", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x200000, 0x00, [
        ["pgm3.u1", 0x80000, 0x053e9758, 0x0, SKIP_3]
        ["pgm2.u2", 0x80000, 0x16b656ca, 0x1, SKIP_3]
        ["pgm1.u3", 0x80000, 0x35104452, 0x2, SKIP_3]
        ["pgm0.u4", 0x80000, 0x68615497, 0x3, SKIP_3]
    ];
    "soundcpu", 0x80000, 0x00, [
        ["srom.u7", 0x80000, 0xbb1deb89, 0x0, NONE]
    ];
    "fuukispr", 0x2000000, 0x00, [
        ["sp23.u14", 0x400000, 0x7df492eb, 0x400000, SWAP_16]
        ["sp45.u15", 0x400000, 0x1890f42a, 0x800000, SWAP_16]
        ["sp67.u16", 0x400000, 0xa48f1ef0, 0xc00000, SWAP_16]
        ["sp89.u17", 0x400000, 0x6b024362, 0x1000000, SWAP_16]
        ["spab.u18", 0x400000, 0x803d2d8c, 0x1400000, SWAP_16]
        ["spcd.u19", 0x400000, 0x42e5c26e, 0x1800000, SWAP_16]
    ];
    "tiles_l0", 0x800000, 0x00, [
        ["bg1012.u22", 0x400000, 0xd717a0a1, 0x2, GROUP_2_SKIP_2]
        ["bg1113.u23", 0x400000, 0x94338267, 0x0, GROUP_2_SKIP_2]
    ];
    "tiles_l1", 0x800000, 0x00, [
        ["bg2022.u25", 0x400000, 0xee312cd3, 0x2, GROUP_2_SKIP_2]
        ["bg2123.u24", 0x400000, 0x4acfc469, 0x0, GROUP_2_SKIP_2]
    ];
    "tiles_bg", 0x200000, 0x00, [
        ["map.u5", 0x200000, 0xe681155e, 0x0, SWAP_16]
    ];
    "ymf", 0x400000, 0x00, [
        ["pcm.u6", 0x400000, 0xac72225a, 0x0, NONE]
    ];
} }

romset! { ASURABUS, "asurabus", None, "Asura Buster - Eternal Warriors (USA)", "2001", "Fuuki", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x200000, 0x00, [
        ["uspgm3.u1", 0x80000, 0xe152cec9, 0x0, SKIP_3]
        ["uspgm2.u2", 0x80000, 0xb19787db, 0x1, SKIP_3]
        ["uspgm1.u3", 0x80000, 0x6588e51a, 0x2, SKIP_3]
        ["uspgm0.u4", 0x80000, 0x981e6ff1, 0x3, SKIP_3]
    ];
    "soundcpu", 0x80000, 0x00, [
        ["srom.u7", 0x80000, 0x368da389, 0x0, NONE]
    ];
    "fuukispr", 0x2000000, 0x00, [
        ["sp01.u13", 0x400000, 0x5edea463, 0x0, SWAP_16]
        ["sp23.u14", 0x400000, 0x91b1b0de, 0x400000, SWAP_16]
        ["sp45.u15", 0x400000, 0x96c69aac, 0x800000, SWAP_16]
        ["sp67.u16", 0x400000, 0x7c3d83bf, 0xc00000, SWAP_16]
        ["sp89.u17", 0x400000, 0xcb1e14f8, 0x1000000, SWAP_16]
        ["spab.u18", 0x400000, 0xe5a4608d, 0x1400000, SWAP_16]
        ["spcd.u19", 0x400000, 0x99bfbe32, 0x1800000, SWAP_16]
        ["spef.u20", 0x400000, 0xc9c799cc, 0x1c00000, SWAP_16]
    ];
    "tiles_l0", 0x800000, 0x00, [
        ["bg1012.u22", 0x400000, 0xe3fb9af0, 0x2, GROUP_2_SKIP_2]
        ["bg1113.u23", 0x400000, 0x5f8657e6, 0x0, GROUP_2_SKIP_2]
    ];
    "tiles_l1", 0x800000, 0x00, [
        ["bg2022.u25", 0x400000, 0xf46eda52, 0x2, GROUP_2_SKIP_2]
        ["bg2123.u24", 0x400000, 0xc4ebb86b, 0x0, GROUP_2_SKIP_2]
    ];
    "tiles_bg", 0x200000, 0x00, [
        ["map.u5", 0x200000, 0xbd179dc5, 0x0, SWAP_16]
    ];
    "ymf", 0x400000, 0x00, [
        ["opm.u6", 0x400000, 0x31b05be4, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&ASURABLD, &ASURABUS];
