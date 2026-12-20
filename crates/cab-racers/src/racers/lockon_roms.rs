//! ROM sets, from MAME 0.289's `src/mame/tatsumi/lockon.cpp`.

use cab_rom::RomSetDesc;

use super::lockon::DRIVER_ID;
use super::roms::romset;

romset! { LOCKON, "lockon", None, "Lock-On (rev. E)", "1986", "Tatsumi", DRIVER_ID, [320, 240, 55.803572, Horizontal], 1, 4, false, true, {
    "maincpu", 0x100000, 0x00, [
        ["lo1_02c.89", 0x8000, 0xbbf17263, 0x60000, SKIP_1]
        ["lo1_03c.88", 0x8000, 0xfa58fd36, 0x60001, SKIP_1]
        ["lo1_04c.77", 0x8000, 0x4a88576e, 0x50000, SKIP_1]
        ["lo1_05c.76", 0x8000, 0x5a171b02, 0x50001, SKIP_1]
        ["lo1_00e.96", 0x8000, 0x25eec97f, 0x70000, SKIP_1]
        ["lo1_01e.95", 0x8000, 0x03f0391d, 0x70001, SKIP_1]
    ];
    "ground", 0x100000, 0x00, [
        ["lo3_01a.30", 0x8000, 0x3eacdb6b, 0x20000, SKIP_1]
        ["lo3_03a.33", 0x8000, 0x4ce96d71, 0x20001, SKIP_1]
        ["lo3_00b.29", 0x8000, 0x1835dccb, 0x30000, SKIP_1]
        ["lo3_02b.32", 0x8000, 0x2b8931d3, 0x30001, SKIP_1]
    ];
    "object", 0x100000, 0x00, [
        ["lo4_00b", 0x8000, 0x5f6b5a50, 0x30000, SKIP_1]
        ["lo4_01b", 0x8000, 0x7e88bcf2, 0x30001, SKIP_1]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["lo1_08b.24", 0x8000, 0x73860ec9, 0x0, NONE]
    ];
    "gfx1", 0x4000, 0x00, [
        ["lo1_07a", 0x2000, 0x73673b79, 0x0, NONE]
        ["lo1_06a", 0x2000, 0xc8205913, 0x2000, NONE]
    ];
    "gfx2", 0x40000, 0x00, [
        ["lo3_12a.120", 0x10000, 0xa34262a7, 0x0, NONE]
        ["lo3_11a.119", 0x10000, 0x018efa36, 0x10000, NONE]
        ["lo3_10a.118", 0x10000, 0xd5f4a8f3, 0x20000, NONE]
        ["lo3_13a.121", 0x10000, 0xe44774a7, 0x30000, NONE]
    ];
    "gfx3", 0x2000, 0x00, [
        ["lo2_00.53", 0x2000, 0x8affea15, 0x0, NONE]
    ];
    "gfx4", 0x60000, 0x00, [
        ["lo3_07a.94", 0x10000, 0xcebc50e1, 0x0, NONE]
        ["lo3_06a.92", 0x10000, 0xf6b6ebdd, 0x10000, NONE]
        ["lo3_05a.90", 0x10000, 0x5b6f4c8e, 0x20000, NONE]
        ["lo3_08.104", 0x10000, 0xf418cecd, 0x30000, NONE]
        ["lo3_09.105", 0x10000, 0x3c245568, 0x40000, NONE]
        ["lo3_04a.88", 0x10000, 0x80b67ba9, 0x50000, NONE]
    ];
    "gfx5", 0x100000, 0x00, [
        ["lo5_28a.76", 0x8000, 0x1186f9b4, 0x0, NONE]
        ["lo5_20a.48", 0x8000, 0x3c1a67b5, 0x8000, NONE]
        ["lo5_08a.58", 0x8000, 0x9dedeff5, 0x10000, NONE]
        ["lo5_00a.14", 0x8000, 0xe9f23ce6, 0x18000, NONE]
        ["lo5_24a.62", 0x8000, 0x1892d083, 0x20000, NONE]
        ["lo5_16a.32", 0x8000, 0xc4500159, 0x28000, NONE]
        ["lo5_04a.28", 0x8000, 0x099323bc, 0x30000, NONE]
        ["lo5_12a.8", 0x8000, 0x2f5164ab, 0x38000, NONE]
        ["lo5_29a.77", 0x8000, 0x45353d8d, 0x40000, NONE]
        ["lo5_21a.49", 0x8000, 0x39ce2000, 0x48000, NONE]
        ["lo5_10a.72", 0x8000, 0x23eeec5a, 0x50000, NONE]
        ["lo5_01a.15", 0x8000, 0x528d1395, 0x58000, NONE]
        ["lo5_25a.93", 0x8000, 0x7f3418bd, 0x60000, NONE]
        ["lo5_17a.33", 0x8000, 0xccf138d3, 0x68000, NONE]
        ["lo5_06a.44", 0x8000, 0xbe539b01, 0x70000, NONE]
        ["lo5_14a.22", 0x8000, 0xe63cd59e, 0x78000, NONE]
        ["lo5_30a.78", 0x8000, 0x7d3993c5, 0x80000, NONE]
        ["lo5_22a.50", 0x8000, 0xb1ed0361, 0x88000, NONE]
        ["lo5_09a.59", 0x8000, 0x953289bc, 0x90000, NONE]
        ["lo5_02a.16", 0x8000, 0x07aa32a1, 0x98000, NONE]
        ["lo5_26a.64", 0x8000, 0xa0b5c040, 0xa0000, NONE]
        ["lo5_18a.34", 0x8000, 0x89884b24, 0xa8000, NONE]
        ["lo5_05a.29", 0x8000, 0xf6b775a2, 0xb0000, NONE]
        ["lo5_13a.9", 0x8000, 0x67fbb061, 0xb8000, NONE]
        ["lo5_31a.79", 0x8000, 0xd3595292, 0xc0000, NONE]
        ["lo5_23a.51", 0x8000, 0x1487895b, 0xc8000, NONE]
        ["lo5_11a.73", 0x8000, 0x9df0b287, 0xd0000, NONE]
        ["lo5_03a.17", 0x8000, 0x7aca5d83, 0xd8000, NONE]
        ["lo5_27a.65", 0x8000, 0x119ff70a, 0xe0000, NONE]
        ["lo5_19a.35", 0x8000, 0x5aaa6a53, 0xe8000, NONE]
        ["lo5_07a.45", 0x8000, 0x313f127f, 0xf0000, NONE]
        ["lo5_15a.23", 0x8000, 0x66f9c5db, 0xf8000, NONE]
    ];
    "user1", 0x10000, 0x00, [
        ["lo4_02.109", 0x8000, 0x0832edde, 0x0, NONE]
        ["lo4_03.108", 0x8000, 0x1efac891, 0x8000, NONE]
    ];
    "user2", 0x20000, 0x00, [
        ["lo4_04a.119", 0x10000, 0x098f4151, 0x0, SKIP_1]
        ["lo4_05a.118", 0x10000, 0x3b21667c, 0x1, SKIP_1]
    ];
    "proms", 0x1800, 0x00, [
        ["lo1a.5", 0x400, 0x82391f30, 0x0, NONE]
        ["lo2a.2", 0x400, 0x2bfc6288, 0x400, NONE]
        ["lo_3.69", 0x800, 0x9d9c41a9, 0x800, NONE]
        ["lo_4.68", 0x800, 0xca4874ef, 0x1000, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&LOCKON];
