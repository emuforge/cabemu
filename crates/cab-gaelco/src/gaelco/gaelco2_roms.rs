//! ROM sets, from MAME 0.289's `src/mame/gaelco/gaelco2.cpp`.

use cab_rom::RomSetDesc;

use super::common::romset;
use super::gaelco2::DRIVER_ID;

romset! { ALIGATOR, "aligator", None, "Alligator Hunt (World, protected, checksum 2B34128B)", "1994", "Gaelco", DRIVER_ID, [320, 240, 59.1, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["1.u45", 0x80000, 0x61c47c56, 0x0, SKIP_1]
        ["2.u44", 0x80000, 0x96bc77c2, 0x1, SKIP_1]
    ];
    "gaelco_ds5002fp:sram", 0x8000, 0x00, [
        ["aligator_ds5002fp_sram.bin", 0x8000, 0x6558f215, 0x0, NONE]
    ];
    "gfx_temp", 0x1000000, 0x00, [
        ["u48", 0x400000, 0x19e03bf1, 0x0, NONE]
        ["u47", 0x400000, 0x74a5a29f, 0x400000, NONE]
        ["u50", 0x400000, 0x85daecf9, 0x800000, NONE]
        ["u49", 0x400000, 0x70a4ee0b, 0xc00000, NONE]
    ];
} }

romset! { ALIGATORUN, "aligatorun", Some("aligator"), "Alligator Hunt (unprotected, checksum F9C6891D)", "1994", "Gaelco", DRIVER_ID, [320, 240, 59.1, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["ahntu45n.040", 0x80000, 0xfc02cb2d, 0x0, SKIP_1]
        ["ahntu44n.040", 0x80000, 0x7fbea3a3, 0x1, SKIP_1]
    ];
    "gfx_temp", 0x1000000, 0x00, [
        ["u48", 0x400000, 0x19e03bf1, 0x0, NONE]
        ["u47", 0x400000, 0x74a5a29f, 0x400000, NONE]
        ["u50", 0x400000, 0x85daecf9, 0x800000, NONE]
        ["u49", 0x400000, 0x70a4ee0b, 0xc00000, NONE]
    ];
} }

romset! { TOUCHGO, "touchgo", None, "Touch and Go (World, checksum 059D0235)", "1996", "Gaelco", DRIVER_ID, [480, 240, 59.1, Horizontal], 4, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["tg_873d_56_5-2.ic56", 0x80000, 0x6d0f5c65, 0x0, SKIP_1]
        ["tg_cee8_57_5-2.ic57", 0x80000, 0x845787b5, 0x1, SKIP_1]
    ];
    "gaelco_ds5002fp:sram", 0x8000, 0x00, [
        ["touchgo_ds5002fp_sram.bin", 0x8000, 0x6a238adb, 0x0, NONE]
    ];
    "gaelco_ds5002fp:mcu:internal", 0x100, 0x00, [
        ["touchgo_scratch", 0x80, 0xf9ca54ff, 0x0, NONE]
    ];
    "gfx", 0x1400000, 0x00, [
        ["tg_ic69.ic69", 0x200000, 0x18bb12d4, 0x1000000, NONE]
    ];
    "gfx_temp", 0xc00000, 0x00, [
        ["tg_ic65.ic65", 0x400000, 0x91b89c7c, 0x0, NONE]
        ["tg_ic66.ic66", 0x200000, 0x52682953, 0x400000, NONE]
        ["tg_ic67.ic67", 0x400000, 0xc0a2ce5b, 0x800000, NONE]
    ];
} }

romset! { TOUCHGOUN, "touchgoun", Some("touchgo"), "Touch and Go (unprotected, checksum 059CC336)", "1995", "Gaelco", DRIVER_ID, [480, 240, 59.1, Horizontal], 4, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["tg_d_56_1e4b_no_dallas.ic56", 0x80000, 0xcbb87505, 0x0, SKIP_1]
        ["tg_d_57_060d_no_dallas.ic57", 0x80000, 0x36bcc7e7, 0x1, SKIP_1]
    ];
    "gfx", 0x1400000, 0x00, [
        ["tg_ic69.ic69", 0x200000, 0x18bb12d4, 0x1000000, NONE]
    ];
    "gfx_temp", 0xc00000, 0x00, [
        ["tg_ic65.ic65", 0x400000, 0x91b89c7c, 0x0, NONE]
        ["tg_ic66.ic66", 0x200000, 0x52682953, 0x400000, NONE]
        ["tg_ic67.ic67", 0x400000, 0xc0a2ce5b, 0x800000, NONE]
    ];
} }

