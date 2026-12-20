//! ROM sets, from MAME 0.289's `src/mame/sunelectronics/shangha3.cpp`.

use cab_rom::RomSetDesc;

use super::shangha3::DRIVER_ID;
use cab_gaelco::romset;

romset! { SHANGHA3, "shangha3", None, "Shanghai III (World)", "1993", "Sunsoft", DRIVER_ID, [384, 224, 59.4106, Horizontal], 2, 2, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["ic3", 0x40000, 0x4a9cdcfd, 0x0, SKIP_1]
        ["ic2", 0x40000, 0x714bfdbc, 0x1, SKIP_1]
    ];
    "blitter", 0x400000, 0x00, [
        ["s3j_char-a1.ic43", 0x200000, 0x2dbf9d17, 0x0, NONE]
        ["27c4000.ic44", 0x80000, 0x6344ffb7, 0x200000, NONE]
    ];
    "oki", 0x40000, 0x00, [
        ["s3j_v10.ic75", 0x40000, 0xf0cdc86a, 0x0, NONE]
    ];
} }

romset! { HEBERPOP, "heberpop", None, "Hebereke no Popoon (Japan)", "1994", "Sunsoft / Atlus", DRIVER_ID, [384, 224, 59.4106, Horizontal], 2, 2, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["hbp_ic31.ic31", 0x80000, 0xc430d264, 0x0, SKIP_1]
        ["hbp_ic32.ic32", 0x80000, 0xbfa555a8, 0x1, SKIP_1]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["hbp_ic34_v1.0.ic34", 0x10000, 0x0cf056c6, 0x0, NONE]
    ];
    "blitter", 0x380000, 0xff, [
        ["hbp_ic98_v1.0.ic98", 0x80000, 0xa599100a, 0x0, NONE]
        ["hbp_ic99_v1.0.ic99", 0x80000, 0xfb8bb12f, 0x80000, NONE]
        ["hbp_ic100_v1.0.ic100", 0x80000, 0x05a0f765, 0x100000, NONE]
        ["hbp_ic101_v1.0.ic101", 0x80000, 0x151ba025, 0x180000, NONE]
        ["hbp_ic102_v1.0.ic102", 0x80000, 0x2b5e341a, 0x200000, NONE]
        ["hbp_ic103_v1.0.ic103", 0x80000, 0xefa0e745, 0x280000, NONE]
        ["hbp_ic104_v1.0.ic104", 0x80000, 0xbb896bbb, 0x300000, NONE]
    ];
    "oki", 0x80000, 0x00, [
        ["hbp_ic53_v1.0.ic53", 0x80000, 0xa4483aa0, 0x0, NONE]
    ];
} }

romset! { BLOCKEN, "blocken", None, "Blocken (Japan)", "1994", "Visco / KID", DRIVER_ID, [384, 224, 59.4106, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0xff, [
        ["ic31j.ic31", 0x20000, 0xec8de2a3, 0x0, SKIP_1]
        ["ic32j.ic32", 0x20000, 0x79b96240, 0x1, SKIP_1]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["ic34.ic34", 0x10000, 0x23e446ff, 0x0, NONE]
    ];
    "blitter", 0x380000, 0xff, [
        ["ic98j.ic98", 0x80000, 0x35dda273, 0x0, NONE]
        ["ic99j.ic99", 0x80000, 0xce43762b, 0x80000, NONE]
        ["ic100j.ic100", 0x80000, 0xa34786fd, 0x200000, NONE]
    ];
    "oki", 0x80000, 0x00, [
        ["ic53.ic53", 0x80000, 0x86108c56, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SHANGHA3, &HEBERPOP, &BLOCKEN];
