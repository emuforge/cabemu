//! ROM sets, from MAME 0.289's `src/mame/taito/slapshot.cpp`.

use cab_rom::RomSetDesc;

use super::slapshot::DRIVER_ID;
use cab_gaelco::romset;

romset! { SLAPSHOT, "slapshot", None, "Slap Shot (Ver 3.0 O)", "1994", "Taito", DRIVER_ID, [320, 224, 60.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["promat.ic3", 0x80000, 0x58e61833, 0x0, SKIP_1]
        ["promat.ic1", 0x80000, 0x4d404f76, 0x1, SKIP_1]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["d71-07.77", 0x10000, 0xdd5f670c, 0x0, NONE]
    ];
    "tc0480scp", 0x100000, 0x00, [
        ["d71-04.79", 0x80000, 0xb727b81c, 0x0, GROUP_2_SKIP_2]
        ["d71-05.80", 0x80000, 0x7b0f5d6d, 0x2, GROUP_2_SKIP_2]
    ];
    "sprites", 0x200000, 0x00, [
        ["d71-01.23", 0x100000, 0x0b1e8c27, 0x0, SKIP_1]
        ["d71-02.24", 0x100000, 0xccaaea2d, 0x1, SKIP_1]
    ];
    "sprites_hi", 0x100000, 0x00, [
        ["d71-03.25", 0x100000, 0xdccef9ec, 0x0, NONE]
    ];
    "ymsnd:adpcma", 0x80000, 0x00, [
        ["d71-06.37", 0x80000, 0xf3324188, 0x0, NONE]
    ];
} }

romset! { OPWOLF3, "opwolf3", None, "Operation Wolf 3 (World)", "1994", "Taito", DRIVER_ID, [320, 224, 60.0, Horizontal], 2, 2, true, false, {
    "maincpu", 0x200000, 0x00, [
        ["d74_16.3", 0x80000, 0x198ff1f6, 0x0, SKIP_1]
        ["d74_21.1", 0x80000, 0xc61c558b, 0x1, SKIP_1]
        ["d74_18.18", 0x80000, 0xbd5d7cdb, 0x100000, SKIP_1]
        ["d74_17.17", 0x80000, 0xac35a672, 0x100001, SKIP_1]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["d74_22.77", 0x10000, 0x118374a6, 0x0, NONE]
    ];
    "tc0480scp", 0x400000, 0x00, [
        ["d74_05.80", 0x200000, 0x85ea64cc, 0x0, GROUP_2_SKIP_2]
        ["d74_06.81", 0x200000, 0x2fa1e08d, 0x2, GROUP_2_SKIP_2]
    ];
    "sprites", 0x400000, 0x00, [
        ["d74_02.23", 0x200000, 0xaab86332, 0x0, SKIP_1]
        ["d74_03.24", 0x200000, 0x3f398916, 0x1, SKIP_1]
    ];
    "sprites_hi", 0x200000, 0x00, [
        ["d74_04.25", 0x200000, 0x2f385638, 0x0, NONE]
    ];
    "ymsnd:adpcma", 0x200000, 0x00, [
        ["d74_01.37", 0x200000, 0x115313e0, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SLAPSHOT, &OPWOLF3];
