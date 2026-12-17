//! Audited MAME `mame0289` ROM manifests for Seta/Sammy/Visco SSV arcade boards (`seta/ssv.cpp`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// SSV master pixel clock (`42.954545 MHz / 6`) over `0x1C6 x 0x106` ticks = `~60.00 Hz`.
pub const SSV_REFRESH_HZ: f64 = 42_954_545.0 / 6.0 / (0x1C6 as f64 * 0x106 as f64);

const fn ssv_screen(width: u32, height: u32, orientation: Orientation) -> ScreenSpec {
    ScreenSpec { width, height, refresh_hz: SSV_REFRESH_HZ, orientation }
}

const F_NONE: RomFlags = RomFlags::NONE;
const F_SWAP16: RomFlags = RomFlags::SWAP_16;
const F_SKIP1: RomFlags = RomFlags::SKIP_1;
const F_SKIP3: RomFlags = RomFlags::SKIP_3;

// ============================================================================
// Change Air Blade (cairblad)
// ============================================================================

static CAIRBLAD_MAIN: [RomEntry; 1] = [RomEntry {
    name: "ac1810e0.u32",
    size: 0x20_0000,
    crc32: 0x13a0_b4c2,
    offset: 0x00_0000,
    flags: F_NONE,
}];

static CAIRBLAD_SPR: [RomEntry; 6] = [
    RomEntry {
        name: "ac1801m0.u6",
        size: 0x40_0000,
        crc32: 0x1b2b_6943,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1802m0.u9",
        size: 0x40_0000,
        crc32: 0xe053_b087,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1803m0.u7",
        size: 0x40_0000,
        crc32: 0x4548_4866,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1804m0.u10",
        size: 0x40_0000,
        crc32: 0x5e0b_2285,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1805m0.u8",
        size: 0x40_0000,
        crc32: 0x1977_1f43,
        offset: 0x100_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1806m0.u11",
        size: 0x40_0000,
        crc32: 0x816b_97dc,
        offset: 0x140_0000,
        flags: F_NONE,
    },
];

static CAIRBLAD_SND0: [RomEntry; 1] = [RomEntry {
    name: "ac1410m0.u41",
    size: 0x40_0000,
    crc32: 0xecf1_f255,
    offset: 0x00_0000,
    flags: F_SWAP16,
}];

static CAIRBLAD_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: &CAIRBLAD_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x200_0000, fill_byte: 0, entries: &CAIRBLAD_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &CAIRBLAD_SND0,
    },
];

// ============================================================================
// Drift Out '94 (drifto94)
// ============================================================================

static ST010_ENTRIES: [RomEntry; 1] =
    [RomEntry { name: "st010.bin", size: 0x1_1000, crc32: 0xaa11_ee2d, offset: 0, flags: F_NONE }];

static DRIFTO94_MAIN: [RomEntry; 5] = [
    RomEntry {
        name: "vg003-19.u26",
        size: 0x20_0000,
        crc32: 0x238e_5e2b,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "visco-37.u37",
        size: 0x08_0000,
        crc32: 0x78fa_3ccb,
        offset: 0x20_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "visco-37.u37",
        size: 0x08_0000,
        crc32: 0x78fa_3ccb,
        offset: 0x30_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "visco-33.u33",
        size: 0x08_0000,
        crc32: 0x8835_1146,
        offset: 0x20_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "visco-33.u33",
        size: 0x08_0000,
        crc32: 0x8835_1146,
        offset: 0x30_0001,
        flags: F_SKIP1,
    },
];

static DRIFTO94_SPR: [RomEntry; 16] = [
    RomEntry {
        name: "vg003-01.a0",
        size: 0x20_0000,
        crc32: 0x2812_aa1a,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-05.a1",
        size: 0x20_0000,
        crc32: 0x1a1d_d910,
        offset: 0x020_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-09.a2",
        size: 0x20_0000,
        crc32: 0x198f_1c06,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-13.a3",
        size: 0x20_0000,
        crc32: 0xb45b_2267,
        offset: 0x060_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-02.b0",
        size: 0x20_0000,
        crc32: 0xd740_2027,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-06.b1",
        size: 0x20_0000,
        crc32: 0x518c_509f,
        offset: 0x0a0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-10.b2",
        size: 0x20_0000,
        crc32: 0xc1ee_9d8b,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-14.b3",
        size: 0x20_0000,
        crc32: 0x645b_672b,
        offset: 0x0e0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-03.c0",
        size: 0x20_0000,
        crc32: 0x1ca7_163d,
        offset: 0x100_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-07.c1",
        size: 0x20_0000,
        crc32: 0x2ff1_13bb,
        offset: 0x120_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-11.c2",
        size: 0x20_0000,
        crc32: 0xf924_b105,
        offset: 0x140_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-15.c3",
        size: 0x20_0000,
        crc32: 0x8362_3b01,
        offset: 0x160_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-04.d0",
        size: 0x20_0000,
        crc32: 0x6be9_bc62,
        offset: 0x180_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-08.d1",
        size: 0x20_0000,
        crc32: 0xa711_3cdb,
        offset: 0x1a0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-12.d2",
        size: 0x20_0000,
        crc32: 0xac0f_d855,
        offset: 0x1c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg003-16.d3",
        size: 0x20_0000,
        crc32: 0x1a5f_d312,
        offset: 0x1e0_0000,
        flags: F_NONE,
    },
];

static DRIFTO94_SND0: [RomEntry; 1] = [RomEntry {
    name: "vg003-17.u22",
    size: 0x20_0000,
    crc32: 0x6f92_94ce,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static DRIFTO94_SND1: [RomEntry; 1] = [RomEntry {
    name: "vg003-18.u15",
    size: 0x20_0000,
    crc32: 0x511b_3e93,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static DRIFTO94_REGIONS: [RomRegionDesc; 5] = [
    RomRegionDesc { name: "maincpu", total_size: 0x40_0000, fill_byte: 0, entries: &DRIFTO94_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x200_0000, fill_byte: 0, entries: &DRIFTO94_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &DRIFTO94_SND0,
    },
    RomRegionDesc {
        name: "ensoniq.1",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &DRIFTO94_SND1,
    },
    RomRegionDesc { name: "st010", total_size: 0x1_1000, fill_byte: 0, entries: &ST010_ENTRIES },
];

// ============================================================================
// Eagle Shot Golf (eaglshot, eaglshotj)
// ============================================================================

static EAGLSHOT_MAIN: [RomEntry; 2] = [
    RomEntry {
        name: "si003-09.u18",
        size: 0x08_0000,
        crc32: 0x219c_71ce,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "si003-10.u20",
        size: 0x08_0000,
        crc32: 0xc887_2e48,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
];

static EAGLSHOTJ_MAIN: [RomEntry; 2] = [
    RomEntry {
        name: "sammygolf.u18",
        size: 0x08_0000,
        crc32: 0xb6d6_869c,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "sammygolf.u20",
        size: 0x08_0000,
        crc32: 0xc887_2e48,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
];

static EAGLSHOT_GFXDATA: [RomEntry; 6] = [
    RomEntry {
        name: "si003-01.u13",
        size: 0x20_0000,
        crc32: 0xd7df_0d52,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si003-02.u12",
        size: 0x20_0000,
        crc32: 0x92b4_d50d,
        offset: 0x020_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si003-03.u11",
        size: 0x20_0000,
        crc32: 0x6ede_4012,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si003-04.u10",
        size: 0x20_0000,
        crc32: 0x4c65_d1a1,
        offset: 0x060_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si003-05.u30",
        size: 0x20_0000,
        crc32: 0xdaf5_2d56,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si003-06.u31",
        size: 0x20_0000,
        crc32: 0x449f_9ae5,
        offset: 0x0a0_0000,
        flags: F_NONE,
    },
];

static EAGLSHOT_SND: [RomEntry; 2] = [
    RomEntry {
        name: "si003-07.u23",
        size: 0x20_0000,
        crc32: 0x8167_9fd6,
        offset: 0x00_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "si003-08.u24",
        size: 0x20_0000,
        crc32: 0xd012_2ba2,
        offset: 0x20_0000,
        flags: F_SWAP16,
    },
];

static EAGLSHOT_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: &EAGLSHOT_MAIN },
    RomRegionDesc {
        name: "gfxdata",
        total_size: 0xe0_0000,
        fill_byte: 0xFF,
        entries: &EAGLSHOT_GFXDATA,
    },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &EAGLSHOT_SND,
    },
];

static EAGLSHOTJ_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0,
        entries: &EAGLSHOTJ_MAIN,
    },
    RomRegionDesc {
        name: "gfxdata",
        total_size: 0xe0_0000,
        fill_byte: 0xFF,
        entries: &EAGLSHOT_GFXDATA,
    },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &EAGLSHOT_SND,
    },
];

// ============================================================================
// Mahjong Hyper Reaction (hypreact) & Hyper Reaction 2 (hypreac2)
// ============================================================================

static HYPREACT_MAIN: [RomEntry; 2] = [
    RomEntry {
        name: "s14-1-02.u2",
        size: 0x08_0000,
        crc32: 0xd90a_383c,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "s14-1-01.u1",
        size: 0x08_0000,
        crc32: 0x8048_1401,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
];

static HYPREACT_SPR: [RomEntry; 9] = [
    RomEntry {
        name: "s14-1-07.u7",
        size: 0x20_0000,
        crc32: 0x6c42_9fd0,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s14-1-05.u13",
        size: 0x20_0000,
        crc32: 0x2ff7_2f98,
        offset: 0x020_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s14-1-06.u10",
        size: 0x20_0000,
        crc32: 0xf470_ec42,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s14-1-10.u6",
        size: 0x20_0000,
        crc32: 0xfdd7_06ba,
        offset: 0x060_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s14-1-08.u12",
        size: 0x20_0000,
        crc32: 0x5bb9_bb0d,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s14-1-09.u9",
        size: 0x20_0000,
        crc32: 0xd1dd_a65f,
        offset: 0x0a0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s14-1-13.u8",
        size: 0x20_0000,
        crc32: 0x971c_af11,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s14-1-11.u14",
        size: 0x20_0000,
        crc32: 0x6d8e_7bae,
        offset: 0x0e0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s14-1-12.u11",
        size: 0x20_0000,
        crc32: 0x233a_8e23,
        offset: 0x100_0000,
        flags: F_NONE,
    },
];

static HYPREACT_SND2: [RomEntry; 2] = [
    RomEntry {
        name: "s14-1-04.u4",
        size: 0x20_0000,
        crc32: 0xa595_5336,
        offset: 0x00_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "s14-1-03.u5",
        size: 0x20_0000,
        crc32: 0x283a_6ec2,
        offset: 0x20_0000,
        flags: F_SWAP16,
    },
];

static HYPREACT_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: &HYPREACT_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x180_0000, fill_byte: 0, entries: &HYPREACT_SPR },
    RomRegionDesc {
        name: "ensoniq.2",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &HYPREACT_SND2,
    },
];

