//! ROM sets, from MAME 0.289's `src/mame/gaelco/wrally.cpp`, `src/mame/gaelco/thoop2.cpp`, `src/mame/gaelco/targeth.cpp`, `src/mame/gaelco/glass.cpp`.

use cab_rom::RomSetDesc;

use super::common::romset;
use super::type1::DRIVER_ID;

romset! { WRALLY, "wrally", None, "World Rally Championship (version 1.0, checksum DE0D, 08 Nov 1993)", "1993", "Gaelco", DRIVER_ID, [368, 232, 60.0, Horizontal], 2, 2, false, true, {
    "maincpu", 0x100000, 0x00, [
        ["invers_taula_c23_coche_8-11-93_e.bin", 0x80000, 0x593189bf, 0x0, SKIP_1]
        ["invers_taula_c22_coche_8-11-93_o.bin", 0x80000, 0xaf91579b, 0x1, SKIP_1]
    ];
    "gaelco_ds5002fp:sram", 0x8000, 0x00, [
        ["wrdallas.bin", 0x8000, 0x547d1768, 0x0, NONE]
    ];
    "gfx", 0x200000, 0x00, [
        ["worldr21.i13", 0x80000, 0xb7fddb12, 0x0, SKIP_1]
        ["worldr20.i11", 0x80000, 0x58b2809a, 0x1, SKIP_1]
        ["worldr19.i09", 0x80000, 0x018b35bb, 0x100000, SKIP_1]
        ["worldr18.i07", 0x80000, 0xb37c807e, 0x100001, SKIP_1]
    ];
    "oki", 0x100000, 0x00, [
        ["worldr14.c01", 0x80000, 0xe931c2ee, 0x0, NONE]
        ["worldr15.c03", 0x80000, 0x11f0fe2c, 0x80000, NONE]
    ];
} }

romset! { THOOP2, "thoop2", None, "TH Strikes Back (non North America, version 1.0, checksum 020EB356)", "1994", "Gaelco", DRIVER_ID, [320, 240, 59.24, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["3.c23", 0x80000, 0x6cd4a8dc, 0x0, SKIP_1]
        ["2.c22", 0x80000, 0x59ba9b43, 0x1, SKIP_1]
    ];
    "gaelco_ds5002fp:sram", 0x8000, 0x00, [
        ["thoop2_ds5002fp.bin", 0x8000, 0x6881384d, 0x0, NONE]
    ];
    "gfx", 0x800000, 0x00, [
        ["th2-h8.h8", 0x400000, 0x60328a11, 0x0, NONE]
        ["th2-h12.h12", 0x400000, 0xb25c2d3e, 0x400000, NONE]
    ];
    "oki", 0x100000, 0x00, [
        ["th2-c1.c1", 0x100000, 0x8fac8c30, 0x0, NONE]
    ];
} }

romset! { TARGETH, "targeth", None, "Target Hits (ver 1.1, checksum 5152)", "1994", "Gaelco", DRIVER_ID, [336, 232, 60.0, Horizontal], 2, 1, true, false, {
    "maincpu", 0x100000, 0x00, [
        ["th2_b_c_23.c23", 0x40000, 0x840887d6, 0x0, SKIP_1]
        ["th2_b_c_22.c22", 0x40000, 0xd2435eb8, 0x1, SKIP_1]
    ];
    "gaelco_ds5002fp:sram", 0x8000, 0x00, [
        ["targeth_ds5002fp.bin", 0x8000, 0xabcdfee4, 0x0, NONE]
    ];
    "gaelco_ds5002fp:mcu:internal", 0x100, 0x00, [
        ["targeth_ds5002fp_scratch", 0x80, 0xc927bcb1, 0x0, NONE]
    ];
    "gfx", 0x200000, 0x00, [
        ["targeth.i13", 0x80000, 0xb892be24, 0x0, NONE]
        ["targeth.i11", 0x80000, 0x6797faf9, 0x80000, NONE]
        ["targeth.i9", 0x80000, 0x0e922c1c, 0x100000, NONE]
        ["targeth.i7", 0x80000, 0xd8b41000, 0x180000, NONE]
    ];
    "oki", 0x100000, 0x00, [
        ["targeth.c1", 0x80000, 0xd6c9dfbc, 0x0, NONE]
        ["targeth.c3", 0x80000, 0xd4c771df, 0x80000, NONE]
    ];
} }

romset! { GLASS, "glass", None, "Glass (ver 1.1, Break Edition, checksum 49D5E66B, Version 1994, set 1)", "1994", "OMK / Gaelco", DRIVER_ID, [368, 240, 57.42, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["europa_c23_3-2-94_3fb0 27c020.bin", 0x40000, 0xf2932dc2, 0x0, SKIP_1]
        ["europa_c22_3-2-94_a20c_27c020.bin", 0x40000, 0x165e2e01, 0x1, SKIP_1]
    ];
    "gaelco_ds5002fp:sram", 0x8000, 0x00, [
        ["glass_ds5002fp_sram.bin", 0x8000, 0x47c9df4c, 0x0, NONE]
    ];
    "gfx", 0x400000, 0x00, [
        ["h13.bin", 0x200000, 0x13ab7f31, 0x0, NONE]
        ["h11.bin", 0x200000, 0xc6ac41c8, 0x200000, NONE]
    ];
    "bmap", 0x100000, 0x00, [
        ["h9.bin", 0x100000, 0xb9492557, 0x0, NONE]
    ];
    "oki", 0x100000, 0x00, [
        ["c1.bin", 0x100000, 0xd9f075a2, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&WRALLY, &THOOP2, &TARGETH, &GLASS];
