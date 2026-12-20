//! ROM sets, from MAME 0.289's `src/mame/kaneko/jchan.cpp`.

use cab_rom::RomSetDesc;

use super::jchan::DRIVER_ID;
use cab_gaelco::romset;

romset! { JCHAN, "jchan", None, "Jackie Chan - The Kung-Fu Master (rev 4?)", "1995", "Kaneko", DRIVER_ID, [320, 240, 59.629, Horizontal], 2, 4, false, false, {
    "maincpu", 0x200000, 0x00, [
        ["jm01x4.u67", 0x80000, 0xace80563, 0x1, SKIP_1]
        ["jm00x4.u68", 0x80000, 0x08172186, 0x0, SKIP_1]
        ["jm11x3.u69", 0x80000, 0xd2e3f913, 0x100001, SKIP_1]
        ["jm10x3.u70", 0x80000, 0xee08fee1, 0x100000, SKIP_1]
    ];
    "sub", 0x100000, 0x00, [
        ["jsp1x4.u86", 0x80000, 0x787939d0, 0x1, SKIP_1]
        ["jsp0x4.u87", 0x80000, 0x1b27383e, 0x0, SKIP_1]
    ];
    "spritegen1", 0x2000000, 0x00, [
        ["jc-100-00.179", 0x400000, 0x578d928c, 0x0, NONE]
        ["jc-101-00.180", 0x400000, 0x7f5e1aca, 0x400000, NONE]
        ["jc-102-00.181", 0x400000, 0x72caaa68, 0x800000, NONE]
        ["jc-103-00.182", 0x400000, 0x4e9e9fc9, 0xc00000, NONE]
        ["jc-104-00.183", 0x200000, 0x6b2a2e93, 0x1000000, NONE]
        ["jc-105-00.184", 0x200000, 0x73cad1f0, 0x1200000, NONE]
        ["jc-108-00.185", 0x200000, 0x67dd1131, 0x1400000, NONE]
        ["jcs0x3.164", 0x40000, 0x9a012cbc, 0x1600000, SKIP_1]
        ["jcs1x3.165", 0x40000, 0x57ae7c8d, 0x1600001, SKIP_1]
    ];
    "spritegen2", 0x1000000, 0x00, [
        ["jc-106-00.171", 0x200000, 0xbc65661b, 0x0, NONE]
        ["jc-107-00.172", 0x200000, 0x92a86e8b, 0x200000, NONE]
    ];
    "view2", 0x100000, 0x00, [
        ["jc-200.00", 0x100000, 0x1f30c24e, 0x0, NONE]
    ];
    "ymz", 0x1000000, 0x00, [
        ["jc-301-00.85", 0x100000, 0x9c5b3077, 0x0, NONE]
        ["jc-300-00.84", 0x200000, 0x13d5b1eb, 0x200000, NONE]
        ["jcw0x0.u56", 0x40000, 0xbcf25c2a, 0x400000, NONE]
    ];
    "mcudata", 0x20000, 0x00, [
        ["jcd0x2.u13", 0x20000, 0x011dae3e, 0x0, SWAP_16]
    ];
} }