static HYPREAC2_MAIN: [RomEntry; 4] = [
    RomEntry {
        name: "u2.bin",
        size: 0x08_0000,
        crc32: 0x05c9_3266,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "u1.bin",
        size: 0x08_0000,
        crc32: 0x80cf_9e59,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "u47.bin",
        size: 0x08_0000,
        crc32: 0xa3e9_bfee,
        offset: 0x10_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "u46.bin",
        size: 0x08_0000,
        crc32: 0x68c4_1235,
        offset: 0x10_0001,
        flags: F_SKIP1,
    },
];

static HYPREAC2_SPR: [RomEntry; 9] = [
    RomEntry {
        name: "s16-1-16.u6",
        size: 0x40_0000,
        crc32: 0xb308_ac34,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s16-1-15.u9",
        size: 0x40_0000,
        crc32: 0x2c8e_381e,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s16-1-14.u12",
        size: 0x20_0000,
        crc32: 0xafe9_d187,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s16-1-10.u7",
        size: 0x40_0000,
        crc32: 0x86a1_0cbd,
        offset: 0x0a0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s16-1-09.u10",
        size: 0x40_0000,
        crc32: 0x6b8e_4d92,
        offset: 0x0e0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s16-1-08.u13",
        size: 0x20_0000,
        crc32: 0xb355_f45d,
        offset: 0x120_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s16-1-13.u8",
        size: 0x40_0000,
        crc32: 0x8986_9af2,
        offset: 0x140_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s16-1-12.u11",
        size: 0x40_0000,
        crc32: 0x87d9_c748,
        offset: 0x180_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s16-1-11.u14",
        size: 0x20_0000,
        crc32: 0x70b3_c0a0,
        offset: 0x1c0_0000,
        flags: F_NONE,
    },
];

static HYPREAC2_SND0: [RomEntry; 1] = [RomEntry {
    name: "s16-1-06.u41",
    size: 0x40_0000,
    crc32: 0x626e_8a81,
    offset: 0x00_0000,
    flags: F_SWAP16,
}];

static HYPREAC2_SND1: [RomEntry; 1] = [RomEntry {
    name: "s16-1-07.u42",
    size: 0x40_0000,
    crc32: 0x42bc_b41b,
    offset: 0x20_0000,
    flags: F_SWAP16,
}];

static HYPREAC2_SND2: [RomEntry; 1] = [RomEntry {
    name: "s16-1-07.u42",
    size: 0x40_0000,
    crc32: 0x42bc_b41b,
    offset: 0x00_0000,
    flags: F_SWAP16,
}];

static HYPREAC2_REGIONS: [RomRegionDesc; 5] = [
    RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: &HYPREAC2_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x280_0000, fill_byte: 0, entries: &HYPREAC2_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &HYPREAC2_SND0,
    },
    RomRegionDesc {
        name: "ensoniq.1",
        total_size: 0x60_0000,
        fill_byte: 0,
        entries: &HYPREAC2_SND1,
    },
    RomRegionDesc {
        name: "ensoniq.2",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &HYPREAC2_SND2,
    },
];

// ============================================================================
// JangJang Shimasho 1 & 2 (janjans1, janjans2) & Koi Koi Shimasho 2 (koikois2)
// ============================================================================

static JANJANS1_MAIN: [RomEntry; 5] = [
    RomEntry {
        name: "jj1-data.bin",
        size: 0x20_0000,
        crc32: 0x6734_537e,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jj1-prol.bin",
        size: 0x08_0000,
        crc32: 0x4231_d928,
        offset: 0x20_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "jj1-prol.bin",
        size: 0x08_0000,
        crc32: 0x4231_d928,
        offset: 0x30_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "jj1-proh.bin",
        size: 0x08_0000,
        crc32: 0x6513_83c6,
        offset: 0x20_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "jj1-proh.bin",
        size: 0x08_0000,
        crc32: 0x6513_83c6,
        offset: 0x30_0001,
        flags: F_SKIP1,
    },
];

static JANJANS1_SPR: [RomEntry; 12] = [
    RomEntry {
        name: "jj1-a0.bin",
        size: 0x40_0000,
        crc32: 0x39bb_bc46,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jj1-a1.bin",
        size: 0x40_0000,
        crc32: 0x2602_0133,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jj1-a2.bin",
        size: 0x20_0000,
        crc32: 0xe993_251e,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jj1-b0.bin",
        size: 0x40_0000,
        crc32: 0x8ee6_6b0a,
        offset: 0x0a0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jj1-b1.bin",
        size: 0x40_0000,
        crc32: 0x0487_19b3,
        offset: 0x0e0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jj1-b2.bin",
        size: 0x20_0000,
        crc32: 0x6e95_af3f,
        offset: 0x120_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jj1-c0.bin",
        size: 0x40_0000,
        crc32: 0x9df2_8afc,
        offset: 0x140_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jj1-c1.bin",
        size: 0x40_0000,
        crc32: 0xeb47_0ed3,
        offset: 0x180_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jj1-c2.bin",
        size: 0x20_0000,
        crc32: 0xaaf7_2c2d,
        offset: 0x1c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jj1-d0.bin",
        size: 0x40_0000,
        crc32: 0x2b3b_d591,
        offset: 0x1e0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jj1-d1.bin",
        size: 0x40_0000,
        crc32: 0xf24c_0d36,
        offset: 0x220_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jj1-d2.bin",
        size: 0x20_0000,
        crc32: 0x481b_3be8,
        offset: 0x260_0000,
        flags: F_NONE,
    },
];