romset! { WRALLY2, "wrally2", None, "World Rally 2: Twin Racing (version 20-07, checksum B1B8)", "1995", "Gaelco", DRIVER_ID, [384, 240, 59.1, Horizontal], 2, 2, false, true, {
    "maincpu", 0x100000, 0x00, [
        ["dallas_usa_wr-2_2_64_usa_e47e_31-7.bin", 0x80000, 0x5e6a364a, 0x0, SKIP_1]
        ["dallas_usa_wr-2_1_63_usa_c584_31-7.bin", 0x80000, 0x5c106494, 0x1, SKIP_1]
    ];
    "gaelco_ds5002fp:sram", 0x8000, 0x00, [
        ["wrally2_ds5002fp_sram_new.bin", 0x8000, 0xbcf47f69, 0x0, NONE]
    ];
    "gfx", 0xa00000, 0x00, [
        ["wr2.16d", 0x80000, 0xad26086b, 0x0, NONE]
        ["wr2.17d", 0x80000, 0xc1ec0745, 0x80000, NONE]
        ["wr2.18d", 0x80000, 0xe3617814, 0x100000, NONE]
        ["wr2.19d", 0x80000, 0x2dae988c, 0x180000, NONE]
        ["wr2.09d", 0x80000, 0x372d70c8, 0x200000, NONE]
        ["wr2.10d", 0x80000, 0x5db67eb3, 0x280000, NONE]
        ["wr2.11d", 0x80000, 0xae66b97c, 0x300000, NONE]
        ["wr2.12d", 0x80000, 0x6dbdaa95, 0x380000, NONE]
        ["wr2.01d", 0x80000, 0x753a138d, 0x400000, NONE]
        ["wr2.02d", 0x80000, 0x9c2a723c, 0x480000, NONE]
        ["wr2.20d", 0x80000, 0x4f7ade84, 0x600000, NONE]
        ["wr2.13d", 0x80000, 0xa4cd32f8, 0x680000, NONE]
        ["wr2.21d", 0x80000, 0x899b0583, 0x800000, NONE]
        ["wr2.14d", 0x80000, 0x6eb781d5, 0x880000, NONE]
    ];
} }

romset! { WRALLY2A, "wrally2a", Some("wrally2"), "World Rally 2: Twin Racing (version 26-06, checksum 3EDB, mask ROM version)", "1995", "Gaelco", DRIVER_ID, [384, 240, 59.1, Horizontal], 2, 2, false, true, {
    "maincpu", 0x100000, 0x00, [
        ["wr2_64.ic64", 0x80000, 0x4cdf4e1e, 0x0, SKIP_1]
        ["wr2_63.ic63", 0x80000, 0x94887c9f, 0x1, SKIP_1]
    ];
    "gaelco_ds5002fp:sram", 0x8000, 0x00, [
        ["wrally2_ds5002fp_sram_old.bin", 0x8000, 0xb0e25571, 0x0, NONE]
    ];
    "gfx", 0xa00000, 0x00, [
        ["wr2_ic68.ic68", 0x100000, 0x4a75ffaa, 0x800000, NONE]
    ];
    "gfx_temp", 0x600000, 0x00, [
        ["wr2_ic69.ic69", 0x400000, 0xa174d196, 0x0, NONE]
        ["wr2_ic70.ic70", 0x200000, 0x8d1e43ba, 0x400000, NONE]
    ];
} }