romset! { JCHANA, "jchana", Some("jchan"), "Jackie Chan - The Kung-Fu Master (rev 3?)", "1995", "Kaneko", DRIVER_ID, [320, 240, 59.629, Horizontal], 2, 4, false, false, {
    "maincpu", 0x200000, 0x00, [
        ["jm01x3.u67", 0x80000, 0xc0adb141, 0x1, SKIP_1]
        ["jm00x3.u68", 0x80000, 0xb1aadc5a, 0x0, SKIP_1]
        ["jm11x3.u69", 0x80000, 0xd2e3f913, 0x100001, SKIP_1]
        ["jm10x3.u70", 0x80000, 0xee08fee1, 0x100000, SKIP_1]
    ];
    "sub", 0x100000, 0x00, [
        ["jsp1x3.u86", 0x80000, 0xd15d2b8e, 0x1, SKIP_1]
        ["jsp0x3.u87", 0x80000, 0xebec50b1, 0x0, SKIP_1]
    ];
    "spritegen1", 0x2000000, 0x00, [
        ["jc-100-00.179", 0x400000, 0x578d928c, 0x0, NONE]
        ["jc-101-00.180", 0x400000, 0x7f5e1aca, 0x400000, NONE]
        ["jc-102-00.181", 0x400000, 0x72caaa68, 0x800000, NONE]
        ["jc-103-00.182", 0x400000, 0x4e9e9fc9, 0xc00000, NONE]
        ["jc-104-00.183", 0x200000, 0x6b2a2e93, 0x1000000, NONE]
        ["jc-105-00.184", 0x200000, 0x73cad1f0, 0x1200000, NONE]
        ["jc-108-00.185", 0x200000, 0x67dd1131, 0x1400000, NONE]
        ["jcs0x3.164", 0x40000, 0x9a012cbc, 0x1600000, SKIP_1]
        ["jcs1x3.165", 0x40000, 0x57ae7c8d, 0x1600001, SKIP_1]
    ];
    "spritegen2", 0x1000000, 0x00, [
        ["jc-106-00.171", 0x200000, 0xbc65661b, 0x0, NONE]
        ["jc-107-00.172", 0x200000, 0x92a86e8b, 0x200000, NONE]
    ];
    "view2", 0x100000, 0x00, [
        ["jc-200.00", 0x100000, 0x1f30c24e, 0x0, NONE]
    ];
    "ymz", 0x1000000, 0x00, [
        ["jc-301-00.85", 0x100000, 0x9c5b3077, 0x0, NONE]
        ["jc-300-00.84", 0x200000, 0x13d5b1eb, 0x200000, NONE]
        ["jcw0x0.u56", 0x40000, 0xbcf25c2a, 0x400000, NONE]
    ];
    "mcudata", 0x20000, 0x00, [
        ["jcd0x1.u13", 0x20000, 0x2a41da9c, 0x0, SWAP_16]
    ];
} }

romset! { JCHAN2, "jchan2", None, "Jackie Chan in Fists of Fire", "1995", "Kaneko", DRIVER_ID, [320, 240, 59.629, Horizontal], 2, 4, false, false, {
    "maincpu", 0x200000, 0x00, [
        ["j2p1x1.u67", 0x80000, 0x5448c4bc, 0x1, SKIP_1]
        ["j2p1x2.u68", 0x80000, 0x52104ab9, 0x0, SKIP_1]
        ["j2p1x3.u69", 0x80000, 0x8763ebca, 0x100001, SKIP_1]
        ["j2p1x4.u70", 0x80000, 0x0f8e5e69, 0x100000, SKIP_1]
    ];
    "sub", 0x100000, 0x00, [
        ["j2p1x5.u86", 0x80000, 0xdc897725, 0x1, SKIP_1]
        ["j2p1x6.u87", 0x80000, 0x594224f9, 0x0, SKIP_1]
    ];
    "spritegen1", 0x2000000, 0x00, [
        ["jc-100-00.179", 0x400000, 0x578d928c, 0x0, NONE]
        ["jc-101-00.180", 0x400000, 0x7f5e1aca, 0x400000, NONE]
        ["jc-102-00.181", 0x400000, 0x72caaa68, 0x800000, NONE]
        ["jc-103-00.182", 0x400000, 0x4e9e9fc9, 0xc00000, NONE]
        ["jc-104-00.183", 0x200000, 0x6b2a2e93, 0x1000000, NONE]
        ["jc-105-00.184", 0x200000, 0x73cad1f0, 0x1200000, NONE]
        ["jc-108-00.185", 0x200000, 0x67dd1131, 0x1400000, NONE]
        ["j2g1x1.164", 0x80000, 0x66a7ea6a, 0x1600000, SKIP_1]
        ["j2g1x2.165", 0x80000, 0x660e770c, 0x1600001, SKIP_1]
    ];
    "spritegen2", 0x1000000, 0x00, [
        ["jc-106-00.171", 0x200000, 0xbc65661b, 0x0, NONE]
        ["jc-107-00.172", 0x200000, 0x92a86e8b, 0x200000, NONE]
    ];
    "view2", 0x100000, 0x00, [
        ["jc-200.00", 0x100000, 0x1f30c24e, 0x0, NONE]
    ];
    "ymz", 0x1000000, 0x00, [
        ["jc-301-00.85", 0x100000, 0x9c5b3077, 0x0, NONE]
        ["jc-300-00.84", 0x200000, 0x13d5b1eb, 0x200000, NONE]
        ["j2m1x1.u56", 0x40000, 0xbaf6e25e, 0x400000, NONE]
    ];
    "mcudata", 0x20000, 0x00, [
        ["j2d1x1.u13", 0x20000, 0xb2b7fc90, 0x0, SWAP_16]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&JCHAN, &JCHANA, &JCHAN2];