static JANJANS1_SND0: [RomEntry; 1] = [RomEntry {
    name: "jj1-snd0.bin",
    size: 0x20_0000,
    crc32: 0x4f7d_620a,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static JANJANS1_SND1: [RomEntry; 1] = [RomEntry {
    name: "jj1-snd1.bin",
    size: 0x20_0000,
    crc32: 0x9b3a_7ae5,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static JANJANS1_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x40_0000, fill_byte: 0, entries: &JANJANS1_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x280_0000, fill_byte: 0, entries: &JANJANS1_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &JANJANS1_SND0,
    },
    RomRegionDesc {
        name: "ensoniq.1",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &JANJANS1_SND1,
    },
];

static JANJANS2_MAIN: [RomEntry; 5] = [
    RomEntry {
        name: "jan2-dat.u28",
        size: 0x20_0000,
        crc32: 0x0c9c_62bf,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jan2-prol.u26",
        size: 0x08_0000,
        crc32: 0x758a_7249,
        offset: 0x20_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "jan2-prol.u26",
        size: 0x08_0000,
        crc32: 0x758a_7249,
        offset: 0x30_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "jan2-proh.u27",
        size: 0x08_0000,
        crc32: 0xfcd5_da62,
        offset: 0x20_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "jan2-proh.u27",
        size: 0x08_0000,
        crc32: 0xfcd5_da62,
        offset: 0x30_0001,
        flags: F_SKIP1,
    },
];

static JANJANS2_SPR: [RomEntry; 8] = [
    RomEntry {
        name: "jan2-a0.u13",
        size: 0x40_0000,
        crc32: 0x3786_9bea,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jan2-a1.u14",
        size: 0x40_0000,
        crc32: 0x8189_e74f,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jan2-b0.u16",
        size: 0x40_0000,
        crc32: 0x1987_7c5c,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jan2-b1.u17",
        size: 0x40_0000,
        crc32: 0x8d0f_7190,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jan2-c0.u21",
        size: 0x40_0000,
        crc32: 0x8bdf_f3d5,
        offset: 0x100_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jan2-c1.u22",
        size: 0x40_0000,
        crc32: 0xf7ea_5934,
        offset: 0x140_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jan2-d0.u34",
        size: 0x40_0000,
        crc32: 0x479f_db54,
        offset: 0x180_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jan2-d1.u35",
        size: 0x40_0000,
        crc32: 0xc014_8895,
        offset: 0x1c0_0000,
        flags: F_NONE,
    },
];

static JANJANS2_SND0: [RomEntry; 1] = [RomEntry {
    name: "jan2-snd0.u29",
    size: 0x20_0000,
    crc32: 0x22cc_054e,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static JANJANS2_SND1: [RomEntry; 1] = [RomEntry {
    name: "jan2-snd1.u33",
    size: 0x20_0000,
    crc32: 0xcbca_c4a6,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static JANJANS2_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x40_0000, fill_byte: 0, entries: &JANJANS2_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x200_0000, fill_byte: 0, entries: &JANJANS2_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &JANJANS2_SND0,
    },
    RomRegionDesc {
        name: "ensoniq.1",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &JANJANS2_SND1,
    },
];

static KOIKOIS2_MAIN: [RomEntry; 4] = [
    RomEntry {
        name: "u26.bin",
        size: 0x08_0000,
        crc32: 0x4be9_37a1,
        offset: 0x20_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "u26.bin",
        size: 0x08_0000,
        crc32: 0x4be9_37a1,
        offset: 0x30_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "u27.bin",
        size: 0x08_0000,
        crc32: 0x25f3_9d93,
        offset: 0x20_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "u27.bin",
        size: 0x08_0000,
        crc32: 0x25f3_9d93,
        offset: 0x30_0001,
        flags: F_SKIP1,
    },
];

static KOIKOIS2_SPR: [RomEntry; 8] = [
    RomEntry {
        name: "kk2-a0.bin",
        size: 0x40_0000,
        crc32: 0xb94b_76c2,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "kk2-a1.bin",
        size: 0x20_0000,
        crc32: 0xa7c9_9f56,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "kk2-b0.bin",
        size: 0x40_0000,
        crc32: 0x4d02_8972,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "kk2-b1.bin",
        size: 0x20_0000,
        crc32: 0x778e_c9fb,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "kk2-c0.bin",
        size: 0x40_0000,
        crc32: 0x34b6_99d9,
        offset: 0x100_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "kk2-c1.bin",
        size: 0x20_0000,
        crc32: 0xab45_1e88,
        offset: 0x140_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "kk2-d0.bin",
        size: 0x40_0000,
        crc32: 0x0e30_05a4,
        offset: 0x180_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "kk2-d1.bin",
        size: 0x20_0000,
        crc32: 0x17a0_2252,
        offset: 0x1c0_0000,
        flags: F_NONE,
    },
];

static KOIKOIS2_SND0: [RomEntry; 1] = [RomEntry {
    name: "kk2_snd0.bin",
    size: 0x20_0000,
    crc32: 0xb27e_aa94,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static KOIKOIS2_SND1: [RomEntry; 1] = [RomEntry {
    name: "kk2_snd1.bin",
    size: 0x20_0000,
    crc32: 0xe5a9_63e1,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static KOIKOIS2_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x40_0000, fill_byte: 0, entries: &KOIKOIS2_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x200_0000, fill_byte: 0, entries: &KOIKOIS2_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &KOIKOIS2_SND0,
    },
    RomRegionDesc {
        name: "ensoniq.1",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &KOIKOIS2_SND1,
    },
];

// ============================================================================
// Joryuu Syougi Kyoushitsu (jsk)
// ============================================================================

static JSK_MAIN: [RomEntry; 2] = [
    RomEntry {
        name: "jsk-u72.bin",
        size: 0x08_0000,
        crc32: 0xdb6b_2554,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "jsk-u71.bin",
        size: 0x08_0000,
        crc32: 0xf677_4fba,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
];

static JSK_SUB: [RomEntry; 4] = [
    RomEntry {
        name: "jsk-u52.bin",
        size: 0x02_0000,
        crc32: 0xb11a_ef0c,
        offset: 0x00_0000,
        flags: F_SKIP3,
    },
    RomEntry {
        name: "jsk-u38.bin",
        size: 0x02_0000,
        crc32: 0x8e5c_0de3,
        offset: 0x00_0001,
        flags: F_SKIP3,
    },
    RomEntry {
        name: "jsk-u24.bin",
        size: 0x02_0000,
        crc32: 0x1fa6_e156,
        offset: 0x00_0002,
        flags: F_SKIP3,
    },
    RomEntry {
        name: "jsk-u4.bin",
        size: 0x02_0000,
        crc32: 0xec22_fb41,
        offset: 0x00_0003,
        flags: F_SKIP3,
    },
];

static JSK_SPR: [RomEntry; 4] = [
    RomEntry {
        name: "jsk-a0.bin",
        size: 0x40_0000,
        crc32: 0x1898_1a19,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jsk-b0.bin",
        size: 0x40_0000,
        crc32: 0xf6df_0ff9,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jsk-c0.bin",
        size: 0x40_0000,
        crc32: 0xb828_2939,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "jsk-d0.bin",
        size: 0x40_0000,
        crc32: 0xfc73_3e0c,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
];

static JSK_SND0: [RomEntry; 1] = [RomEntry {
    name: "jsk-s0.u65",
    size: 0x20_0000,
    crc32: 0x8d1a_9aeb,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static JSK_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: &JSK_MAIN },
    RomRegionDesc { name: "sub", total_size: 0x08_0000, fill_byte: 0, entries: &JSK_SUB },
    RomRegionDesc { name: "sprites", total_size: 0x100_0000, fill_byte: 0, entries: &JSK_SPR },
    RomRegionDesc { name: "ensoniq.0", total_size: 0x40_0000, fill_byte: 0, entries: &JSK_SND0 },
];

// ============================================================================
// Keith & Lucy (keithlcy) & Pastel Island (pastelis)
// ============================================================================

static KEITHLCY_MAIN: [RomEntry; 3] = [
    RomEntry {
        name: "vg002-07.u28",
        size: 0x10_0000,
        crc32: 0x57f8_0ff5,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "kl-p0l.u26",
        size: 0x08_0000,
        crc32: 0xd7b1_77fb,
        offset: 0x10_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "kl-p0h.u27",
        size: 0x08_0000,
        crc32: 0x9de7_add4,
        offset: 0x10_0001,
        flags: F_SKIP1,
    },
];

static KEITHLCY_SPR: [RomEntry; 4] = [
    RomEntry {
        name: "vg002-01.u13",
        size: 0x20_0000,
        crc32: 0xb44d_85b2,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg002-02.u16",
        size: 0x20_0000,
        crc32: 0xaa05_fd14,
        offset: 0x20_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg002-03.u21",
        size: 0x20_0000,
        crc32: 0x299a_8a7d,
        offset: 0x40_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg002-04.u34",
        size: 0x20_0000,
        crc32: 0xd363_3f9b,
        offset: 0x60_0000,
        flags: F_NONE,
    },
];

static KEITHLCY_SND0: [RomEntry; 2] = [
    RomEntry {
        name: "vg002-05.u29",
        size: 0x20_0000,
        crc32: 0x66ae_cd79,
        offset: 0x00_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "vg002-06.u33",
        size: 0x20_0000,
        crc32: 0x75d8_c8ea,
        offset: 0x20_0000,
        flags: F_SWAP16,
    },
];

static KEITHLCY_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: &KEITHLCY_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x80_0000, fill_byte: 0, entries: &KEITHLCY_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &KEITHLCY_SND0,
    },
];

static PASTELIS_MAIN: [RomEntry; 3] = [
    RomEntry {
        name: "data.u28",
        size: 0x20_0000,
        crc32: 0xe71d_cc02,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "prg_l.u26",
        size: 0x08_0000,
        crc32: 0x96c9_d4d7,
        offset: 0x10_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "prg_h.u27",
        size: 0x08_0000,
        crc32: 0xa513_733b,
        offset: 0x10_0001,
        flags: F_SKIP1,
    },
];

static PASTELIS_SPR: [RomEntry; 8] = [
    RomEntry {
        name: "a0.u13",
        size: 0x20_0000,
        crc32: 0x6168_8d29,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "a1.u14",
        size: 0x08_0000,
        crc32: 0xd38b_9805,
        offset: 0x020_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "b0.u16",
        size: 0x20_0000,
        crc32: 0xfc93_f7bb,
        offset: 0x028_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "b1.u17",
        size: 0x08_0000,
        crc32: 0xb85f_4933,
        offset: 0x048_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "c0.u21",
        size: 0x20_0000,
        crc32: 0x7128_bc51,
        offset: 0x050_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "c1.u22",
        size: 0x08_0000,
        crc32: 0x2462_206b,
        offset: 0x070_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "d0.u34",
        size: 0x20_0000,
        crc32: 0x4f79_415a,
        offset: 0x078_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "d1.u35",
        size: 0x08_0000,
        crc32: 0xd3c7_5994,
        offset: 0x098_0000,
        flags: F_NONE,
    },
];

static PASTELIS_SND0: [RomEntry; 2] = [
    RomEntry {
        name: "snd_0.u29",
        size: 0x20_0000,
        crc32: 0x8bc0_dde9,
        offset: 0x00_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "snd_1.u33",
        size: 0x20_0000,
        crc32: 0xf958_e0ea,
        offset: 0x20_0000,
        flags: F_SWAP16,
    },
];

static PASTELIS_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x40_0000, fill_byte: 0, entries: &PASTELIS_MAIN },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xa0_0000,
        fill_byte: 0xFF,
        entries: &PASTELIS_SPR,
    },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &PASTELIS_SND0,
    },
];

// ============================================================================
// Meosis Magic (meosism), Monster Slider (mslider), Ryorioh (ryorioh)
// ============================================================================

static MEOSISM_MAIN: [RomEntry; 2] = [
    RomEntry {
        name: "s15-2-2.u47",
        size: 0x08_0000,
        crc32: 0x2ab0_373f,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "s15-2-1.u46",
        size: 0x08_0000,
        crc32: 0xa4bc_e148,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
];

static MEOSISM_SPR: [RomEntry; 4] = [
    RomEntry {
        name: "s15-1-7.u7",
        size: 0x20_0000,
        crc32: 0xec50_23cb,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s15-1-8.u6",
        size: 0x20_0000,
        crc32: 0xf04b_0836,
        offset: 0x20_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s15-1-5.u9",
        size: 0x20_0000,
        crc32: 0xc041_4b97,
        offset: 0x40_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s15-1-6.u8",
        size: 0x20_0000,
        crc32: 0xd721_aeb6,
        offset: 0x60_0000,
        flags: F_NONE,
    },
];

static MEOSISM_SND2: [RomEntry; 2] = [
    RomEntry {
        name: "s15-1-4.u45",
        size: 0x20_0000,
        crc32: 0x0c67_38a7,
        offset: 0x00_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "s15-1-3.u43",
        size: 0x20_0000,
        crc32: 0xd7e8_3178,
        offset: 0x20_0000,
        flags: F_SWAP16,
    },
];

static MEOSISM_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: &MEOSISM_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x80_0000, fill_byte: 0, entries: &MEOSISM_SPR },
    RomRegionDesc {
        name: "ensoniq.2",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &MEOSISM_SND2,
    },
];

static MSLIDER_MAIN: [RomEntry; 2] = [
    RomEntry {
        name: "ms-pl.bin",
        size: 0x08_0000,
        crc32: 0x70b2_a05d,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "ms-ph.bin",
        size: 0x08_0000,
        crc32: 0x34a6_4e9f,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
];

static MSLIDER_SPR: [RomEntry; 6] = [
    RomEntry {
        name: "ms-a0.bin",
        size: 0x20_0000,
        crc32: 0x7ed3_8ccc,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ms-a1.bin",
        size: 0x08_0000,
        crc32: 0x83f5_995f,
        offset: 0x20_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ms-b0.bin",
        size: 0x20_0000,
        crc32: 0xfaa0_76e1,
        offset: 0x28_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ms-b1.bin",
        size: 0x08_0000,
        crc32: 0xef97_48db,
        offset: 0x48_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ms-c0.bin",
        size: 0x20_0000,
        crc32: 0xf9d3_e052,
        offset: 0x50_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ms-c1.bin",
        size: 0x08_0000,
        crc32: 0x7f91_0c5a,
        offset: 0x70_0000,
        flags: F_NONE,
    },
];

static MSLIDER_SND0: [RomEntry; 2] = [
    RomEntry {
        name: "ms-snd0.bin",
        size: 0x20_0000,
        crc32: 0xcda6_e3a5,
        offset: 0x00_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "ms-snd1.bin",
        size: 0x20_0000,
        crc32: 0x8f48_4b35,
        offset: 0x20_0000,
        flags: F_SWAP16,
    },
];

static MSLIDER_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: &MSLIDER_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0xa0_0000, fill_byte: 0, entries: &MSLIDER_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &MSLIDER_SND0,
    },
];