romset! { SNOWBOAR, "snowboar", None, "Snow Board Championship (version 2.1)", "1997", "Gaelco / OMK", DRIVER_ID, [384, 240, 59.1, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["sb.53", 0x80000, 0x4742749e, 0x0, SKIP_1]
        ["sb.55", 0x80000, 0x6ddc431f, 0x1, SKIP_1]
    ];
    "gfx", 0x1400000, 0x00, [
        ["sb.a0", 0x80000, 0xaa476e44, 0x0, NONE]
        ["sb.a1", 0x80000, 0x6bc99195, 0x80000, NONE]
        ["sb.a2", 0x80000, 0xfae2ebba, 0x100000, NONE]
        ["sb.a3", 0x80000, 0x17ed9cf8, 0x180000, NONE]
        ["sb.a4", 0x80000, 0x2ba3a5c8, 0x200000, NONE]
        ["sb.a5", 0x80000, 0xae011eb3, 0x280000, NONE]
        ["sb.b0", 0x80000, 0x96c714cd, 0x400000, NONE]
        ["sb.b1", 0x80000, 0x39a4c30c, 0x480000, NONE]
        ["sb.b2", 0x80000, 0xb58fcdd6, 0x500000, NONE]
        ["sb.b3", 0x80000, 0x96afdebf, 0x580000, NONE]
        ["sb.b4", 0x80000, 0xe62cf8df, 0x600000, NONE]
        ["sb.b5", 0x80000, 0xcaa90856, 0x680000, NONE]
        ["sb.c0", 0x80000, 0xc9d57a71, 0x800000, NONE]
        ["sb.c1", 0x80000, 0x1d14a3d4, 0x880000, NONE]
        ["sb.c2", 0x80000, 0x55026352, 0x900000, NONE]
        ["sb.c3", 0x80000, 0xd9b62dee, 0x980000, NONE]
        ["sb.d0", 0x80000, 0x7434c1ae, 0xc00000, NONE]
        ["sb.d1", 0x80000, 0xf00cc6c8, 0xc80000, NONE]
        ["sb.d2", 0x80000, 0x019f9aec, 0xd00000, NONE]
        ["sb.d3", 0x80000, 0xd05bd286, 0xd80000, NONE]
        ["sb.e0", 0x80000, 0xe6195323, 0x1000000, NONE]
        ["sb.e1", 0x80000, 0x9f38910b, 0x1080000, NONE]
        ["sb.e2", 0x80000, 0xf5948c6c, 0x1100000, NONE]
        ["sb.e3", 0x80000, 0x4baa678f, 0x1180000, NONE]
    ];
} }

romset! { SNOWBOARA, "snowboara", Some("snowboar"), "Snow Board Championship (version 2.0)", "1996", "Gaelco / OMK", DRIVER_ID, [384, 240, 59.1, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["sb_53.ic53", 0x80000, 0xe4eaefd4, 0x0, SKIP_1]
        ["sb_55.ic55", 0x80000, 0xe2476994, 0x1, SKIP_1]
    ];
    "gfx", 0x1400000, 0x00, [
        ["sb_ic43.ic43", 0x200000, 0xafce54ed, 0x1000000, NONE]
    ];
    "gfx_temp", 0xc00000, 0x00, [
        ["sb_ic44.ic44", 0x400000, 0x1bbe88bc, 0x0, NONE]
        ["sb_ic45.ic45", 0x400000, 0x373983d9, 0x400000, NONE]
        ["sb_ic46.ic46", 0x400000, 0x22e7c648, 0x800000, NONE]
    ];
} }

romset! { MANIACSQ, "maniacsq", None, "Maniac Square (unprotected, version 1.0, checksum BB73)", "1996", "Gaelco", DRIVER_ID, [320, 240, 59.1, Horizontal], 2, 1, false, false, {
    "maincpu", 0x40000, 0x00, [
        ["d8-d15.1m", 0x20000, 0x9121d1b6, 0x0, SKIP_1]
        ["d0-d7.1m", 0x20000, 0xa95cfd2a, 0x1, SKIP_1]
    ];
    "gfx", 0x280000, 0x00, [
        ["d0-d7.4m", 0x80000, 0xd8551b2f, 0x0, NONE]
        ["d8-d15.4m", 0x80000, 0xb269c427, 0x80000, NONE]
        ["d16-d23.1m", 0x20000, 0xaf4ea5e7, 0x100000, NONE]
        ["d24-d31.1m", 0x20000, 0x578c3588, 0x180000, NONE]
    ];
} }