static RYORIOH_MAIN: [RomEntry; 5] = [
    RomEntry {
        name: "ryorioh.dat",
        size: 0x20_0000,
        crc32: 0xd133_5a6a,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ryorioh.l",
        size: 0x08_0000,
        crc32: 0x9ad6_0e7d,
        offset: 0x20_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "ryorioh.l",
        size: 0x08_0000,
        crc32: 0x9ad6_0e7d,
        offset: 0x30_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "ryorioh.h",
        size: 0x08_0000,
        crc32: 0x0655_fcff,
        offset: 0x20_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "ryorioh.h",
        size: 0x08_0000,
        crc32: 0x0655_fcff,
        offset: 0x30_0001,
        flags: F_SKIP1,
    },
];

static RYORIOH_SPR: [RomEntry; 8] = [
    RomEntry {
        name: "ryorioh.a0",
        size: 0x40_0000,
        crc32: 0xf76e_e003,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ryorioh.a1",
        size: 0x40_0000,
        crc32: 0xca44_d66d,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ryorioh.b0",
        size: 0x40_0000,
        crc32: 0xdaa1_34f4,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ryorioh.b1",
        size: 0x40_0000,
        crc32: 0x7611_697c,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ryorioh.c0",
        size: 0x40_0000,
        crc32: 0x20eb_49cf,
        offset: 0x100_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ryorioh.c1",
        size: 0x40_0000,
        crc32: 0x1370_c75e,
        offset: 0x140_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ryorioh.d0",
        size: 0x40_0000,
        crc32: 0xffa1_4ef1,
        offset: 0x180_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ryorioh.d1",
        size: 0x40_0000,
        crc32: 0xae60_55e8,
        offset: 0x1c0_0000,
        flags: F_NONE,
    },
];

static RYORIOH_SND0: [RomEntry; 1] = [RomEntry {
    name: "ryorioh.snd",
    size: 0x20_0000,
    crc32: 0x7bd3_8b76,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static RYORIOH_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x40_0000, fill_byte: 0, entries: &RYORIOH_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x200_0000, fill_byte: 0, entries: &RYORIOH_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &RYORIOH_SND0,
    },
];

// ============================================================================
// Super Real Mahjong PIV (srmp4, srmp4o) & P7 (srmp7)
// ============================================================================

static SRMP4_MAIN: [RomEntry; 2] = [
    RomEntry {
        name: "sx001-14.prl",
        size: 0x08_0000,
        crc32: 0x19aa_f46e,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "sx001-15.prh",
        size: 0x08_0000,
        crc32: 0xdbd3_1399,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
];

static SRMP4O_MAIN: [RomEntry; 2] = [
    RomEntry {
        name: "sx001-11.prl",
        size: 0x08_0000,
        crc32: 0xdede_3e64,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "sx001-12.prh",
        size: 0x08_0000,
        crc32: 0x739c_53c3,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
];

static SRMP4_SPR: [RomEntry; 9] = [
    RomEntry {
        name: "sx001-01.a0",
        size: 0x20_0000,
        crc32: 0x94ee_9203,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx001-04.a1",
        size: 0x20_0000,
        crc32: 0x38c9_c49a,
        offset: 0x020_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx001-07.a2",
        size: 0x20_0000,
        crc32: 0xee66_021e,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx001-02.b0",
        size: 0x20_0000,
        crc32: 0xadff_b598,
        offset: 0x060_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx001-05.b1",
        size: 0x20_0000,
        crc32: 0x4c40_0a38,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx001-08.b2",
        size: 0x20_0000,
        crc32: 0x36ef_d52c,
        offset: 0x0a0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx001-03.c0",
        size: 0x20_0000,
        crc32: 0x4336_b037,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx001-06.c1",
        size: 0x20_0000,
        crc32: 0x6fe7_229e,
        offset: 0x0e0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx001-09.c2",
        size: 0x20_0000,
        crc32: 0x91dd_8218,
        offset: 0x100_0000,
        flags: F_NONE,
    },
];

static SRMP4_SND0: [RomEntry; 2] = [
    RomEntry {
        name: "sx001-10.sd0",
        size: 0x20_0000,
        crc32: 0x4540_9ef1,
        offset: 0x00_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "sx001-10.sd0",
        size: 0x20_0000,
        crc32: 0x4540_9ef1,
        offset: 0x20_0000,
        flags: F_SWAP16,
    },
];

static SRMP4_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: &SRMP4_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x180_0000, fill_byte: 0, entries: &SRMP4_SPR },
    RomRegionDesc { name: "ensoniq.0", total_size: 0x40_0000, fill_byte: 0, entries: &SRMP4_SND0 },
];

static SRMP4O_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: &SRMP4O_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x180_0000, fill_byte: 0, entries: &SRMP4_SPR },
    RomRegionDesc { name: "ensoniq.0", total_size: 0x40_0000, fill_byte: 0, entries: &SRMP4_SND0 },
];

static SRMP7_MAIN: [RomEntry; 5] = [
    RomEntry {
        name: "sx015-10.dat",
        size: 0x20_0000,
        crc32: 0xfad3_ac6a,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-07.pr0",
        size: 0x08_0000,
        crc32: 0x08d7_f841,
        offset: 0x20_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "sx015-07.pr0",
        size: 0x08_0000,
        crc32: 0x08d7_f841,
        offset: 0x30_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "sx015-08.pr1",
        size: 0x08_0000,
        crc32: 0x9030_7825,
        offset: 0x20_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "sx015-08.pr1",
        size: 0x08_0000,
        crc32: 0x9030_7825,
        offset: 0x30_0001,
        flags: F_SKIP1,
    },
];

static SRMP7_SPR: [RomEntry; 16] = [
    RomEntry {
        name: "sx015-26.a0",
        size: 0x40_0000,
        crc32: 0xa997_be9d,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-25.a1",
        size: 0x40_0000,
        crc32: 0x29ac_4211,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-24.a2",
        size: 0x40_0000,
        crc32: 0xb8fe_a3da,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-23.a3",
        size: 0x40_0000,
        crc32: 0x9ec0_b81e,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-22.b0",
        size: 0x40_0000,
        crc32: 0x62c3_df07,
        offset: 0x100_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-21.b1",
        size: 0x40_0000,
        crc32: 0x55b8_a431,
        offset: 0x140_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-20.b2",
        size: 0x40_0000,
        crc32: 0xe84a_64d7,
        offset: 0x180_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-19.b3",
        size: 0x40_0000,
        crc32: 0x994b_5063,
        offset: 0x1c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-18.c0",
        size: 0x40_0000,
        crc32: 0x72d4_3fd4,
        offset: 0x200_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-17.c1",
        size: 0x40_0000,
        crc32: 0xfdfd_82f1,
        offset: 0x240_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-16.c2",
        size: 0x40_0000,
        crc32: 0x86aa_314b,
        offset: 0x280_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-15.c3",
        size: 0x40_0000,
        crc32: 0x11f5_0e16,
        offset: 0x2c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-14.d0",
        size: 0x40_0000,
        crc32: 0x186f_83fa,
        offset: 0x300_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-13.d1",
        size: 0x40_0000,
        crc32: 0xea6e_5329,
        offset: 0x340_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-12.d2",
        size: 0x40_0000,
        crc32: 0x8033_6523,
        offset: 0x380_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx015-11.d3",
        size: 0x40_0000,
        crc32: 0x134c_8e28,
        offset: 0x3c0_0000,
        flags: F_NONE,
    },
];

static SRMP7_SND0: [RomEntry; 1] = [RomEntry {
    name: "sx015-06.s0",
    size: 0x20_0000,
    crc32: 0x0d5a_206c,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static SRMP7_SND1: [RomEntry; 1] = [RomEntry {
    name: "sx015-05.s1",
    size: 0x20_0000,
    crc32: 0xbb8c_ebe2,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static SRMP7_SND2: [RomEntry; 2] = [
    RomEntry {
        name: "sx015-04.s2",
        size: 0x20_0000,
        crc32: 0xf6e9_33df,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "sx015-02.s4",
        size: 0x20_0000,
        crc32: 0x6567_bc3e,
        offset: 0x40_0000,
        flags: F_SKIP1,
    },
];

static SRMP7_SND3: [RomEntry; 2] = [
    RomEntry {
        name: "sx015-03.s3",
        size: 0x20_0000,
        crc32: 0x5b51_ab21,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "sx015-01.s5",
        size: 0x20_0000,
        crc32: 0x481b_00ed,
        offset: 0x40_0000,
        flags: F_SKIP1,
    },
];

static SRMP7_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc { name: "maincpu", total_size: 0x40_0000, fill_byte: 0, entries: &SRMP7_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x400_0000, fill_byte: 0, entries: &SRMP7_SPR },
    RomRegionDesc { name: "ensoniq.0", total_size: 0x40_0000, fill_byte: 0, entries: &SRMP7_SND0 },
    RomRegionDesc { name: "ensoniq.1", total_size: 0x40_0000, fill_byte: 0, entries: &SRMP7_SND1 },
    RomRegionDesc { name: "ensoniq.2", total_size: 0x80_0000, fill_byte: 0, entries: &SRMP7_SND2 },
    RomRegionDesc { name: "ensoniq.3", total_size: 0x80_0000, fill_byte: 0, entries: &SRMP7_SND3 },
];

// ============================================================================
// Survival Arts (survarts, survartsu, survartsj) & Dyna Gear (dynagear)
// ============================================================================

static SURVARTS_MAIN: [RomEntry; 2] = [
    RomEntry {
        name: "prl-r6.u4",
        size: 0x08_0000,
        crc32: 0xef5f_6e17,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "prh-r5.u3",
        size: 0x08_0000,
        crc32: 0xd446_f010,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
];

static SURVARTSU_MAIN: [RomEntry; 2] = [
    RomEntry {
        name: "usa-pr-l.u4",
        size: 0x08_0000,
        crc32: 0xfa32_8673,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "usa-pr-h.u3",
        size: 0x08_0000,
        crc32: 0x6bee_2635,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
];

static SURVARTSJ_MAIN: [RomEntry; 2] = [
    RomEntry {
        name: "jpn-pr-l.u4",
        size: 0x08_0000,
        crc32: 0xe5a5_2e8c,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "jan-pr-h.u3",
        size: 0x08_0000,
        crc32: 0x051c_9bca,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
];

static SURVARTS_SPR: [RomEntry; 9] = [
    RomEntry {
        name: "si001-01.u27",
        size: 0x20_0000,
        crc32: 0x8b38_fbab,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si001-04.u26",
        size: 0x20_0000,
        crc32: 0x3424_8b54,
        offset: 0x020_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si001-07.u25",
        size: 0x20_0000,
        crc32: 0x497d_6151,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si001-02.u23",
        size: 0x20_0000,
        crc32: 0xcb4a_2dbd,
        offset: 0x060_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si001-05.u22",
        size: 0x20_0000,
        crc32: 0x8f09_2381,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si001-08.u21",
        size: 0x20_0000,
        crc32: 0x182b_88c4,
        offset: 0x0a0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si001-03.u17",
        size: 0x20_0000,
        crc32: 0x92fd_f652,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si001-06.u16",
        size: 0x20_0000,
        crc32: 0x9a62_f532,
        offset: 0x0e0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si001-09.u15",
        size: 0x20_0000,
        crc32: 0x0955_e393,
        offset: 0x100_0000,
        flags: F_NONE,
    },
];

static SURVARTS_SND2: [RomEntry; 4] = [
    RomEntry {
        name: "si001-10.u9",
        size: 0x10_0000,
        crc32: 0x5642_b333,
        offset: 0x00_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "si001-11.u8",
        size: 0x10_0000,
        crc32: 0xa81e_6ea6,
        offset: 0x10_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "si001-12.u7",
        size: 0x10_0000,
        crc32: 0xe9b2_b45b,
        offset: 0x20_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "si001-13.u6",
        size: 0x10_0000,
        crc32: 0xd66a_7e26,
        offset: 0x30_0000,
        flags: F_SWAP16,
    },
];

static SURVARTS_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: &SURVARTS_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x180_0000, fill_byte: 0, entries: &SURVARTS_SPR },
    RomRegionDesc {
        name: "ensoniq.2",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &SURVARTS_SND2,
    },
];

static SURVARTSU_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0,
        entries: &SURVARTSU_MAIN,
    },
    RomRegionDesc { name: "sprites", total_size: 0x180_0000, fill_byte: 0, entries: &SURVARTS_SPR },
    RomRegionDesc {
        name: "ensoniq.2",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &SURVARTS_SND2,
    },
];

static SURVARTSJ_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0,
        entries: &SURVARTSJ_MAIN,
    },
    RomRegionDesc { name: "sprites", total_size: 0x180_0000, fill_byte: 0, entries: &SURVARTS_SPR },
    RomRegionDesc {
        name: "ensoniq.2",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &SURVARTS_SND2,
    },
];

static DYNAGEAR_MAIN: [RomEntry; 2] = [
    RomEntry {
        name: "si002-prl.u4",
        size: 0x08_0000,
        crc32: 0x71ba_29c6,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "si002-prh.u3",
        size: 0x08_0000,
        crc32: 0xd094_7a12,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
];

static DYNAGEAR_SPR: [RomEntry; 6] = [
    RomEntry {
        name: "si002-01.u27",
        size: 0x20_0000,
        crc32: 0x0060_a521,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si002-04.u26",
        size: 0x20_0000,
        crc32: 0x6140_f47d,
        offset: 0x020_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si002-02.u23",
        size: 0x20_0000,
        crc32: 0xc22f_2a41,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si002-05.u22",
        size: 0x20_0000,
        crc32: 0x4824_12fd,
        offset: 0x060_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si002-03.u17",
        size: 0x20_0000,
        crc32: 0x4261_a6b8,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "si002-06.u16",
        size: 0x20_0000,
        crc32: 0x0e1f_23f6,
        offset: 0x0a0_0000,
        flags: F_NONE,
    },
];

static DYNAGEAR_SND2: [RomEntry; 4] = [
    RomEntry {
        name: "si002-07.u9",
        size: 0x10_0000,
        crc32: 0x30d2_bf11,
        offset: 0x00_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "si002-08.u8",
        size: 0x10_0000,
        crc32: 0x2537_04ee,
        offset: 0x10_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "si002-09.u7",
        size: 0x10_0000,
        crc32: 0x1ea8_6db7,
        offset: 0x20_0000,
        flags: F_SWAP16,
    },
    RomEntry {
        name: "si002-10.u6",
        size: 0x10_0000,
        crc32: 0xe369_c177,
        offset: 0x30_0000,
        flags: F_SWAP16,
    },
];

static DYNAGEAR_REGIONS: [RomRegionDesc; 3] = [
    RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: &DYNAGEAR_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x100_0000, fill_byte: 0, entries: &DYNAGEAR_SPR },
    RomRegionDesc {
        name: "ensoniq.2",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &DYNAGEAR_SND2,
    },
];

// ============================================================================
// Pachinko Sexy Reaction 1 & 2 (sxyreact, sxyreac2)
// ============================================================================

static SXYREACT_MAIN: [RomEntry; 4] = [
    RomEntry {
        name: "ac414e00.u2",
        size: 0x08_0000,
        crc32: 0xd5dd_7593,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "ac413e00.u1",
        size: 0x08_0000,
        crc32: 0xf46a_ee4a,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "ac416e00.u47",
        size: 0x08_0000,
        crc32: 0xe0f7_bba9,
        offset: 0x10_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "ac415e00.u46",
        size: 0x08_0000,
        crc32: 0x92de_1b5f,
        offset: 0x10_0001,
        flags: F_SKIP1,
    },
];

static SXYREACT_SPR: [RomEntry; 9] = [
    RomEntry {
        name: "ac1401m0.u6",
        size: 0x40_0000,
        crc32: 0x0b7b_693c,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1402m0.u9",
        size: 0x40_0000,
        crc32: 0x9d59_3303,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1403m0.u12",
        size: 0x20_0000,
        crc32: 0xaf43_3eca,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1404m0.u7",
        size: 0x40_0000,
        crc32: 0xcdda_2ccb,
        offset: 0x0a0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1405m0.u10",
        size: 0x40_0000,
        crc32: 0xe5e7_a5df,
        offset: 0x0e0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1406m0.u13",
        size: 0x20_0000,
        crc32: 0xc705_3409,
        offset: 0x120_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1407m0.u8",
        size: 0x40_0000,
        crc32: 0x28c8_3d5e,
        offset: 0x140_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1408m0.u11",
        size: 0x40_0000,
        crc32: 0xc45b_ab47,
        offset: 0x180_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1409m0.u14",
        size: 0x20_0000,
        crc32: 0xbe1c_66c2,
        offset: 0x1c0_0000,
        flags: F_NONE,
    },
];

static SXYREACT_SND0: [RomEntry; 1] = [RomEntry {
    name: "ac1410m0.u41",
    size: 0x40_0000,
    crc32: 0x2a88_0afc,
    offset: 0x00_0000,
    flags: F_SWAP16,
}];

// ac1411m0.u42 is 0x40_0000 bytes: first half -> ensoniq.1[0x20_0000..], second half -> ensoniq.1[0..0x20_0000]
// We load full file into ensoniq.1 and rotate halves at driver init!
static SXYREACT_SND1: [RomEntry; 1] = [RomEntry {
    name: "ac1411m0.u42",
    size: 0x40_0000,
    crc32: 0x2ba4_ca43,
    offset: 0x00_0000,
    flags: F_SWAP16,
}];

static SXYREACT_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: &SXYREACT_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x280_0000, fill_byte: 0, entries: &SXYREACT_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &SXYREACT_SND0,
    },
    RomRegionDesc {
        name: "ensoniq.1",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &SXYREACT_SND1,
    },
];

static SXYREAC2_MAIN: [RomEntry; 1] = [RomEntry {
    name: "ac1714e00.u32",
    size: 0x20_0000,
    crc32: 0x7807_5d70,
    offset: 0x00_0000,
    flags: F_NONE,
}];