romset! { MANIACSQA, "maniacsqa", Some("maniacsq"), "Maniac Square (protected, version 1.0, checksum DEEE)", "1996", "Gaelco", DRIVER_ID, [320, 240, 59.1, Horizontal], 2, 1, false, false, {
    "maincpu", 0x40000, 0x00, [
        ["tms27c010a.msu45", 0x20000, 0xfa44c907, 0x0, SKIP_1]
        ["tms27c010a.msu44", 0x20000, 0x42e20121, 0x1, SKIP_1]
    ];
    "gaelco_ds5002fp:sram", 0x8000, 0x00, [
        ["maniacsq_ds5002fp_sram.bin", 0x8000, 0xafe9703d, 0x0, NONE]
    ];
    "gfx", 0x280000, 0x00, [
        ["ms1", 0x80000, 0xd8551b2f, 0x0, NONE]
        ["ms2", 0x80000, 0xb269c427, 0x80000, NONE]
        ["ms3", 0x20000, 0xaf4ea5e7, 0x100000, NONE]
        ["ms4", 0x20000, 0x578c3588, 0x180000, NONE]
    ];
} }

romset! { MANIACSQS, "maniacsqs", Some("maniacsq"), "Maniac Square (unprotected, version 1.0, checksum 66B1, 960419/1 PCB)", "1996", "Gaelco", DRIVER_ID, [320, 240, 59.1, Horizontal], 2, 1, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["ms1.ic53", 0x20000, 0x911fb089, 0x0, SKIP_1]
        ["ms2.ic55", 0x20000, 0xe77a5537, 0x1, SKIP_1]
    ];
    "gfx", 0x280000, 0x00, [
        ["f0.bin", 0x80000, 0xd8551b2f, 0x0, NONE]
        ["f1.bin", 0x80000, 0xb269c427, 0x80000, NONE]
        ["f2.bin", 0x20000, 0xaf4ea5e7, 0x100000, NONE]
        ["f3.bin", 0x20000, 0x578c3588, 0x180000, NONE]
    ];
} }

romset! { BANG, "bang", None, "Bang! (version 2, checksum 140E)", "1998", "Gaelco / Bit Managers", DRIVER_ID, [320, 240, 59.1, Horizontal], 2, 1, true, false, {
    "maincpu", 0x100000, 0x00, [
        ["so_demo_bang_ic53_6ff0_15-2-99.ic53", 0x80000, 0x0de5e331, 0x0, SKIP_1]
        ["so_demo_bang_ic55_abfc_15-2-99.ic55", 0x80000, 0xb97b9d3a, 0x1, SKIP_1]
    ];
    "gfx", 0xa00000, 0x00, [
        ["ba_16_468a_27c040.ic16", 0x80000, 0xc926486c, 0x0, NONE]
        ["ba_17_08d4_27c040.ic17", 0x80000, 0x0c35aa6f, 0x80000, NONE]
        ["ba_18_0a6a_27c040.ic18", 0x80000, 0x2056b1ad, 0x100000, NONE]
        ["ba_9_1bc7_27c040.ic9", 0x80000, 0x078195dc, 0x200000, NONE]
        ["ba_10_7a6b_27c040.ic10", 0x80000, 0x06711eeb, 0x280000, NONE]
        ["ba_11_e242_27c040.ic11", 0x80000, 0x2088d15c, 0x300000, NONE]
        ["ba_1_1223_27c040.ic1", 0x80000, 0xe7b97b0f, 0x400000, NONE]
        ["ba_2_a40f_27c040.ic2", 0x80000, 0xff297a8f, 0x480000, NONE]
        ["ba_3_f69f_27c040.ic3", 0x80000, 0xd3da5d4f, 0x500000, NONE]
        ["ba_20_b854_27c040.ic20", 0x80000, 0xa1145df8, 0x600000, NONE]
        ["ba_13_754e_27c040.ic13", 0x80000, 0xfe3e8d07, 0x680000, NONE]
        ["ba_5_a760_27c040.ic5", 0x80000, 0x9bee444c, 0x700000, NONE]
        ["ba_21_2e9c_27c040.ic21", 0x80000, 0xfd93d7f2, 0x800000, NONE]
        ["ba_14_6978_27c040.ic14", 0x80000, 0x858fcbf9, 0x880000, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &ALIGATOR,
    &ALIGATORUN,
    &TOUCHGO,
    &TOUCHGOUN,
    &WRALLY2,
    &WRALLY2A,
    &SNOWBOAR,
    &SNOWBOARA,
    &MANIACSQ,
    &MANIACSQA,
    &MANIACSQS,
    &BANG,
];