static SXYREAC2_SPR: [RomEntry; 6] = [
    RomEntry {
        name: "ac1701t00.u6",
        size: 0x40_0000,
        crc32: 0xe146_11c2,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1702t00.u9",
        size: 0x40_0000,
        crc32: 0x2c8b_07f8,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1703t00.u7",
        size: 0x40_0000,
        crc32: 0xd6c7_e861,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1704t00.u10",
        size: 0x40_0000,
        crc32: 0x5fa7_ccf0,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1705t00.u8",
        size: 0x40_0000,
        crc32: 0x2dff_0652,
        offset: 0x100_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ac1706t00.u11",
        size: 0x40_0000,
        crc32: 0xe7a1_68e0,
        offset: 0x140_0000,
        flags: F_NONE,
    },
];

static SXYREAC2_SND0: [RomEntry; 1] = [RomEntry {
    name: "ac1707t00.u41",
    size: 0x40_0000,
    crc32: 0x2899_9bc4,
    offset: 0x00_0000,
    flags: F_SWAP16,
}];

static SXYREAC2_SND1: [RomEntry; 1] = [RomEntry {
    name: "ac1708t00.u42",
    size: 0x40_0000,
    crc32: 0x7001_eec0,
    offset: 0x00_0000,
    flags: F_SWAP16,
}];

static SXYREAC2_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: &SXYREAC2_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x200_0000, fill_byte: 0, entries: &SXYREAC2_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &SXYREAC2_SND0,
    },
    RomRegionDesc {
        name: "ensoniq.1",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &SXYREAC2_SND1,
    },
];

// ============================================================================
// Storm Blade (stmblade, stmbladej)
// ============================================================================

static STMBLADE_MAIN: [RomEntry; 5] = [
    RomEntry {
        name: "sb-pd0.u26",
        size: 0x10_0000,
        crc32: 0x91c4_fbf7,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "s-blade.u37",
        size: 0x08_0000,
        crc32: 0xa6a4_2cc7,
        offset: 0x20_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "s-blade.u37",
        size: 0x08_0000,
        crc32: 0xa6a4_2cc7,
        offset: 0x30_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "s-blade.u33",
        size: 0x08_0000,
        crc32: 0x1610_4ca6,
        offset: 0x20_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "s-blade.u33",
        size: 0x08_0000,
        crc32: 0x1610_4ca6,
        offset: 0x30_0001,
        flags: F_SKIP1,
    },
];

static STMBLADEJ_MAIN: [RomEntry; 5] = [
    RomEntry {
        name: "sb-pd0.u26",
        size: 0x10_0000,
        crc32: 0x91c4_fbf7,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "u37j.u37",
        size: 0x08_0000,
        crc32: 0xdce2_0df8,
        offset: 0x20_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "u37j.u37",
        size: 0x08_0000,
        crc32: 0xdce2_0df8,
        offset: 0x30_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "u33j.u33",
        size: 0x08_0000,
        crc32: 0x12f6_8940,
        offset: 0x20_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "u33j.u33",
        size: 0x08_0000,
        crc32: 0x12f6_8940,
        offset: 0x30_0001,
        flags: F_SKIP1,
    },
];

static STMBLADE_SPR: [RomEntry; 9] = [
    RomEntry {
        name: "sb-a0.u41",
        size: 0x20_0000,
        crc32: 0x2a32_7b51,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sb-a1.u35",
        size: 0x20_0000,
        crc32: 0x246f_6f28,
        offset: 0x020_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sb-a2.u32",
        size: 0x08_0000,
        crc32: 0x2049_acf3,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sb-b0.u25",
        size: 0x20_0000,
        crc32: 0xb3aa_3e68,
        offset: 0x060_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sb-b1.u21",
        size: 0x20_0000,
        crc32: 0xe95b_38e7,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sb-b2.u18",
        size: 0x08_0000,
        crc32: 0xd080_e620,
        offset: 0x0a0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sb-c0.u11",
        size: 0x20_0000,
        crc32: 0x825d_d8f1,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sb-c1.u7",
        size: 0x20_0000,
        crc32: 0x744a_fcd7,
        offset: 0x0e0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sb-c2.u4",
        size: 0x08_0000,
        crc32: 0xfd1d_2a92,
        offset: 0x100_0000,
        flags: F_NONE,
    },
];

static STMBLADE_SND0: [RomEntry; 1] = [RomEntry {
    name: "sb-snd0.u22",
    size: 0x20_0000,
    crc32: 0x4efd_605b,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static STMBLADE_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x40_0000, fill_byte: 0, entries: &STMBLADE_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x180_0000, fill_byte: 0, entries: &STMBLADE_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &STMBLADE_SND0,
    },
    RomRegionDesc { name: "st010", total_size: 0x1_1000, fill_byte: 0, entries: &ST010_ENTRIES },
];

static STMBLADEJ_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &STMBLADEJ_MAIN,
    },
    RomRegionDesc { name: "sprites", total_size: 0x180_0000, fill_byte: 0, entries: &STMBLADE_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &STMBLADE_SND0,
    },
    RomRegionDesc { name: "st010", total_size: 0x1_1000, fill_byte: 0, entries: &ST010_ENTRIES },
];

// ============================================================================
// Twin Eagle II (twineag2) & Ultra X Weapons (ultrax, ultraxg)
// ============================================================================

static TWINEAG2_MAIN: [RomEntry; 1] = [RomEntry {
    name: "sx002-12.u22",
    size: 0x20_0000,
    crc32: 0x8460_44dc,
    offset: 0x00_0000,
    flags: F_NONE,
}];

static TWINEAG2_SPR: [RomEntry; 9] = [
    RomEntry {
        name: "sx002-01.u32",
        size: 0x20_0000,
        crc32: 0x6d68_96b5,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx002-02.u28",
        size: 0x20_0000,
        crc32: 0x3f47_e97a,
        offset: 0x020_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx002-03.u25",
        size: 0x20_0000,
        crc32: 0x544f_18bf,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx002-04.u19",
        size: 0x20_0000,
        crc32: 0x58c2_70e2,
        offset: 0x060_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx002-05.u16",
        size: 0x20_0000,
        crc32: 0x3c31_0229,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx002-06.u13",
        size: 0x20_0000,
        crc32: 0x46d5_b1f3,
        offset: 0x0a0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx002-07.u6",
        size: 0x20_0000,
        crc32: 0xc30f_a397,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx002-08.u3",
        size: 0x20_0000,
        crc32: 0x64ed_cefa,
        offset: 0x0e0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "sx002-09.u2",
        size: 0x20_0000,
        crc32: 0x5152_7c56,
        offset: 0x100_0000,
        flags: F_NONE,
    },
];

static TWINEAG2_SND0: [RomEntry; 1] = [RomEntry {
    name: "sx002-10.u14",
    size: 0x20_0000,
    crc32: 0xb066_9dfa,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static TWINEAG2_SND1: [RomEntry; 1] = [RomEntry {
    name: "sx002-11.u7",
    size: 0x20_0000,
    crc32: 0xb8dd_621a,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static TWINEAG2_REGIONS: [RomRegionDesc; 5] = [
    RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: &TWINEAG2_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x180_0000, fill_byte: 0, entries: &TWINEAG2_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &TWINEAG2_SND0,
    },
    RomRegionDesc {
        name: "ensoniq.1",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &TWINEAG2_SND1,
    },
    RomRegionDesc { name: "st010", total_size: 0x1_1000, fill_byte: 0, entries: &ST010_ENTRIES },
];

static ULTRAX_MAIN: [RomEntry; 4] = [
    RomEntry {
        name: "71047-11.u64",
        size: 0x08_0000,
        crc32: 0x593b_2678,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "71047-09.u65",
        size: 0x08_0000,
        crc32: 0x08ea_8d91,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "71047-12.u62",
        size: 0x08_0000,
        crc32: 0x76a7_7ab2,
        offset: 0x10_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "71047-10.u63",
        size: 0x08_0000,
        crc32: 0x7c79_faf9,
        offset: 0x10_0001,
        flags: F_SKIP1,
    },
];

static ULTRAXG_MAIN: [RomEntry; 4] = [
    RomEntry {
        name: "sx010-11.5h",
        size: 0x08_0000,
        crc32: 0x5855_4bdd,
        offset: 0x00_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "sx010-09.5c",
        size: 0x08_0000,
        crc32: 0x153e_79b2,
        offset: 0x00_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "sx010-12.5k",
        size: 0x08_0000,
        crc32: 0x14ad_58c9,
        offset: 0x10_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "sx010-10.5d",
        size: 0x08_0000,
        crc32: 0x7e64_473e,
        offset: 0x10_0001,
        flags: F_SKIP1,
    },
];

static ULTRAX_SPR: [RomEntry; 6] = [
    RomEntry {
        name: "71047-01.u73",
        size: 0x20_0000,
        crc32: 0x6666_2b08,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "71047-02.u74",
        size: 0x10_0000,
        crc32: 0x6b00_dc0c,
        offset: 0x020_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "71047-03.u76",
        size: 0x20_0000,
        crc32: 0x00fc_d6c2,
        offset: 0x030_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "71047-04.u77",
        size: 0x10_0000,
        crc32: 0xd9e7_10d1,
        offset: 0x050_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "71047-05.u75",
        size: 0x20_0000,
        crc32: 0x1084_8193,
        offset: 0x060_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "71047-06.u88",
        size: 0x10_0000,
        crc32: 0xb8ac_2942,
        offset: 0x080_0000,
        flags: F_NONE,
    },
];

static ULTRAX_SND0: [RomEntry; 1] = [RomEntry {
    name: "71047-07.u59",
    size: 0x20_0000,
    crc32: 0xd982_8b62,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static ULTRAX_SND1: [RomEntry; 1] = [RomEntry {
    name: "71047-08.u60",
    size: 0x20_0000,
    crc32: 0x30eb_ff6d,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static ULTRAX_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: &ULTRAX_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0xc0_0000, fill_byte: 0, entries: &ULTRAX_SPR },
    RomRegionDesc { name: "ensoniq.0", total_size: 0x40_0000, fill_byte: 0, entries: &ULTRAX_SND0 },
    RomRegionDesc { name: "ensoniq.1", total_size: 0x40_0000, fill_byte: 0, entries: &ULTRAX_SND1 },
];

static ULTRAXG_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: &ULTRAXG_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0xc0_0000, fill_byte: 0, entries: &ULTRAX_SPR },
    RomRegionDesc { name: "ensoniq.0", total_size: 0x40_0000, fill_byte: 0, entries: &ULTRAX_SND0 },
    RomRegionDesc { name: "ensoniq.1", total_size: 0x40_0000, fill_byte: 0, entries: &ULTRAX_SND1 },
];

// ============================================================================
// Vasara (vasara) & Vasara 2 (vasara2, vasara2a)
// ============================================================================

static VASARA_MAIN: [RomEntry; 5] = [
    RomEntry {
        name: "data.u34",
        size: 0x20_0000,
        crc32: 0x7704_cc7e,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "prg-l.u30",
        size: 0x08_0000,
        crc32: 0xf054_7886,
        offset: 0x20_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "prg-l.u30",
        size: 0x08_0000,
        crc32: 0xf054_7886,
        offset: 0x30_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "prg-h.u31",
        size: 0x08_0000,
        crc32: 0x6a39_bba9,
        offset: 0x20_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "prg-h.u31",
        size: 0x08_0000,
        crc32: 0x6a39_bba9,
        offset: 0x30_0001,
        flags: F_SKIP1,
    },
];

static VASARA_SPR: [RomEntry; 4] = [
    RomEntry {
        name: "a0.u1",
        size: 0x80_0000,
        crc32: 0x6732_30a6,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "b0.u2",
        size: 0x80_0000,
        crc32: 0x31a2_da7f,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "c0.u3",
        size: 0x80_0000,
        crc32: 0xd110_dacf,
        offset: 0x100_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "d0.u4",
        size: 0x80_0000,
        crc32: 0x82d0_ca55,
        offset: 0x180_0000,
        flags: F_NONE,
    },
];

static VASARA_SND0: [RomEntry; 1] = [RomEntry {
    name: "s0.u36",
    size: 0x20_0000,
    crc32: 0x754f_ca02,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static VASARA_SND1: [RomEntry; 1] = [RomEntry {
    name: "s1.u37",
    size: 0x20_0000,
    crc32: 0x5f30_3698,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static VASARA_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x40_0000, fill_byte: 0, entries: &VASARA_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x200_0000, fill_byte: 0, entries: &VASARA_SPR },
    RomRegionDesc { name: "ensoniq.0", total_size: 0x40_0000, fill_byte: 0, entries: &VASARA_SND0 },
    RomRegionDesc { name: "ensoniq.1", total_size: 0x40_0000, fill_byte: 0, entries: &VASARA_SND1 },
];

static VASARA2_MAIN: [RomEntry; 5] = [
    RomEntry {
        name: "data.u34",
        size: 0x20_0000,
        crc32: 0x493d_0103,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "prg-l.u30",
        size: 0x08_0000,
        crc32: 0x40e6_f5f6,
        offset: 0x20_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "prg-l.u30",
        size: 0x08_0000,
        crc32: 0x40e6_f5f6,
        offset: 0x30_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "prg-h.u31",
        size: 0x08_0000,
        crc32: 0xc958_e146,
        offset: 0x20_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "prg-h.u31",
        size: 0x08_0000,
        crc32: 0xc958_e146,
        offset: 0x30_0001,
        flags: F_SKIP1,
    },
];

static VASARA2A_MAIN: [RomEntry; 5] = [
    RomEntry {
        name: "data.u34",
        size: 0x20_0000,
        crc32: 0x493d_0103,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "basara-l.u30",
        size: 0x08_0000,
        crc32: 0xfd88_b068,
        offset: 0x20_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "basara-l.u30",
        size: 0x08_0000,
        crc32: 0xfd88_b068,
        offset: 0x30_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "basara-h.u31",
        size: 0x08_0000,
        crc32: 0x91d6_41e6,
        offset: 0x20_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "basara-h.u31",
        size: 0x08_0000,
        crc32: 0x91d6_41e6,
        offset: 0x30_0001,
        flags: F_SKIP1,
    },
];

static VASARA2_SPR: [RomEntry; 4] = [
    RomEntry {
        name: "a0.u1",
        size: 0x80_0000,
        crc32: 0xa630_6c75,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "b0.u2",
        size: 0x80_0000,
        crc32: 0x227c_bd9f,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "c0.u3",
        size: 0x80_0000,
        crc32: 0x54ed_e017,
        offset: 0x100_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "d0.u4",
        size: 0x80_0000,
        crc32: 0x4be8_479d,
        offset: 0x180_0000,
        flags: F_NONE,
    },
];

static VASARA2_SND0: [RomEntry; 1] = [RomEntry {
    name: "s0.u36",
    size: 0x20_0000,
    crc32: 0x2b38_1b33,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static VASARA2_SND1: [RomEntry; 1] = [RomEntry {
    name: "s1.u37",
    size: 0x20_0000,
    crc32: 0x11cd_7098,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static VASARA2_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x40_0000, fill_byte: 0, entries: &VASARA2_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x200_0000, fill_byte: 0, entries: &VASARA2_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &VASARA2_SND0,
    },
    RomRegionDesc {
        name: "ensoniq.1",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &VASARA2_SND1,
    },
];

static VASARA2A_REGIONS: [RomRegionDesc; 4] = [
    RomRegionDesc { name: "maincpu", total_size: 0x40_0000, fill_byte: 0, entries: &VASARA2A_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x200_0000, fill_byte: 0, entries: &VASARA2_SPR },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &VASARA2_SND0,
    },
    RomRegionDesc {
        name: "ensoniq.1",
        total_size: 0x40_0000,
        fill_byte: 0,
        entries: &VASARA2_SND1,
    },
];

// ============================================================================
// Mobile Suit Gundam Final Shooting (gdfs)
// ============================================================================

static GDFS_MAIN: [RomEntry; 6] = [
    RomEntry {
        name: "vg004-14.u3",
        size: 0x10_0000,
        crc32: 0xd882_54df,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg004-14.u3",
        size: 0x10_0000,
        crc32: 0xd882_54df,
        offset: 0x10_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "ssv2set0.u1",
        size: 0x08_0000,
        crc32: 0xc23b_9e2c,
        offset: 0x20_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "ssv2set0.u1",
        size: 0x08_0000,
        crc32: 0xc23b_9e2c,
        offset: 0x30_0000,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "ssv2set1.u2",
        size: 0x08_0000,
        crc32: 0xd7d5_2570,
        offset: 0x20_0001,
        flags: F_SKIP1,
    },
    RomEntry {
        name: "ssv2set1.u2",
        size: 0x08_0000,
        crc32: 0xd7d5_2570,
        offset: 0x30_0001,
        flags: F_SKIP1,
    },
];

static GDFS_SPR: [RomEntry; 3] = [
    RomEntry {
        name: "vg004-09.u43",
        size: 0x20_0000,
        crc32: 0xb738_2cfa,
        offset: 0x00_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg004-10.u45",
        size: 0x20_0000,
        crc32: 0xb3c6_b1cb,
        offset: 0x20_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg004-11.u48",
        size: 0x20_0000,
        crc32: 0x1491_def1,
        offset: 0x40_0000,
        flags: F_NONE,
    },
];

static GDFS_ST0020: [RomEntry; 8] = [
    RomEntry {
        name: "vg004-01.u33",
        size: 0x20_0000,
        crc32: 0xaa9a_81c2,
        offset: 0x000_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg004-02.u34",
        size: 0x20_0000,
        crc32: 0xfa40_ecb4,
        offset: 0x020_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg004-03.u35",
        size: 0x20_0000,
        crc32: 0x9000_4023,
        offset: 0x040_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg004-04.u36",
        size: 0x20_0000,
        crc32: 0xfdaf_d289,
        offset: 0x060_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg004-06.u38",
        size: 0x20_0000,
        crc32: 0x3402_325f,
        offset: 0x0a0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg004-05.u37",
        size: 0x20_0000,
        crc32: 0x9ae4_88b0,
        offset: 0x080_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg004-07.u39",
        size: 0x20_0000,
        crc32: 0x5e89_fcf9,
        offset: 0x0c0_0000,
        flags: F_NONE,
    },
    RomEntry {
        name: "vg004-08.u40",
        size: 0x20_0000,
        crc32: 0x6b17_46dc,
        offset: 0x0e0_0000,
        flags: F_NONE,
    },
];

static GDFS_TILES: [RomEntry; 1] = [RomEntry {
    name: "ssvv7.u16",
    size: 0x08_0000,
    crc32: 0xf1c3_ab6f,
    offset: 0x00_0000,
    flags: F_NONE,
}];

static GDFS_SND0: [RomEntry; 1] = [RomEntry {
    name: "vg004-12.u4",
    size: 0x20_0000,
    crc32: 0xeb41_a4ef,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static GDFS_SND1: [RomEntry; 1] = [RomEntry {
    name: "vg004-13.u5",
    size: 0x20_0000,
    crc32: 0xa4ed_3977,
    offset: 0x00_0000,
    flags: F_SKIP1,
}];

static GDFS_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc { name: "maincpu", total_size: 0x40_0000, fill_byte: 0, entries: &GDFS_MAIN },
    RomRegionDesc { name: "sprites", total_size: 0x80_0000, fill_byte: 0, entries: &GDFS_SPR },
    RomRegionDesc {
        name: "st0020_spr",
        total_size: 0x100_0000,
        fill_byte: 0,
        entries: &GDFS_ST0020,
    },
    RomRegionDesc { name: "tiles", total_size: 0x08_0000, fill_byte: 0, entries: &GDFS_TILES },
    RomRegionDesc { name: "ensoniq.0", total_size: 0x40_0000, fill_byte: 0, entries: &GDFS_SND0 },
    RomRegionDesc { name: "ensoniq.1", total_size: 0x40_0000, fill_byte: 0, entries: &GDFS_SND1 },
];

// ============================================================================
// Master ROM set table (33 sets: 26 parents + 7 clones)
// ============================================================================

/// All audited `mame0289` Seta/Sammy/Visco SSV ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    RomSetDesc {
        shortname: "dynagear",
        parent: None,
        bios: None,
        description: "Dyna Gear",
        year: "1993",
        manufacturer: "Sammy",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Horizontal),
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &DYNAGEAR_REGIONS,
    },
    RomSetDesc {
        shortname: "keithlcy",
        parent: None,
        bios: None,
        description: "Dramatic Adventure Quiz Keith & Lucy (Japan)",
        year: "1993",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 238, Orientation::Horizontal),
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: &KEITHLCY_REGIONS,
    },
    RomSetDesc {
        shortname: "pastelis",
        parent: None,
        bios: None,
        description: "Pastel Island (Japan, prototype)",
        year: "1993",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(352, 240, Orientation::Horizontal),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &PASTELIS_REGIONS,
    },
    RomSetDesc {
        shortname: "srmp4",
        parent: None,
        bios: None,
        description: "Super Real Mahjong PIV (Japan)",
        year: "1993",
        manufacturer: "Seta",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Horizontal),
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &SRMP4_REGIONS,
    },
    RomSetDesc {
        shortname: "srmp4o",
        parent: Some("srmp4"),
        bios: None,
        description: "Super Real Mahjong PIV (Japan, older set)",
        year: "1993",
        manufacturer: "Seta",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Horizontal),
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &SRMP4O_REGIONS,
    },
    RomSetDesc {
        shortname: "survarts",
        parent: None,
        bios: None,
        description: "Survival Arts (World)",
        year: "1993",
        manufacturer: "Sammy",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Horizontal),
        players: 2,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &SURVARTS_REGIONS,
    },
    RomSetDesc {
        shortname: "survartsu",
        parent: Some("survarts"),
        bios: None,
        description: "Survival Arts (USA)",
        year: "1993",
        manufacturer: "American Sammy",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Horizontal),
        players: 2,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &SURVARTSU_REGIONS,
    },
    RomSetDesc {
        shortname: "survartsj",
        parent: Some("survarts"),
        bios: None,
        description: "Survival Arts (Japan)",
        year: "1993",
        manufacturer: "Sammy",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Horizontal),
        players: 2,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &SURVARTSJ_REGIONS,
    },
    RomSetDesc {
        shortname: "drifto94",
        parent: None,
        bios: None,
        description: "Drift Out '94 - The Hard Order (Japan)",
        year: "1994",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 238, Orientation::Horizontal),
        players: 1,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: &DRIFTO94_REGIONS,
    },
    RomSetDesc {
        shortname: "eaglshot",
        parent: None,
        bios: None,
        description: "Eagle Shot Golf (US)",
        year: "1994",
        manufacturer: "Sammy",
        driver_id: "seta_ssv",
        screen: ssv_screen(320, 224, Orientation::Horizontal),
        players: 2,
        buttons: 3,
        uses_pointer: true,
        uses_analog: true,
        regions: &EAGLSHOT_REGIONS,
    },
    RomSetDesc {
        shortname: "eaglshotj",
        parent: Some("eaglshot"),
        bios: None,
        description: "Eagle Shot Golf (Japan, bootleg?)",
        year: "1994",
        manufacturer: "Sammy",
        driver_id: "seta_ssv",
        screen: ssv_screen(320, 224, Orientation::Horizontal),
        players: 2,
        buttons: 3,
        uses_pointer: true,
        uses_analog: true,
        regions: &EAGLSHOTJ_REGIONS,
    },
    RomSetDesc {
        shortname: "hypreact",
        parent: None,
        bios: None,
        description: "Mahjong Hyper Reaction (Japan)",
        year: "1995",
        manufacturer: "Sammy",
        driver_id: "seta_ssv",
        screen: ssv_screen(338, 240, Orientation::Horizontal),
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &HYPREACT_REGIONS,
    },
    RomSetDesc {
        shortname: "twineag2",
        parent: None,
        bios: None,
        description: "Twin Eagle II - The Rescue Mission",
        year: "1994",
        manufacturer: "Seta",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &TWINEAG2_REGIONS,
    },
    RomSetDesc {
        shortname: "gdfs",
        parent: None,
        bios: None,
        description: "Mobile Suit Gundam Final Shooting (Japan)",
        year: "1995",
        manufacturer: "Banpresto",
        driver_id: "seta_ssv",
        screen: ssv_screen(338, 240, Orientation::Horizontal),
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: true,
        regions: &GDFS_REGIONS,
    },
    RomSetDesc {
        shortname: "ultrax",
        parent: None,
        bios: None,
        description: "Ultra X Weapons / Ultra Keibitai",
        year: "1995",
        manufacturer: "Banpresto / Tsuburaya Productions / Seta",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &ULTRAX_REGIONS,
    },
    RomSetDesc {
        shortname: "ultraxg",
        parent: Some("ultrax"),
        bios: None,
        description: "Ultra X Weapons / Ultra Keibitai (Gamest review build)",
        year: "1995",
        manufacturer: "Banpresto / Tsuburaya Productions / Seta",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &ULTRAXG_REGIONS,
    },
    RomSetDesc {
        shortname: "janjans1",
        parent: None,
        bios: None,
        description: "Lovely Pop Mahjong JangJang Shimasho (Japan)",
        year: "1996",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Horizontal),
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &JANJANS1_REGIONS,
    },
    RomSetDesc {
        shortname: "meosism",
        parent: None,
        bios: None,
        description: "Meosis Magic (Japan)",
        year: "1996?",
        manufacturer: "Sammy",
        driver_id: "seta_ssv",
        screen: ssv_screen(338, 236, Orientation::Horizontal),
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &MEOSISM_REGIONS,
    },
    RomSetDesc {
        shortname: "stmblade",
        parent: None,
        bios: None,
        description: "Storm Blade (US)",
        year: "1996",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(352, 240, Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &STMBLADE_REGIONS,
    },
    RomSetDesc {
        shortname: "stmbladej",
        parent: Some("stmblade"),
        bios: None,
        description: "Storm Blade (Japan)",
        year: "1996",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(352, 240, Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &STMBLADEJ_REGIONS,
    },
    RomSetDesc {
        shortname: "hypreac2",
        parent: None,
        bios: None,
        description: "Mahjong Hyper Reaction 2 (Japan)",
        year: "1997",
        manufacturer: "Sammy",
        driver_id: "seta_ssv",
        screen: ssv_screen(338, 240, Orientation::Horizontal),
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &HYPREAC2_REGIONS,
    },
    RomSetDesc {
        shortname: "jsk",
        parent: None,
        bios: None,
        description: "Joryuu Syougi Kyoushitsu (Japan)",
        year: "1997",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Horizontal),
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: &JSK_REGIONS,
    },
    RomSetDesc {
        shortname: "koikois2",
        parent: None,
        bios: None,
        description: "Koi Koi Shimasho 2 - Super Real Hanafuda (Japan)",
        year: "1997",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Horizontal),
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &KOIKOIS2_REGIONS,
    },
    RomSetDesc {
        shortname: "mslider",
        parent: None,
        bios: None,
        description: "Monster Slider (Japan)",
        year: "1997",
        manufacturer: "Visco / Datt Japan",
        driver_id: "seta_ssv",
        screen: ssv_screen(352, 240, Orientation::Horizontal),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &MSLIDER_REGIONS,
    },
    RomSetDesc {
        shortname: "srmp7",
        parent: None,
        bios: None,
        description: "Super Real Mahjong P7 (Japan)",
        year: "1997",
        manufacturer: "Seta",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 239, Orientation::Horizontal),
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &SRMP7_REGIONS,
    },
    RomSetDesc {
        shortname: "ryorioh",
        parent: None,
        bios: None,
        description: "Gourmet Battle Quiz Ryohrioh CooKing (Japan)",
        year: "1998",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Horizontal),
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: &RYORIOH_REGIONS,
    },
    RomSetDesc {
        shortname: "sxyreact",
        parent: None,
        bios: None,
        description: "Pachinko Sexy Reaction (Japan)",
        year: "1998",
        manufacturer: "Sammy",
        driver_id: "seta_ssv",
        screen: ssv_screen(338, 240, Orientation::Horizontal),
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: &SXYREACT_REGIONS,
    },
    RomSetDesc {
        shortname: "sxyreac2",
        parent: None,
        bios: None,
        description: "Pachinko Sexy Reaction 2 (Japan)",
        year: "1999",
        manufacturer: "Sammy",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Horizontal),
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: &SXYREAC2_REGIONS,
    },
    RomSetDesc {
        shortname: "cairblad",
        parent: None,
        bios: None,
        description: "Change Air Blade (Japan)",
        year: "1999",
        manufacturer: "Sammy",
        driver_id: "seta_ssv",
        screen: ssv_screen(338, 240, Orientation::Rotate270),
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &CAIRBLAD_REGIONS,
    },
    RomSetDesc {
        shortname: "janjans2",
        parent: None,
        bios: None,
        description: "Lovely Pop Mahjong JangJang Shimasho 2 (Japan)",
        year: "2000",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Horizontal),
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &JANJANS2_REGIONS,
    },
    RomSetDesc {
        shortname: "vasara",
        parent: None,
        bios: None,
        description: "Vasara",
        year: "2000",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &VASARA_REGIONS,
    },
    RomSetDesc {
        shortname: "vasara2",
        parent: None,
        bios: None,
        description: "Vasara 2 (set 1)",
        year: "2001",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &VASARA2_REGIONS,
    },
    RomSetDesc {
        shortname: "vasara2a",
        parent: Some("vasara2"),
        bios: None,
        description: "Vasara 2 (set 2)",
        year: "2001",
        manufacturer: "Visco",
        driver_id: "seta_ssv",
        screen: ssv_screen(336, 240, Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &VASARA2A_REGIONS,
    },
];
