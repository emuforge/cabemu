//! ROM set manifests for Williams / Midway Y-Unit and Z-Unit arcade hardware.
//!
//! All 54 audited working non-Yawdim sets from MAME `mame0289` `williams/midyunit.cpp`
//! (`BSD-3-Clause`; Alex Pasadyn, Zsolt Vasvari, Ernesto Corvi, Aaron Giles):
//! 9 parents (`narc`, `trog`, `smashtv`, `hiimpact`, `shimpact`, `strkforc`,
//! `term2`, `totcarn`, `yunittst`) and 45 clones (including the 12 Y-Unit Mortal
//! Kombat sets whose parent `"mk"` lives in `midtunit`).

#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver family identifier for Williams / Midway Y-Unit and Z-Unit hardware.
pub const DRIVER_ID: &str = "midyunit";

/// Z-Unit (`narc`) screen geometry: 512x400 @ 54.8242 Hz (`16 MHz / (674 * 433)`).
pub const ZUNIT_SCREEN: ScreenSpec = ScreenSpec {
    width: 512,
    height: 400,
    refresh_hz: 16_000_000.0 / (674.0 * 433.0),
    orientation: Orientation::Horizontal,
};

/// Y-Unit screen geometry: 410x256 @ 54.70684 Hz (`8 MHz / (506 * 289)`).
pub const YUNIT_SCREEN: ScreenSpec = ScreenSpec {
    width: 410,
    height: 256,
    refresh_hz: 8_000_000.0 / (506.0 * 289.0),
    orientation: Orientation::Horizontal,
};

const fn rom(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

const fn rom_b16(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::SKIP_1 }
}

const fn rom_nodump(name: &'static str, offset: usize, size: usize) -> RomEntry {
    RomEntry { name, size, crc32: 0, offset, flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL) }
}

// ---------------------------------------------------------------------------
// Narc (Z-Unit, 6 sets)
// ---------------------------------------------------------------------------

static NARC_SND0_REV2: &[RomEntry] = &[
    rom("rev2_narc_sound_rom_u4.u4", 0x5_0000, 0x1_0000, 0x450a_591a),
    rom("rev2_narc_sound_rom_u4.u4", 0x6_0000, 0x1_0000, 0x450a_591a),
    rom("rev2_narc_sound_rom_u5.u5", 0x7_0000, 0x1_0000, 0xe551_e5e3),
    rom("rev2_narc_sound_rom_u5.u5", 0x8_0000, 0x1_0000, 0xe551_e5e3),
];

static NARC_SND1_REV2: &[RomEntry] = &[
    rom("rev2_narc_sound_rom_u35.u35", 0x1_0000, 0x1_0000, 0x8129_5892),
    rom("rev2_narc_sound_rom_u35.u35", 0x2_0000, 0x1_0000, 0x8129_5892),
    rom("rev2_narc_sound_rom_u36.u36", 0x3_0000, 0x1_0000, 0x16cd_bb13),
    rom("rev2_narc_sound_rom_u36.u36", 0x4_0000, 0x1_0000, 0x16cd_bb13),
    rom("rev2_narc_sound_rom_u37.u37", 0x5_0000, 0x1_0000, 0x29db_effd),
    rom("rev2_narc_sound_rom_u37.u37", 0x6_0000, 0x1_0000, 0x29db_effd),
    rom("rev2_narc_sound_rom_u38.u38", 0x7_0000, 0x1_0000, 0x09b0_3b80),
    rom("rev2_narc_sound_rom_u38.u38", 0x8_0000, 0x1_0000, 0x09b0_3b80),
];

static NARC_GFX_REV2: &[RomEntry] = &[
    rom("rev2_narc_image_rom_u94.u94", 0x00_0000, 0x1_0000, 0xca31_94e4),
    rom("rev2_narc_image_rom_u93.u93", 0x01_0000, 0x1_0000, 0x0ed7_f7f5),
    rom("rev2_narc_image_rom_u92.u92", 0x02_0000, 0x1_0000, 0x40d2_fc66),
    rom("rev2_narc_image_rom_u91.u91", 0x03_0000, 0x1_0000, 0xf393_25e0),
    rom("rev2_narc_image_rom_u90.u90", 0x04_0000, 0x1_0000, 0x0132_aefa),
    rom("rev2_narc_image_rom_u89.u89", 0x05_0000, 0x1_0000, 0xf726_0c9e),
    rom("rev2_narc_image_rom_u88.u88", 0x06_0000, 0x1_0000, 0xedc1_9f42),
    rom("rev2_narc_image_rom_u87.u87", 0x07_0000, 0x1_0000, 0xd9b4_2ff9),
    rom("rev2_narc_image_rom_u86.u86", 0x08_0000, 0x1_0000, 0xaf7d_aad3),
    rom("rev2_narc_image_rom_u85.u85", 0x09_0000, 0x1_0000, 0x095f_ae6b),
    rom("rev2_narc_image_rom_u84.u84", 0x0a_0000, 0x1_0000, 0x3fdf_2057),
    rom("rev2_narc_image_rom_u83.u83", 0x0b_0000, 0x1_0000, 0xf2d2_7c9f),
    rom("rev2_narc_image_rom_u82.u82", 0x0c_0000, 0x1_0000, 0x962c_e47c),
    rom("rev2_narc_image_rom_u81.u81", 0x0d_0000, 0x1_0000, 0x00fe_59ec),
    rom("rev2_narc_image_rom_u80.u80", 0x0e_0000, 0x1_0000, 0x147b_a8e9),
    rom("rev2_narc_image_rom_u76.u76", 0x20_0000, 0x1_0000, 0x1cd8_97f4),
    rom("rev2_narc_image_rom_u75.u75", 0x21_0000, 0x1_0000, 0x78ab_fa01),
    rom("rev2_narc_image_rom_u74.u74", 0x22_0000, 0x1_0000, 0x66d2_a234),
    rom("rev2_narc_image_rom_u73.u73", 0x23_0000, 0x1_0000, 0xefa5_cd4e),
    rom("rev2_narc_image_rom_u72.u72", 0x24_0000, 0x1_0000, 0x7063_8eb5),
    rom("rev2_narc_image_rom_u71.u71", 0x25_0000, 0x1_0000, 0x6122_6883),
    rom("rev2_narc_image_rom_u70.u70", 0x26_0000, 0x1_0000, 0xc808_849f),
    rom("rev2_narc_image_rom_u69.u69", 0x27_0000, 0x1_0000, 0xe7f9_c34f),
    rom("rev2_narc_image_rom_u68.u68", 0x28_0000, 0x1_0000, 0x88a6_34d5),
    rom("rev2_narc_image_rom_u67.u67", 0x29_0000, 0x1_0000, 0x4ab8_b69e),
    rom("rev2_narc_image_rom_u66.u66", 0x2a_0000, 0x1_0000, 0xe1da_4b25),
    rom("rev2_narc_image_rom_u65.u65", 0x2b_0000, 0x1_0000, 0x6df0_d125),
    rom("rev2_narc_image_rom_u64.u64", 0x2c_0000, 0x1_0000, 0xabab_1b16),
    rom("rev2_narc_image_rom_u63.u63", 0x2d_0000, 0x1_0000, 0x8060_2f31),
    rom("rev2_narc_image_rom_u62.u62", 0x2e_0000, 0x1_0000, 0xc2a4_76d1),
    rom("rev2_narc_image_rom_u58.u58", 0x40_0000, 0x1_0000, 0x8a75_01e3),
    rom("rev2_narc_image_rom_u57.u57", 0x41_0000, 0x1_0000, 0xa504_735f),
    rom("rev2_narc_image_rom_u56.u56", 0x42_0000, 0x1_0000, 0x55f8_cca7),
    rom("rev2_narc_image_rom_u55.u55", 0x43_0000, 0x1_0000, 0xd3c9_32c1),
    rom("rev2_narc_image_rom_u54.u54", 0x44_0000, 0x1_0000, 0xc7f4_134b),
    rom("rev2_narc_image_rom_u53.u53", 0x45_0000, 0x1_0000, 0x6be4_da56),
    rom("rev2_narc_image_rom_u52.u52", 0x46_0000, 0x1_0000, 0x1ea3_6a4a),
    rom("rev2_narc_image_rom_u51.u51", 0x47_0000, 0x1_0000, 0x9d4b_0324),
    rom("rev2_narc_image_rom_u50.u50", 0x48_0000, 0x1_0000, 0x6f9f_0c26),
    rom("rev2_narc_image_rom_u49.u49", 0x49_0000, 0x1_0000, 0x8038_6fce),
    rom("rev2_narc_image_rom_u48.u48", 0x4a_0000, 0x1_0000, 0x05c1_6185),
    rom("rev2_narc_image_rom_u47.u47", 0x4b_0000, 0x1_0000, 0x4c01_51f1),
    rom("rev2_narc_image_rom_u46.u46", 0x4c_0000, 0x1_0000, 0x5670_bfcb),
    rom("rev2_narc_image_rom_u45.u45", 0x4d_0000, 0x1_0000, 0x27f1_0d98),
    rom("rev2_narc_image_rom_u44.u44", 0x4e_0000, 0x1_0000, 0x93b8_eaa4),
    rom("rev2_narc_image_rom_u40.u40", 0x60_0000, 0x1_0000, 0x7fca_ebc7),
    rom("rev2_narc_image_rom_u39.u39", 0x61_0000, 0x1_0000, 0x7db5_cf52),
    rom("rev2_narc_image_rom_u38.u38", 0x62_0000, 0x1_0000, 0x3f9f_3ef7),
    rom("rev2_narc_image_rom_u37.u37", 0x63_0000, 0x1_0000, 0xed81_826c),
    rom("rev2_narc_image_rom_u36.u36", 0x64_0000, 0x1_0000, 0xe5d8_55c0),
    rom("rev2_narc_image_rom_u35.u35", 0x65_0000, 0x1_0000, 0x3a7b_1329),
    rom("rev2_narc_image_rom_u34.u34", 0x66_0000, 0x1_0000, 0xfe98_2b0e),
    rom("rev2_narc_image_rom_u33.u33", 0x67_0000, 0x1_0000, 0x6bc7_eb0f),
    rom("rev2_narc_image_rom_u32.u32", 0x68_0000, 0x1_0000, 0x5875_a6d3),
    rom("rev2_narc_image_rom_u31.u31", 0x69_0000, 0x1_0000, 0x2fa4_b8e5),
    rom("rev2_narc_image_rom_u30.u30", 0x6a_0000, 0x1_0000, 0x7e4b_b8ee),
    rom("rev2_narc_image_rom_u29.u29", 0x6b_0000, 0x1_0000, 0x4513_6fd9),
    rom("rev2_narc_image_rom_u28.u28", 0x6c_0000, 0x1_0000, 0xd6cd_ac24),
    rom("rev2_narc_image_rom_u27.u27", 0x6d_0000, 0x1_0000, 0x4d33_bbec),
    rom("rev2_narc_image_rom_u26.u26", 0x6e_0000, 0x1_0000, 0xcb19_f784),
];

static NARC_MAIN_REV7: &[RomEntry] = &[
    rom_b16("rev7_narc_game_rom_u42.u42", 0x8_0000, 0x2_0000, 0xd111_1b76),
    rom_b16("rev7_narc_game_rom_u24.u24", 0x8_0001, 0x2_0000, 0xaa0d_3082),
    rom_b16("rev7_narc_game_rom_u41.u41", 0xc_0000, 0x2_0000, 0x3903_191f),
    rom_b16("rev7_narc_game_rom_u23.u23", 0xc_0001, 0x2_0000, 0x7a31_6582),
];

static NARC_MAIN_REV6: &[RomEntry] = &[
    rom_b16("rev6_narc_game_rom_u78.u78", 0x0_0000, 0x1_0000, 0x2c9e_799b),
    rom_b16("rev6_narc_game_rom_u78.u78", 0x2_0000, 0x1_0000, 0x2c9e_799b),
    rom_b16("rev6_narc_game_rom_u60.u60", 0x0_0001, 0x1_0000, 0x5f6b_0429),
    rom_b16("rev6_narc_game_rom_u60.u60", 0x2_0001, 0x1_0000, 0x5f6b_0429),
    rom_b16("rev6_narc_game_rom_u77.u77", 0x4_0000, 0x1_0000, 0x508c_fa38),
    rom_b16("rev6_narc_game_rom_u77.u77", 0x6_0000, 0x1_0000, 0x508c_fa38),
    rom_b16("rev6_narc_game_rom_u59.u59", 0x4_0001, 0x1_0000, 0x84bc_91fc),
    rom_b16("rev6_narc_game_rom_u59.u59", 0x6_0001, 0x1_0000, 0x84bc_91fc),
    rom_b16("rev6_narc_game_rom_u42.u42", 0x8_0000, 0x1_0000, 0xee8a_e9d4),
    rom_b16("rev6_narc_game_rom_u42.u42", 0xa_0000, 0x1_0000, 0xee8a_e9d4),
    rom_b16("rev6_narc_game_rom_u24.u24", 0x8_0001, 0x1_0000, 0x4fbe_2ff5),
    rom_b16("rev6_narc_game_rom_u24.u24", 0xa_0001, 0x1_0000, 0x4fbe_2ff5),
    rom_b16("rev6_narc_game_rom_u41.u41", 0xc_0000, 0x1_0000, 0x43a1_bbbc),
    rom_b16("rev6_narc_game_rom_u41.u41", 0xe_0000, 0x1_0000, 0x43a1_bbbc),
    rom_b16("rev6_narc_game_rom_u23.u23", 0xc_0001, 0x1_0000, 0xed0d_149d),
    rom_b16("rev6_narc_game_rom_u23.u23", 0xe_0001, 0x1_0000, 0xed0d_149d),
];

static NARC_MAIN_REV4: &[RomEntry] = &[
    rom_b16("rev4_narc_game_rom_u78.u78", 0x0_0000, 0x1_0000, 0x99bb_d587),
    rom_b16("rev4_narc_game_rom_u78.u78", 0x2_0000, 0x1_0000, 0x99bb_d587),
    rom_b16("rev4_narc_game_rom_u60.u60", 0x0_0001, 0x1_0000, 0xbeec_5f1a),
    rom_b16("rev4_narc_game_rom_u60.u60", 0x2_0001, 0x1_0000, 0xbeec_5f1a),
    rom_b16("rev4_narc_game_rom_u77.u77", 0x4_0000, 0x1_0000, 0x0b9b_dd76),
    rom_b16("rev4_narc_game_rom_u77.u77", 0x6_0000, 0x1_0000, 0x0b9b_dd76),
    rom_b16("rev4_narc_game_rom_u59.u59", 0x4_0001, 0x1_0000, 0x0169_e4c3),
    rom_b16("rev4_narc_game_rom_u59.u59", 0x6_0001, 0x1_0000, 0x0169_e4c3),
    rom_b16("rev4_narc_game_rom_u42.u42", 0x8_0000, 0x1_0000, 0xa7b0_347d),
    rom_b16("rev4_narc_game_rom_u42.u42", 0xa_0000, 0x1_0000, 0xa7b0_347d),
    rom_b16("rev4_narc_game_rom_u24.u24", 0x8_0001, 0x1_0000, 0x613c_9f54),
    rom_b16("rev4_narc_game_rom_u24.u24", 0xa_0001, 0x1_0000, 0x613c_9f54),
    rom_b16("rev4_narc_game_rom_u41.u41", 0xc_0000, 0x1_0000, 0x80e8_3440),
    rom_b16("rev4_narc_game_rom_u41.u41", 0xe_0000, 0x1_0000, 0x80e8_3440),
    rom_b16("rev4_narc_game_rom_u23.u23", 0xc_0001, 0x1_0000, 0x425a_3f8f),
    rom_b16("rev4_narc_game_rom_u23.u23", 0xe_0001, 0x1_0000, 0x425a_3f8f),
];

static NARC_MAIN_REV3: &[RomEntry] = &[
    rom_b16("rev3_narc_game_rom_u78.u78", 0x0_0000, 0x1_0000, 0x3885_81b0),
    rom_b16("rev3_narc_game_rom_u78.u78", 0x2_0000, 0x1_0000, 0x3885_81b0),
    rom_b16("rev3_narc_game_rom_u60.u60", 0x0_0001, 0x1_0000, 0xf273_bc04),
    rom_b16("rev3_narc_game_rom_u60.u60", 0x2_0001, 0x1_0000, 0xf273_bc04),
    rom_b16("rev3_narc_game_rom_u77.u77", 0x4_0000, 0x1_0000, 0xbdaf_accc),
    rom_b16("rev3_narc_game_rom_u77.u77", 0x6_0000, 0x1_0000, 0xbdaf_accc),
    rom_b16("rev3_narc_game_rom_u59.u59", 0x4_0001, 0x1_0000, 0x9631_4a99),
    rom_b16("rev3_narc_game_rom_u59.u59", 0x6_0001, 0x1_0000, 0x9631_4a99),
    rom_b16("rev3_narc_game_rom_u42.u42", 0x8_0000, 0x1_0000, 0x56ae_bc81),
    rom_b16("rev3_narc_game_rom_u42.u42", 0xa_0000, 0x1_0000, 0x56ae_bc81),
    rom_b16("rev3_narc_game_rom_u24.u24", 0x8_0001, 0x1_0000, 0x11d7_e143),
    rom_b16("rev3_narc_game_rom_u24.u24", 0xa_0001, 0x1_0000, 0x11d7_e143),
    rom_b16("rev3_narc_game_rom_u41.u41", 0xc_0000, 0x1_0000, 0x6142_fab7),
    rom_b16("rev3_narc_game_rom_u41.u41", 0xe_0000, 0x1_0000, 0x6142_fab7),
    rom_b16("rev3_narc_game_rom_u23.u23", 0xc_0001, 0x1_0000, 0x98cd_d178),
    rom_b16("rev3_narc_game_rom_u23.u23", 0xe_0001, 0x1_0000, 0x98cd_d178),
];

static NARC_MAIN_REV2: &[RomEntry] = &[
    rom_b16("rev2_narc_game_rom_u78.u78", 0x0_0000, 0x1_0000, 0x150c_2dc4),
    rom_b16("rev2_narc_game_rom_u78.u78", 0x2_0000, 0x1_0000, 0x150c_2dc4),
    rom_b16("rev2_narc_game_rom_u60.u60", 0x0_0001, 0x1_0000, 0x9720_ddea),
    rom_b16("rev2_narc_game_rom_u60.u60", 0x2_0001, 0x1_0000, 0x9720_ddea),
    rom_b16("rev2_narc_game_rom_u77.u77", 0x4_0000, 0x1_0000, 0x75ba_4c74),
    rom_b16("rev2_narc_game_rom_u77.u77", 0x6_0000, 0x1_0000, 0x75ba_4c74),
    rom_b16("rev2_narc_game_rom_u59.u59", 0x4_0001, 0x1_0000, 0xf7c6_c104),
    rom_b16("rev2_narc_game_rom_u59.u59", 0x6_0001, 0x1_0000, 0xf7c6_c104),
    rom_b16("rev2_narc_game_rom_u42.u42", 0x8_0000, 0x1_0000, 0x3db2_0bb8),
    rom_b16("rev2_narc_game_rom_u42.u42", 0xa_0000, 0x1_0000, 0x3db2_0bb8),
    rom_b16("rev2_narc_game_rom_u24.u24", 0x8_0001, 0x1_0000, 0x91ba_e451),
    rom_b16("rev2_narc_game_rom_u24.u24", 0xa_0001, 0x1_0000, 0x91ba_e451),
    rom_b16("rev2_narc_game_rom_u41.u41", 0xc_0000, 0x1_0000, 0xb0d4_63e1),
    rom_b16("rev2_narc_game_rom_u41.u41", 0xe_0000, 0x1_0000, 0xb0d4_63e1),
    rom_b16("rev2_narc_game_rom_u23.u23", 0xc_0001, 0x1_0000, 0xa9eb_4825),
    rom_b16("rev2_narc_game_rom_u23.u23", 0xe_0001, 0x1_0000, 0xa9eb_4825),
];

static NARC_SND0_REV1: &[RomEntry] = &[
    rom("rev1_narc_sound_rom_u4.u4", 0x5_0000, 0x1_0000, 0x345b_5b0b),
    rom("rev1_narc_sound_rom_u4.u4", 0x6_0000, 0x1_0000, 0x345b_5b0b),
    rom("rev1_narc_sound_rom_u5.u5", 0x7_0000, 0x1_0000, 0xbfa1_12b7),
    rom("rev1_narc_sound_rom_u5.u5", 0x8_0000, 0x1_0000, 0xbfa1_12b7),
];

static NARC_SND1_REV1: &[RomEntry] = &[
    rom("rev1_narc_sound_rom_u35.u35", 0x1_0000, 0x1_0000, 0xc932_e69f),
    rom("rev1_narc_sound_rom_u35.u35", 0x2_0000, 0x1_0000, 0xc932_e69f),
    rom("rev1_narc_sound_rom_u36.u36", 0x3_0000, 0x1_0000, 0x974a_d9f4),
    rom("rev1_narc_sound_rom_u36.u36", 0x4_0000, 0x1_0000, 0x974a_d9f4),
    rom("rev1_narc_sound_rom_u37.u37", 0x5_0000, 0x1_0000, 0xb646_9f79),
    rom("rev1_narc_sound_rom_u37.u37", 0x6_0000, 0x1_0000, 0xb646_9f79),
    rom("rev1_narc_sound_rom_u38.u38", 0x7_0000, 0x1_0000, 0xc535_d11c),
    rom("rev1_narc_sound_rom_u38.u38", 0x8_0000, 0x1_0000, 0xc535_d11c),
];

static NARC_MAIN_REV1: &[RomEntry] = &[
    rom_b16("rev1_narc_game_rom_u42.u42", 0x8_0000, 0x2_0000, 0x145e_1346),
    rom_b16("rev1_narc_game_rom_u24.u24", 0x8_0001, 0x2_0000, 0x6ac3_ba9a),
    rom_b16("rev1_narc_game_rom_u41.u41", 0xc_0000, 0x2_0000, 0x6872_3c97),
    rom_b16("rev1_narc_game_rom_u23.u23", 0xc_0001, 0x2_0000, 0x78ec_c8e5),
];

static NARC_GFX_REV1: &[RomEntry] = &[
    rom("rev1_narc_image_rom_u94.u94", 0x00_0000, 0x1_0000, 0x1b4c_ec52),
    rom("rev1_narc_image_rom_u93.u93", 0x01_0000, 0x1_0000, 0x6e69_f198),
    rom("rev1_narc_image_rom_u92.u92", 0x02_0000, 0x1_0000, 0x4a0c_b243),
    rom("rev1_narc_image_rom_u91.u91", 0x03_0000, 0x1_0000, 0x3875_9eb9),
    rom("rev1_narc_image_rom_u90.u90", 0x04_0000, 0x1_0000, 0x33cf_4379),
    rom("rev1_narc_image_rom_u89.u89", 0x05_0000, 0x1_0000, 0x3cbd_682e),
    rom("rev1_narc_image_rom_u88.u88", 0x06_0000, 0x1_0000, 0x4fcf_ad66),
    rom("rev1_narc_image_rom_u87.u87", 0x07_0000, 0x1_0000, 0xafc5_6436),
    rom("rev1_narc_image_rom_u86.u86", 0x08_0000, 0x1_0000, 0xf1d0_2184),
    rom("rev1_narc_image_rom_u85.u85", 0x09_0000, 0x1_0000, 0xdfe8_51c8),
    rom("rev1_narc_image_rom_u84.u84", 0x0a_0000, 0x1_0000, 0x8c28_c9c4),
    rom("rev1_narc_image_rom_u83.u83", 0x0b_0000, 0x1_0000, 0xf65c_f5ac),
    rom("rev1_narc_image_rom_u82.u82", 0x0c_0000, 0x1_0000, 0x153c_b85f),
    rom("rev1_narc_image_rom_u81.u81", 0x0d_0000, 0x1_0000, 0x61d8_73fb),
    rom("rev1_narc_image_rom_u76.u76", 0x20_0000, 0x1_0000, 0x7b5d_553a),
    rom("rev1_narc_image_rom_u75.u75", 0x21_0000, 0x1_0000, 0xb49a_3295),
    rom("rev1_narc_image_rom_u74.u74", 0x22_0000, 0x1_0000, 0x4767_fbd3),
    rom("rev1_narc_image_rom_u73.u73", 0x23_0000, 0x1_0000, 0xc2c5_be8b),
    rom("rev1_narc_image_rom_u72.u72", 0x24_0000, 0x1_0000, 0xa4b8_e0e4),
    rom("rev1_narc_image_rom_u71.u71", 0x25_0000, 0x1_0000, 0x02fd_e40d),
    rom("rev1_narc_image_rom_u70.u70", 0x26_0000, 0x1_0000, 0xe53d_378e),
    rom("rev1_narc_image_rom_u69.u69", 0x27_0000, 0x1_0000, 0x3b00_bacc),
    rom("rev1_narc_image_rom_u68.u68", 0x28_0000, 0x1_0000, 0xbd3c_cb95),
    rom("rev1_narc_image_rom_u67.u67", 0x29_0000, 0x1_0000, 0x2e30_c11b),
    rom("rev1_narc_image_rom_u66.u66", 0x2a_0000, 0x1_0000, 0x1bb2_da9d),
    rom("rev1_narc_image_rom_u65.u65", 0x2b_0000, 0x1_0000, 0x1b92_8ebb),
    rom("rev1_narc_image_rom_u64.u64", 0x2c_0000, 0x1_0000, 0x6953_9c8a),
    rom("rev1_narc_image_rom_u63.u63", 0x2d_0000, 0x1_0000, 0x1254_a7f8),
    rom("rev1_narc_image_rom_u58.u58", 0x40_0000, 0x1_0000, 0x82cb_4229),
    rom("rev1_narc_image_rom_u57.u57", 0x41_0000, 0x1_0000, 0x4309_d12f),
    rom("rev1_narc_image_rom_u56.u56", 0x42_0000, 0x1_0000, 0x6c4b_7b3a),
    rom("rev1_narc_image_rom_u55.u55", 0x43_0000, 0x1_0000, 0xedb4_0703),
    rom("rev1_narc_image_rom_u54.u54", 0x44_0000, 0x1_0000, 0x9643_faad),
    rom("rev1_narc_image_rom_u53.u53", 0x45_0000, 0x1_0000, 0xd669_5995),
    rom("rev1_narc_image_rom_u52.u52", 0x46_0000, 0x1_0000, 0x5925_8d8b),
    rom("rev1_narc_image_rom_u51.u51", 0x47_0000, 0x1_0000, 0xc0fd_44fc),
    rom("rev1_narc_image_rom_u50.u50", 0x48_0000, 0x1_0000, 0x7cac_d767),
    rom("rev1_narc_image_rom_u49.u49", 0x49_0000, 0x1_0000, 0x6444_0a70),
    rom("rev1_narc_image_rom_u48.u48", 0x4a_0000, 0x1_0000, 0x4516_2e8a),
    rom("rev1_narc_image_rom_u47.u47", 0x4b_0000, 0x1_0000, 0xac5c_7f57),
    rom("rev1_narc_image_rom_u46.u46", 0x4c_0000, 0x1_0000, 0x8bb8_d8e1),
    rom("rev1_narc_image_rom_u45.u45", 0x4d_0000, 0x1_0000, 0xb604_66c0),
    rom("rev1_narc_image_rom_u40.u40", 0x60_0000, 0x1_0000, 0x02ce_306a),
    rom("rev1_narc_image_rom_u39.u39", 0x61_0000, 0x1_0000, 0x6d70_2163),
    rom("rev1_narc_image_rom_u38.u38", 0x62_0000, 0x1_0000, 0x3499_88cf),
    rom("rev1_narc_image_rom_u37.u37", 0x63_0000, 0x1_0000, 0x0f8e_6588),
    rom("rev1_narc_image_rom_u36.u36", 0x64_0000, 0x1_0000, 0x6457_23cd),
    rom("rev1_narc_image_rom_u35.u35", 0x65_0000, 0x1_0000, 0x0066_1dec),
    rom("rev1_narc_image_rom_u34.u34", 0x66_0000, 0x1_0000, 0x89dc_bf17),
    rom("rev1_narc_image_rom_u33.u33", 0x67_0000, 0x1_0000, 0xad22_0197),
    rom("rev1_narc_image_rom_u32.u32", 0x68_0000, 0x1_0000, 0x40aa_3f31),
    rom("rev1_narc_image_rom_u31.u31", 0x69_0000, 0x1_0000, 0x81cf_74aa),
    rom("rev1_narc_image_rom_u30.u30", 0x6a_0000, 0x1_0000, 0xb3e0_7443),
    rom("rev1_narc_image_rom_u29.u29", 0x6b_0000, 0x1_0000, 0xfdae_db84),
    rom("rev1_narc_image_rom_u28.u28", 0x6c_0000, 0x1_0000, 0x3012_cd6e),
    rom("rev1_narc_image_rom_u27.u27", 0x6d_0000, 0x1_0000, 0xe631_fe7d),
];

macro_rules! narc_regions {
    ($name:ident, $main:expr, $snd0:expr, $snd1:expr, $gfx:expr) => {
        static $name: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "narcsnd_cpu0",
                total_size: 0x9_0000,
                fill_byte: 0xFF,
                entries: $snd0,
            },
            RomRegionDesc {
                name: "narcsnd_cpu1",
                total_size: 0x9_0000,
                fill_byte: 0xFF,
                entries: $snd1,
            },
            RomRegionDesc {
                name: "maindata",
                total_size: 0x10_0000,
                fill_byte: 0xFF,
                entries: $main,
            },
            RomRegionDesc { name: "gfx", total_size: 0x80_0000, fill_byte: 0x00, entries: $gfx },
        ];
    };
}

narc_regions!(NARC_REGIONS, NARC_MAIN_REV7, NARC_SND0_REV2, NARC_SND1_REV2, NARC_GFX_REV2);
narc_regions!(NARC6_REGIONS, NARC_MAIN_REV6, NARC_SND0_REV2, NARC_SND1_REV2, NARC_GFX_REV2);
narc_regions!(NARC4_REGIONS, NARC_MAIN_REV4, NARC_SND0_REV2, NARC_SND1_REV2, NARC_GFX_REV2);
narc_regions!(NARC3_REGIONS, NARC_MAIN_REV3, NARC_SND0_REV2, NARC_SND1_REV2, NARC_GFX_REV2);
narc_regions!(NARC2_REGIONS, NARC_MAIN_REV2, NARC_SND0_REV2, NARC_SND1_REV2, NARC_GFX_REV2);
narc_regions!(NARC1_REGIONS, NARC_MAIN_REV1, NARC_SND0_REV1, NARC_SND1_REV1, NARC_GFX_REV1);

// ---------------------------------------------------------------------------
// Trog (Y-Unit 4bpp CVSD, 8 sets)
// ---------------------------------------------------------------------------

static TROG_SND: &[RomEntry] = &[
    rom("trog_ii_u-4_sl_1.u4", 0x1_0000, 0x1_0000, 0x759d_0bf4),
    rom("trog_ii_u-4_sl_1.u4", 0x2_0000, 0x1_0000, 0x759d_0bf4),
    rom("trog_ii_u-19_sl_1.u19", 0x3_0000, 0x1_0000, 0x960c_333d),
    rom("trog_ii_u-19_sl_1.u19", 0x4_0000, 0x1_0000, 0x960c_333d),
    rom("trog_ii_u-20_sl_1.u20", 0x5_0000, 0x1_0000, 0x67f1_658a),
    rom("trog_ii_u-20_sl_1.u20", 0x6_0000, 0x1_0000, 0x67f1_658a),
];

static TROG_GFX_LA1: &[RomEntry] = &[
    rom("trog_ii_u-111_la-1.u111", 0x00_0000, 0x2_0000, 0x9ded_08c1),
    rom("trog_ii_u-112_la-1.u112", 0x02_0000, 0x2_0000, 0x4229_3843),
    rom("trog_ii_u-113_la-1.u113", 0x04_0000, 0x2_0000, 0x77f5_0cbb),
    rom("trog_ii_u-106_la-1.u106", 0x08_0000, 0x2_0000, 0xaf2e_b0d8),
    rom("trog_ii_u-107_la-1.u107", 0x0a_0000, 0x2_0000, 0x88a7_b3f6),
    rom("trog_ii_u-95_la-1.u95", 0x20_0000, 0x2_0000, 0xf3ba_2838),
    rom("trog_ii_u-96_la-1.u96", 0x22_0000, 0x2_0000, 0xcfed_2e77),
    rom("trog_ii_u-97_la-1.u97", 0x24_0000, 0x2_0000, 0x3262_d1f8),
    rom("trog_ii_u-90_la-1.u90", 0x28_0000, 0x2_0000, 0x16e0_6753),
    rom("trog_ii_u-91_la-1.u91", 0x2a_0000, 0x2_0000, 0x880a_02c7),
];

static TROG_GFX_PA5: &[RomEntry] = &[
    rom("trog_ii_u-111_la-1.u111", 0x00_0000, 0x2_0000, 0x9ded_08c1),
    rom("trog_ii_u-112_la-1.u112", 0x02_0000, 0x2_0000, 0x4229_3843),
    rom("trog_ii_u-113_rev.5.u113", 0x04_0000, 0x2_0000, 0xae50_e5ea),
    rom("trog_ii_u-106_la-1.u106", 0x08_0000, 0x2_0000, 0xaf2e_b0d8),
    rom("trog_ii_u-107_la-1.u107", 0x0a_0000, 0x2_0000, 0x88a7_b3f6),
    rom("trog_ii_u-95_la-1.u95", 0x20_0000, 0x2_0000, 0xf3ba_2838),
    rom("trog_ii_u-96_la-1.u96", 0x22_0000, 0x2_0000, 0xcfed_2e77),
    rom("trog_ii_u-97_rev.5.u97", 0x24_0000, 0x2_0000, 0x354b_1cb3),
    rom("trog_ii_u-90_la-1.u90", 0x28_0000, 0x2_0000, 0x16e0_6753),
    rom("trog_ii_u-91_la-1.u91", 0x2a_0000, 0x2_0000, 0x880a_02c7),
];

static TROG_GFX_PA4: &[RomEntry] = &[
    rom("trog_ii_u-111_la-1.u111", 0x00_0000, 0x2_0000, 0x9ded_08c1),
    rom("trog_ii_u-112_la-1.u112", 0x02_0000, 0x2_0000, 0x4229_3843),
    rom("trogu113.pa4", 0x04_0000, 0x2_0000, 0x2980_a56f),
    rom("trog_ii_u-106_la-1.u106", 0x08_0000, 0x2_0000, 0xaf2e_b0d8),
    rom("trog_ii_u-107_la-1.u107", 0x0a_0000, 0x2_0000, 0x88a7_b3f6),
    rom("trog_ii_u-95_la-1.u95", 0x20_0000, 0x2_0000, 0xf3ba_2838),
    rom("trog_ii_u-96_la-1.u96", 0x22_0000, 0x2_0000, 0xcfed_2e77),
    rom("trogu97.pa4", 0x24_0000, 0x2_0000, 0xf94b_77c1),
    rom("trog_ii_u-90_la-1.u90", 0x28_0000, 0x2_0000, 0x16e0_6753),
    rom("trog_ii_u-91_la-1.u91", 0x2a_0000, 0x2_0000, 0x880a_02c7),
];

static TROG_MAIN: &[RomEntry] = &[
    rom_b16("trog_ii_u-105_la-5.u105", 0xc_0000, 0x2_0000, 0xd62c_c51a),
    rom_b16("trog_ii_u-89_la-5.u89", 0xc_0001, 0x2_0000, 0xedde_0bc8),
];
static TROG4_MAIN: &[RomEntry] = &[
    rom_b16("trog_ii_u-105_la-4.u105", 0xc_0000, 0x2_0000, 0xe609_5189),
    rom_b16("trog_ii_u-89_la-4.u89", 0xc_0001, 0x2_0000, 0xfdd7_cc65),
];
static TROG3_MAIN: &[RomEntry] = &[
    rom_b16("trog_ii_u-105_la-3.u105", 0xc_0000, 0x2_0000, 0xd09c_ea97),
    rom_b16("trog_ii_u-89_la-3.u89", 0xc_0001, 0x2_0000, 0xa61e_3572),
];
static TROG3A_MAIN: &[RomEntry] = &[
    rom_b16("trog_ii_u-105_la-3.u105", 0xc_0000, 0x2_0000, 0x9b38_41dd),
    rom_b16("trog_ii_u-89_la-3.u89", 0xc_0001, 0x2_0000, 0x9c0e_6542),
];
static TROGPA6_MAIN: &[RomEntry] = &[
    rom_b16("trog_ii_u-105_rev.6.u105", 0xc_0000, 0x2_0000, 0x71ad_1903),
    rom_b16("trog_ii_u-89_rev.6.u89", 0xc_0001, 0x2_0000, 0x0447_3da8),
];
static TROGPA5_MAIN: &[RomEntry] = &[
    rom_b16("trog_ii_u-105_rev.5.u105", 0xc_0000, 0x2_0000, 0xda64_5900),
    rom_b16("trog_ii_u-89_rev.5.u89", 0xc_0001, 0x2_0000, 0xd42d_0f71),
];
static TROGPA4_MAIN: &[RomEntry] = &[
    rom_b16("u105-pa4", 0xc_0000, 0x2_0000, 0x526a_3f5b),
    rom_b16("u89-pa4", 0xc_0001, 0x2_0000, 0x38d6_8685),
];

// Maze (Trog bootleg): ROM "1" is 256 KiB containing four 64 KiB banks expanded in driver create.
static MAZEBL_SND: &[RomEntry] = &[rom("1", 0x1_0000, 0x4_0000, 0xcf3a_206e)];
static MAZEBL_MAIN: &[RomEntry] =
    &[rom_b16("2", 0xc_0000, 0x2_0000, 0xe609_5189), rom_b16("3", 0xc_0001, 0x2_0000, 0xfdd7_cc65)];
static MAZEBL_GFX: &[RomEntry] = &[
    rom("4", 0x00_0000, 0x8_0000, 0xdd7c_d402),
    rom("6", 0x08_0000, 0x4_0000, 0x9c00_1d17),
    rom("5", 0x20_0000, 0x8_0000, 0xe036_e21a),
    rom("7", 0x28_0000, 0x4_0000, 0xc5ce_99fa),
];

macro_rules! cvsd_regions {
    ($name:ident, $main:expr, $snd:expr, $gfx:expr) => {
        static $name: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "cvsd_cpu",
                total_size: 0x9_0000,
                fill_byte: 0xFF,
                entries: $snd,
            },
            RomRegionDesc {
                name: "maindata",
                total_size: 0x10_0000,
                fill_byte: 0xFF,
                entries: $main,
            },
            RomRegionDesc { name: "gfx", total_size: 0x80_0000, fill_byte: 0x00, entries: $gfx },
        ];
    };
}

cvsd_regions!(TROG_REGIONS, TROG_MAIN, TROG_SND, TROG_GFX_LA1);
cvsd_regions!(TROG4_REGIONS, TROG4_MAIN, TROG_SND, TROG_GFX_LA1);
cvsd_regions!(TROG3_REGIONS, TROG3_MAIN, TROG_SND, TROG_GFX_LA1);
cvsd_regions!(TROG3A_REGIONS, TROG3A_MAIN, TROG_SND, TROG_GFX_LA1);
cvsd_regions!(TROGPA6_REGIONS, TROGPA6_MAIN, TROG_SND, TROG_GFX_PA5);
cvsd_regions!(TROGPA5_REGIONS, TROGPA5_MAIN, TROG_SND, TROG_GFX_PA5);
cvsd_regions!(TROGPA4_REGIONS, TROGPA4_MAIN, TROG_SND, TROG_GFX_PA4);
cvsd_regions!(MAZEBL_REGIONS, MAZEBL_MAIN, MAZEBL_SND, MAZEBL_GFX);

// ---------------------------------------------------------------------------
// Smash T.V. (Y-Unit 6bpp CVSD, 5 sets)
// ---------------------------------------------------------------------------

static SMASHTV_SND_SL2: &[RomEntry] = &[
    rom("sl2_smash_tv_sound_rom_u4.u4", 0x1_0000, 0x1_0000, 0x29d3_f6c8),
    rom("sl2_smash_tv_sound_rom_u4.u4", 0x2_0000, 0x1_0000, 0x29d3_f6c8),
    rom("sl2_smash_tv_sound_rom_u19.u19", 0x3_0000, 0x1_0000, 0xac5a_402a),
    rom("sl2_smash_tv_sound_rom_u19.u19", 0x4_0000, 0x1_0000, 0xac5a_402a),
    rom("sl2_smash_tv_sound_rom_u20.u20", 0x5_0000, 0x1_0000, 0x875c_66d9),
    rom("sl2_smash_tv_sound_rom_u20.u20", 0x6_0000, 0x1_0000, 0x875c_66d9),
];

static SMASHTV_SND_SL1: &[RomEntry] = &[
    rom("sl1_smash_tv_sound_rom_u4.u4", 0x1_0000, 0x1_0000, 0xa337_0987),
    rom("sl1_smash_tv_sound_rom_u4.u4", 0x2_0000, 0x1_0000, 0xa337_0987),
    rom("sl1_smash_tv_sound_rom_u19.u19", 0x3_0000, 0x1_0000, 0xac5a_402a),
    rom("sl1_smash_tv_sound_rom_u19.u19", 0x4_0000, 0x1_0000, 0xac5a_402a),
    rom("sl1_smash_tv_sound_rom_u20.u20", 0x5_0000, 0x1_0000, 0x875c_66d9),
    rom("sl1_smash_tv_sound_rom_u20.u20", 0x6_0000, 0x1_0000, 0x875c_66d9),
];

static SMASHTV_GFX: &[RomEntry] = &[
    rom("la1_smash_tv_game_rom_u111.u111", 0x00_0000, 0x2_0000, 0x72f0_ba84),
    rom("la1_smash_tv_game_rom_u112.u112", 0x02_0000, 0x2_0000, 0x436f_0283),
    rom("la1_smash_tv_game_rom_u113.u113", 0x04_0000, 0x2_0000, 0x4a4b_8110),
    rom("la1_smash_tv_game_rom_u95.u95", 0x20_0000, 0x2_0000, 0xe864_a44b),
    rom("la1_smash_tv_game_rom_u96.u96", 0x22_0000, 0x2_0000, 0x1555_5ea7),
    rom("la1_smash_tv_game_rom_u97.u97", 0x24_0000, 0x2_0000, 0xccac_9d9e),
    rom("la1_smash_tv_game_rom_u106.u106", 0x40_0000, 0x2_0000, 0x5c71_8361),
    rom("la1_smash_tv_game_rom_u107.u107", 0x42_0000, 0x2_0000, 0x0fba_1e36),
    rom("la1_smash_tv_game_rom_u108.u108", 0x44_0000, 0x2_0000, 0xcb0a_092f),
];

static SMASHTV_MAIN: &[RomEntry] = &[
    rom_b16("la8_smash_tv_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x48cd_793f),
    rom_b16("la8_smash_tv_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0x8e7f_e463),
];
static SMASHTV6_MAIN: &[RomEntry] = &[
    rom_b16("la6_smash_tv_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0xf166_6017),
    rom_b16("la6_smash_tv_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0x908a_ca5d),
];
static SMASHTV5_MAIN: &[RomEntry] = &[
    rom_b16("la5_smash_tv_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x81f5_64b9),
    rom_b16("la5_smash_tv_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0xe501_7d25),
];
static SMASHTV4_MAIN: &[RomEntry] = &[
    rom_b16("la4_smash_tv_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0xa50c_cb71),
    rom_b16("la4_smash_tv_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0xef0b_0279),
];
static SMASHTV3_MAIN: &[RomEntry] = &[
    rom_b16("la3_smash_tv_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x33b6_26c3),
    rom_b16("la3_smash_tv_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0x5f6f_bc25),
];

cvsd_regions!(SMASHTV_REGIONS, SMASHTV_MAIN, SMASHTV_SND_SL2, SMASHTV_GFX);
cvsd_regions!(SMASHTV6_REGIONS, SMASHTV6_MAIN, SMASHTV_SND_SL2, SMASHTV_GFX);
cvsd_regions!(SMASHTV5_REGIONS, SMASHTV5_MAIN, SMASHTV_SND_SL2, SMASHTV_GFX);
cvsd_regions!(SMASHTV4_REGIONS, SMASHTV4_MAIN, SMASHTV_SND_SL2, SMASHTV_GFX);
cvsd_regions!(SMASHTV3_REGIONS, SMASHTV3_MAIN, SMASHTV_SND_SL1, SMASHTV_GFX);

// ---------------------------------------------------------------------------
// High Impact Football (Y-Unit 6bpp CVSD, 6 sets)
// ---------------------------------------------------------------------------

static HIIMPACT_SND: &[RomEntry] = &[
    rom("sl1_high_impact_sound_u4.u4", 0x1_0000, 0x2_0000, 0x28ef_fd6a),
    rom("sl1_high_impact_sound_u19.u19", 0x3_0000, 0x2_0000, 0x0ea2_2c89),
    rom("sl1_high_impact_sound_u20.u20", 0x5_0000, 0x2_0000, 0x4e74_7ab5),
];

static HIIMPACT_GFX: &[RomEntry] = &[
    rom("la1_high_impact_game_rom_u111.u111", 0x00_0000, 0x2_0000, 0x4956_0560),
    rom("la1_high_impact_game_rom_u112.u112", 0x02_0000, 0x2_0000, 0x4dd8_79dc),
    rom("la1_high_impact_game_rom_u113.u113", 0x04_0000, 0x2_0000, 0xb67a_eb70),
    rom("la1_high_impact_game_rom_u114.u114", 0x06_0000, 0x2_0000, 0x9a4b_c44b),
    rom("la1_high_impact_game_rom_u95.u95", 0x20_0000, 0x2_0000, 0xe135_2dc0),
    rom("la1_high_impact_game_rom_u96.u96", 0x22_0000, 0x2_0000, 0x197d_0f34),
    rom("la1_high_impact_game_rom_u97.u97", 0x24_0000, 0x2_0000, 0x908e_a575),
    rom("la1_high_impact_game_rom_u98.u98", 0x26_0000, 0x2_0000, 0x6dcb_ab11),
    rom("la1_high_impact_game_rom_u106.u106", 0x40_0000, 0x2_0000, 0x7d0e_ad0d),
    rom("la1_high_impact_game_rom_u107.u107", 0x42_0000, 0x2_0000, 0xef48_e8fa),
    rom("la1_high_impact_game_rom_u108.u108", 0x44_0000, 0x2_0000, 0x5f36_3e12),
    rom("la1_high_impact_game_rom_u109.u109", 0x46_0000, 0x2_0000, 0x3689_fbbc),
];

static HIIMPACT_MAIN: &[RomEntry] = &[
    rom_b16("la5_high_impact_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x104c_30e7),
    rom_b16("la5_high_impact_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0x07aa_0010),
];
static HIIMPACT4_MAIN: &[RomEntry] = &[
    rom_b16("la4_high_impact_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x5f67_f823),
    rom_b16("la4_high_impact_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0x404d_260b),
];
static HIIMPACT3_MAIN: &[RomEntry] = &[
    rom_b16("la3_high_impact_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0xb919_0c4a),
    rom_b16("la3_high_impact_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0x1cbc_72a5),
];
static HIIMPACT2_MAIN: &[RomEntry] = &[
    rom_b16("la2_high_impact_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x25d8_3ba1),
    rom_b16("la2_high_impact_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0x811f_1253),
];
static HIIMPACT1_MAIN: &[RomEntry] = &[
    rom_b16("la1_high_impact_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0xe862_28ba),
    rom_b16("la1_high_impact_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0xf23e_972e),
];
static HIIMPACTP_MAIN: &[RomEntry] = &[
    rom_b16("pa1_high_impact_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x79ef_9a35),
    rom_b16("pa1_high_impact_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0x2bd3_de30),
];

cvsd_regions!(HIIMPACT_REGIONS, HIIMPACT_MAIN, HIIMPACT_SND, HIIMPACT_GFX);
cvsd_regions!(HIIMPACT4_REGIONS, HIIMPACT4_MAIN, HIIMPACT_SND, HIIMPACT_GFX);
cvsd_regions!(HIIMPACT3_REGIONS, HIIMPACT3_MAIN, HIIMPACT_SND, HIIMPACT_GFX);
cvsd_regions!(HIIMPACT2_REGIONS, HIIMPACT2_MAIN, HIIMPACT_SND, HIIMPACT_GFX);
cvsd_regions!(HIIMPACT1_REGIONS, HIIMPACT1_MAIN, HIIMPACT_SND, HIIMPACT_GFX);
cvsd_regions!(HIIMPACTP_REGIONS, HIIMPACTP_MAIN, HIIMPACT_SND, HIIMPACT_GFX);

// ---------------------------------------------------------------------------
// Super High Impact (Y-Unit 6bpp CVSD, 5 sets)
// ---------------------------------------------------------------------------

static SHIMPACT_SND: &[RomEntry] = &[
    rom("sl1_super_high_impact_u4_sound_rom.u4", 0x1_0000, 0x2_0000, 0x1e5a_012c),
    rom("sl1_super_high_impact_u19_sound_rom.u19", 0x3_0000, 0x2_0000, 0x10f9_684e),
    rom("sl1_super_high_impact_u20_sound_rom.u20", 0x5_0000, 0x2_0000, 0x1b4a_71c1),
];

static SHIMPACT_GFX_LA1: &[RomEntry] = &[
    rom("la1_super_high_impact_game_rom_u111.u111", 0x00_0000, 0x4_0000, 0x80ae_2a86),
    rom("la1_super_high_impact_game_rom_u112.u112", 0x04_0000, 0x4_0000, 0x3ffc_27e9),
    rom("la1_super_high_impact_game_rom_u113.u113", 0x08_0000, 0x4_0000, 0x0154_9d00),
    rom("la1_super_high_impact_game_rom_u114.u114", 0x0c_0000, 0x4_0000, 0xa68a_f319),
    rom("la1_super_high_impact_game_rom_u95.u95", 0x20_0000, 0x4_0000, 0xe8f5_6ef5),
    rom("la1_super_high_impact_game_rom_u96.u96", 0x24_0000, 0x4_0000, 0x24ed_04f9),
    rom("la1_super_high_impact_game_rom_u97.u97", 0x28_0000, 0x4_0000, 0xdd7f_41a9),
    rom("la1_super_high_impact_game_rom_u98.u98", 0x2c_0000, 0x4_0000, 0x23ef_65dd),
    rom("la1_super_high_impact_game_rom_u106.u106", 0x40_0000, 0x4_0000, 0x6f5b_f337),
    rom("la1_super_high_impact_game_rom_u107.u107", 0x44_0000, 0x4_0000, 0xa881_5dad),
    rom("la1_super_high_impact_game_rom_u108.u108", 0x48_0000, 0x4_0000, 0xd396_85a3),
    rom("la1_super_high_impact_game_rom_u109.u109", 0x4c_0000, 0x4_0000, 0x36e0_b2b2),
];

static SHIMPACT_GFX_P3: &[RomEntry] = &[
    rom("proto3_super_high_impact_game_rom_u111.u111", 0x00_0000, 0x4_0000, 0x80ae_2a86),
    rom("proto3_super_high_impact_game_rom_u112.u112", 0x04_0000, 0x4_0000, 0x3ffc_27e9),
    rom("proto3_super_high_impact_game_rom_u113.u113", 0x08_0000, 0x4_0000, 0x0154_9d00),
    rom("proto3_super_high_impact_game_rom_u114.u114", 0x0c_0000, 0x4_0000, 0x56f9_6a67),
    rom("proto3_super_high_impact_game_rom_u95.u95", 0x20_0000, 0x4_0000, 0xe8f5_6ef5),
    rom("proto3_super_high_impact_game_rom_u96.u96", 0x24_0000, 0x4_0000, 0x24ed_04f9),
    rom("proto3_super_high_impact_game_rom_u97.u97", 0x28_0000, 0x4_0000, 0xdd7f_41a9),
    rom("proto3_super_high_impact_game_rom_u98.u98", 0x2c_0000, 0x4_0000, 0x2841_8723),
    rom("proto3_super_high_impact_game_rom_u106.u106", 0x40_0000, 0x4_0000, 0x6f5b_f337),
    rom("proto3_super_high_impact_game_rom_u107.u107", 0x44_0000, 0x4_0000, 0xa881_5dad),
    rom("proto3_super_high_impact_game_rom_u108.u108", 0x48_0000, 0x4_0000, 0xd396_85a3),
    rom("proto3_super_high_impact_game_rom_u109.u109", 0x4c_0000, 0x4_0000, 0x58f7_1141),
];

static SHIMPACT_MAIN: &[RomEntry] = &[
    rom_b16("la2_super_high_impact_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x7f1a_1d1c),
    rom_b16("la2_super_high_impact_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0xa348_fcb9),
];
static SHIMPACTL1_MAIN: &[RomEntry] = &[
    rom_b16("la1_super_high_impact_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0xf2cf_8de3),
    rom_b16("la1_super_high_impact_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0xf97d_9b01),
];
static SHIMPACTP6_MAIN: &[RomEntry] = &[
    rom_b16("proto6_super_high_impact_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x33e1_978d),
    rom_b16("proto6_super_high_impact_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0x6c07_0978),
];
static SHIMPACTP5_MAIN: &[RomEntry] = &[
    rom_b16("proto5_super_high_impact_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x4342_cd45),
    rom_b16("proto5_super_high_impact_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0xcda4_7b73),
];
static SHIMPACTP4_MAIN: &[RomEntry] = &[
    rom_b16("proto4_super_high_impact_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x770b_31ce),
    rom_b16("proto4_super_high_impact_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0x96b6_22a5),
];

cvsd_regions!(SHIMPACT_REGIONS, SHIMPACT_MAIN, SHIMPACT_SND, SHIMPACT_GFX_LA1);
cvsd_regions!(SHIMPACTL1_REGIONS, SHIMPACTL1_MAIN, SHIMPACT_SND, SHIMPACT_GFX_LA1);
cvsd_regions!(SHIMPACTP6_REGIONS, SHIMPACTP6_MAIN, SHIMPACT_SND, SHIMPACT_GFX_LA1);
cvsd_regions!(SHIMPACTP5_REGIONS, SHIMPACTP5_MAIN, SHIMPACT_SND, SHIMPACT_GFX_P3);
cvsd_regions!(SHIMPACTP4_REGIONS, SHIMPACTP4_MAIN, SHIMPACT_SND, SHIMPACT_GFX_P3);

// ---------------------------------------------------------------------------
// Strike Force / Saurian Front (Y-Unit 4bpp fast CVSD, 2 sets)
// ---------------------------------------------------------------------------

static STRKFORC_SND: &[RomEntry] = &[
    rom("sl1_strike_force_sound_rom_u4.u4", 0x1_0000, 0x1_0000, 0x8f74_7312),
    rom("sl1_strike_force_sound_rom_u4.u4", 0x2_0000, 0x1_0000, 0x8f74_7312),
    rom("sl1_strike_force_sound_rom_u19.u19", 0x3_0000, 0x1_0000, 0xafb2_9926),
    rom("sl1_strike_force_sound_rom_u19.u19", 0x4_0000, 0x1_0000, 0xafb2_9926),
    rom("sl1_strike_force_sound_rom_u20.u20", 0x5_0000, 0x1_0000, 0x1bc9_b746),
    rom("sl1_strike_force_sound_rom_u20.u20", 0x6_0000, 0x1_0000, 0x1bc9_b746),
];

static STRKFORC_MAIN: &[RomEntry] = &[
    rom_b16("la1_strike_force_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x7895_e0e3),
    rom_b16("la1_strike_force_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0x2611_4d9e),
];

static STRKFORC_GFX: &[RomEntry] = &[
    rom("la1_strike_force_game_rom_u111.u111", 0x00_0000, 0x2_0000, 0x878e_fc80),
    rom("la1_strike_force_game_rom_u112.u112", 0x02_0000, 0x2_0000, 0x9339_4399),
    rom("la1_strike_force_game_rom_u113.u113", 0x04_0000, 0x2_0000, 0x9565_a79b),
    rom("la1_strike_force_game_rom_u114.u114", 0x06_0000, 0x2_0000, 0xb711_52da),
    rom("la1_strike_force_game_rom_u106.u106", 0x08_0000, 0x2_0000, 0xa394_d4cf),
    rom("la1_strike_force_game_rom_u107.u107", 0x0a_0000, 0x2_0000, 0xedef_1419),
    rom("la1_strike_force_game_rom_u95.u95", 0x20_0000, 0x2_0000, 0x519c_b2b4),
    rom("la1_strike_force_game_rom_u96.u96", 0x22_0000, 0x2_0000, 0x6121_4796),
    rom("la1_strike_force_game_rom_u97.u97", 0x24_0000, 0x2_0000, 0xeb5d_ee5f),
    rom("la1_strike_force_game_rom_u98.u98", 0x26_0000, 0x2_0000, 0xc5c0_79e7),
    rom("la1_strike_force_game_rom_u90.u90", 0x28_0000, 0x2_0000, 0x607b_cdc0),
    rom("la1_strike_force_game_rom_u91.u91", 0x2a_0000, 0x2_0000, 0xda02_547e),
];

static SAURNFRNT_SND: &[RomEntry] = &[
    rom("pa1_saurian_front_sound_rom_u4.u4", 0x1_0000, 0x1_0000, 0xf22a_09b8),
    rom("pa1_saurian_front_sound_rom_u4.u4", 0x2_0000, 0x1_0000, 0xf22a_09b8),
    rom("pa1_saurian_front_sound_rom_u19.u19", 0x3_0000, 0x1_0000, 0xa2df_ce0f),
    rom("pa1_saurian_front_sound_rom_u19.u19", 0x4_0000, 0x1_0000, 0xa2df_ce0f),
    rom("pa1_saurian_front_sound_rom_u20.u20", 0x5_0000, 0x1_0000, 0xb0e8_f6fd),
    rom("pa1_saurian_front_sound_rom_u20.u20", 0x6_0000, 0x1_0000, 0xb0e8_f6fd),
];

static SAURNFRNT_MAIN: &[RomEntry] = &[
    rom_b16("pa1_saurian_front_game_rom_u105.u105", 0xc_0000, 0x2_0000, 0x6cd4_69f3),
    rom_b16("pa1_saurian_front_game_rom_u89.u89", 0xc_0001, 0x2_0000, 0xbf51_88df),
];

static SAURNFRNT_GFX: &[RomEntry] = &[
    rom("pa1_saurian_front_game_rom_u111.u111", 0x00_0000, 0x2_0000, 0xee7a_733d),
    rom("pa1_saurian_front_game_rom_u112.u112", 0x02_0000, 0x2_0000, 0x3a1a_0656),
    rom("pa1_saurian_front_game_rom_u113.u113", 0x04_0000, 0x2_0000, 0x0cba_3a22),
    rom("pa1_saurian_front_game_rom_u114.u114", 0x06_0000, 0x2_0000, 0x1cce_75a8),
    rom("pa1_saurian_front_game_rom_u106.u106", 0x08_0000, 0x2_0000, 0x5d6a_6c39),
    rom("pa1_saurian_front_game_rom_u107.u107", 0x0a_0000, 0x2_0000, 0x5d17_8b62),
    rom("pa1_saurian_front_game_rom_u95.u95", 0x20_0000, 0x2_0000, 0x8918_d0c3),
    rom("pa1_saurian_front_game_rom_u96.u96", 0x22_0000, 0x2_0000, 0x6de6_e648),
    rom("pa1_saurian_front_game_rom_u97.u97", 0x24_0000, 0x2_0000, 0x6fba_9290),
    rom("pa1_saurian_front_game_rom_u98.u98", 0x26_0000, 0x2_0000, 0x2989_39f9),
    rom("pa1_saurian_front_game_rom_u90.u90", 0x28_0000, 0x2_0000, 0xff87_ab13),
    rom("pa1_saurian_front_game_rom_u91.u91", 0x2a_0000, 0x2_0000, 0x67bd_128a),
];

cvsd_regions!(STRKFORC_REGIONS, STRKFORC_MAIN, STRKFORC_SND, STRKFORC_GFX);
cvsd_regions!(SAURNFRNT_REGIONS, SAURNFRNT_MAIN, SAURNFRNT_SND, SAURNFRNT_GFX);

// ---------------------------------------------------------------------------
// Terminator 2: Judgment Day (Y-Unit 6bpp 50 MHz ADPCM, 6 sets)
// ---------------------------------------------------------------------------

macro_rules! adpcm_regions {
    ($name:ident, $main:expr, $scpu:expr, $soki:expr, $gfx:expr) => {
        static $name: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "adpcm_cpu",
                total_size: 0x5_0000,
                fill_byte: 0xFF,
                entries: $scpu,
            },
            RomRegionDesc {
                name: "adpcm_oki",
                total_size: 0x10_0000,
                fill_byte: 0xFF,
                entries: $soki,
            },
            RomRegionDesc {
                name: "maindata",
                total_size: 0x10_0000,
                fill_byte: 0xFF,
                entries: $main,
            },
            RomRegionDesc { name: "gfx", total_size: 0x80_0000, fill_byte: 0x00, entries: $gfx },
        ];
    };
}

static TERM2_SCPU: &[RomEntry] = &[
    rom("sl1_terminator_2_u3_sound_rom.u3", 0x1_0000, 0x2_0000, 0x73c3_f5c4),
    rom("sl1_terminator_2_u3_sound_rom.u3", 0x3_0000, 0x2_0000, 0x73c3_f5c4),
];

static TERM2_SOKI: &[RomEntry] = &[
    rom("sl1_terminator_2_u12_sound_rom.u12", 0x0_0000, 0x4_0000, 0xe192_a40d),
    rom("sl1_terminator_2_u12_sound_rom.u12", 0x4_0000, 0x4_0000, 0xe192_a40d),
    rom("sl1_terminator_2_u13_sound_rom.u13", 0x8_0000, 0x4_0000, 0x956f_a80b),
    rom("sl1_terminator_2_u13_sound_rom.u13", 0xc_0000, 0x4_0000, 0x956f_a80b),
];

static TERM2_GFX_LA1: &[RomEntry] = &[
    rom("la1_terminator_2_game_rom_u111.u111", 0x00_0000, 0x8_0000, 0x916d_0197),
    rom("la1_terminator_2_game_rom_u112.u112", 0x08_0000, 0x8_0000, 0x39ae_1c87),
    rom("la1_terminator_2_game_rom_u113.u113", 0x10_0000, 0x8_0000, 0xcb50_84e5),
    rom("la1_terminator_2_game_rom_u114.u114", 0x18_0000, 0x8_0000, 0x53c5_16ec),
    rom("la1_terminator_2_game_rom_u95.u95", 0x20_0000, 0x8_0000, 0xdd39_cf73),
    rom("la1_terminator_2_game_rom_u96.u96", 0x28_0000, 0x8_0000, 0x31f4_fd36),
    rom("la1_terminator_2_game_rom_u97.u97", 0x30_0000, 0x8_0000, 0x7f72_e775),
    rom("la1_terminator_2_game_rom_u98.u98", 0x38_0000, 0x8_0000, 0x1a20_ce29),
    rom("la1_terminator_2_game_rom_u106.u106", 0x40_0000, 0x8_0000, 0xf08a_9536),
    rom("la1_terminator_2_game_rom_u107.u107", 0x48_0000, 0x8_0000, 0x268d_4035),
    rom("la1_terminator_2_game_rom_u108.u108", 0x50_0000, 0x8_0000, 0x379f_daed),
    rom("la1_terminator_2_game_rom_u109.u109", 0x58_0000, 0x8_0000, 0x306a_9366),
];

static TERM2_GFX_PA2: &[RomEntry] = &[
    rom("la1_terminator_2_game_rom_u111.u111", 0x00_0000, 0x8_0000, 0x916d_0197),
    rom("la1_terminator_2_game_rom_u112.u112", 0x08_0000, 0x8_0000, 0x39ae_1c87),
    rom("la1_terminator_2_game_rom_u113.u113", 0x10_0000, 0x8_0000, 0xcb50_84e5),
    rom("pa1_terminator_2_game_rom_u114.u114", 0x18_0000, 0x8_0000, 0x2c2b_da49),
    rom("la1_terminator_2_game_rom_u95.u95", 0x20_0000, 0x8_0000, 0xdd39_cf73),
    rom("la1_terminator_2_game_rom_u96.u96", 0x28_0000, 0x8_0000, 0x31f4_fd36),
    rom("la1_terminator_2_game_rom_u97.u97", 0x30_0000, 0x8_0000, 0x7f72_e775),
    rom("pa1_terminator_2_game_rom_u98.u98", 0x38_0000, 0x8_0000, 0x3f80_a9b2),
    rom("la1_terminator_2_game_rom_u106.u106", 0x40_0000, 0x8_0000, 0xf08a_9536),
    rom("la1_terminator_2_game_rom_u107.u107", 0x48_0000, 0x8_0000, 0x268d_4035),
    rom("la1_terminator_2_game_rom_u108.u108", 0x50_0000, 0x8_0000, 0x379f_daed),
    rom("pa2_terminator_2_game_rom_u109.u109", 0x58_0000, 0x8_0000, 0x8d11_5894),
];

static TERM2_GFX_LG1: &[RomEntry] = &[
    rom("la1_terminator_2_game_rom_u111.u111", 0x00_0000, 0x8_0000, 0x916d_0197),
    rom("la1_terminator_2_game_rom_u112.u112", 0x08_0000, 0x8_0000, 0x39ae_1c87),
    rom("la1_terminator_2_game_rom_u113.u113", 0x10_0000, 0x8_0000, 0xcb50_84e5),
    rom("lg1_terminator_2_game_rom_u114.u114", 0x18_0000, 0x8_0000, 0x1f0c_6d8f),
    rom("la1_terminator_2_game_rom_u95.u95", 0x20_0000, 0x8_0000, 0xdd39_cf73),
    rom("la1_terminator_2_game_rom_u96.u96", 0x28_0000, 0x8_0000, 0x31f4_fd36),
    rom("la1_terminator_2_game_rom_u97.u97", 0x30_0000, 0x8_0000, 0x7f72_e775),
    rom("lg1_terminator_2_game_rom_u98.u98", 0x38_0000, 0x8_0000, 0x800c_6205),
    rom("la1_terminator_2_game_rom_u106.u106", 0x40_0000, 0x8_0000, 0xf08a_9536),
    rom("la1_terminator_2_game_rom_u107.u107", 0x48_0000, 0x8_0000, 0x268d_4035),
    rom("la1_terminator_2_game_rom_u108.u108", 0x50_0000, 0x8_0000, 0x379f_daed),
    rom("lg1_terminator_2_game_rom_u109.u109", 0x58_0000, 0x8_0000, 0x70dc_2ff3),
];

static TERM2_MAIN: &[RomEntry] = &[
    rom_b16("la4_terminator_2_game_rom_u105.u105", 0x0_0000, 0x8_0000, 0xd4d8_d884),
    rom_b16("la4_terminator_2_game_rom_u89.u89", 0x0_0001, 0x8_0000, 0x2535_9415),
];
static TERM2LA3_MAIN: &[RomEntry] = &[
    rom_b16("la3_terminator_2_game_rom_u105.u105", 0x0_0000, 0x8_0000, 0x3414_2b28),
    rom_b16("la3_terminator_2_game_rom_u89.u89", 0x0_0001, 0x8_0000, 0x5ffe_a427),
];
static TERM2LA2_MAIN: &[RomEntry] = &[
    rom_b16("la2_terminator_2_game_rom_u105.u105", 0x0_0000, 0x8_0000, 0x7177_de98),
    rom_b16("la2_terminator_2_game_rom_u89.u89", 0x0_0001, 0x8_0000, 0x14d7_b9f5),
];
static TERM2LA1_MAIN: &[RomEntry] = &[
    rom_b16("la1_terminator_2_game_rom_u105.u105", 0x0_0000, 0x8_0000, 0xca52_a8b0),
    rom_b16("la1_terminator_2_game_rom_u89.u89", 0x0_0001, 0x8_0000, 0x0853_5210),
];
static TERM2PA2_MAIN: &[RomEntry] = &[
    rom_b16("pa2_terminator_2_game_rom_u105.u105", 0x0_0000, 0x8_0000, 0xe784_2129),
    rom_b16("pa2_terminator_2_game_rom_u89.u89", 0x0_0001, 0x8_0000, 0x41d5_0e55),
];
static TERM2LG1_MAIN: &[RomEntry] = &[
    rom_b16("lg1_terminator_2_game_rom_u105.u105", 0x0_0000, 0x8_0000, 0x6aad_6389),
    rom_b16("lg1_terminator_2_game_rom_u89.u89", 0x0_0001, 0x8_0000, 0x5a05_2766),
];

adpcm_regions!(TERM2_REGIONS, TERM2_MAIN, TERM2_SCPU, TERM2_SOKI, TERM2_GFX_LA1);
adpcm_regions!(TERM2LA3_REGIONS, TERM2LA3_MAIN, TERM2_SCPU, TERM2_SOKI, TERM2_GFX_LA1);
adpcm_regions!(TERM2LA2_REGIONS, TERM2LA2_MAIN, TERM2_SCPU, TERM2_SOKI, TERM2_GFX_LA1);
adpcm_regions!(TERM2LA1_REGIONS, TERM2LA1_MAIN, TERM2_SCPU, TERM2_SOKI, TERM2_GFX_LA1);
adpcm_regions!(TERM2PA2_REGIONS, TERM2PA2_MAIN, TERM2_SCPU, TERM2_SOKI, TERM2_GFX_PA2);
adpcm_regions!(TERM2LG1_REGIONS, TERM2LG1_MAIN, TERM2_SCPU, TERM2_SOKI, TERM2_GFX_LG1);

// ---------------------------------------------------------------------------
// Mortal Kombat Y-Unit clones (parent = "mk" in midtunit, 12 sets)
// ---------------------------------------------------------------------------

static MKY_SCPU: &[RomEntry] =
    &[rom("l1_mortal_kombat_u3_sound_rom.u3", 0x1_0000, 0x4_0000, 0xc615_844c)];

static MKY_SOKI: &[RomEntry] = &[
    rom("l1_mortal_kombat_u12_sound_rom.u12", 0x0_0000, 0x4_0000, 0x258b_d7f9),
    rom("l1_mortal_kombat_u12_sound_rom.u12", 0x4_0000, 0x4_0000, 0x258b_d7f9),
    rom("l1_mortal_kombat_u13_sound_rom.u13", 0x8_0000, 0x4_0000, 0x7b7e_c3b6),
    rom("l1_mortal_kombat_u13_sound_rom.u13", 0xc_0000, 0x4_0000, 0x7b7e_c3b6),
];

static MKY_GFX: &[RomEntry] = &[
    rom("l1_mortal_kombat_game_rom_u-111.u111", 0x00_0000, 0x8_0000, 0xd170_96c4),
    rom("l1_mortal_kombat_game_rom_u-112.u112", 0x08_0000, 0x8_0000, 0x993b_c2e4),
    rom("l1_mortal_kombat_game_rom_u-113.u113", 0x10_0000, 0x8_0000, 0x6fb9_1ede),
    rom("l1_mortal_kombat_game_rom_u-114.u114", 0x18_0000, 0x8_0000, 0xed1f_f88a),
    rom("l1_mortal_kombat_game_rom_u-95.u95", 0x20_0000, 0x8_0000, 0xa002_a155),
    rom("l1_mortal_kombat_game_rom_u-96.u96", 0x28_0000, 0x8_0000, 0xdcee_8492),
    rom("l1_mortal_kombat_game_rom_u-97.u97", 0x30_0000, 0x8_0000, 0xde88_caef),
    rom("l1_mortal_kombat_game_rom_u-98.u98", 0x38_0000, 0x8_0000, 0x37eb_01b4),
    rom("l1_mortal_kombat_game_rom_u-106.u106", 0x40_0000, 0x8_0000, 0x45ac_af21),
    rom("l1_mortal_kombat_game_rom_u-107.u107", 0x48_0000, 0x8_0000, 0x2a6c_10a0),
    rom("l1_mortal_kombat_game_rom_u-108.u108", 0x50_0000, 0x8_0000, 0x2330_8979),
    rom("l1_mortal_kombat_game_rom_u-109.u109", 0x58_0000, 0x8_0000, 0xcafc_47bb),
];

static MKLA4_MAIN: &[RomEntry] = &[
    rom_b16("l4_mortal_kombat_game_rom_u-105.u105", 0x0_0000, 0x8_0000, 0x29af_348f),
    rom_b16("l4_mortal_kombat_game_rom_u-89.u89", 0x0_0001, 0x8_0000, 0x1ad7_6662),
];
static MKLA3_MAIN: &[RomEntry] = &[
    rom_b16("l3_mortal_kombat_game_rom_u-105.u105", 0x0_0000, 0x8_0000, 0x2ce8_43c5),
    rom_b16("l3_mortal_kombat_game_rom_u-89.u89", 0x0_0001, 0x8_0000, 0x49a4_6e10),
];
static MKLA2_MAIN: &[RomEntry] = &[
    rom_b16("l2_mortal_kombat_game_rom_u-105.u105", 0x0_0000, 0x8_0000, 0x8531_d44e),
    rom_b16("l2_mortal_kombat_game_rom_u-89.u89", 0x0_0001, 0x8_0000, 0xb88d_c26e),
];
static MKLA1_MAIN: &[RomEntry] = &[
    rom_b16("l1_mortal_kombat_game_rom_u-105.u105", 0x0_0000, 0x8_0000, 0xe1f7_b4c9),
    rom_b16("l1_mortal_kombat_game_rom_u-89.u89", 0x0_0001, 0x8_0000, 0x9d38_ac75),
];
static MKPROT9_MAIN: &[RomEntry] = &[
    rom_b16("proto9_mortal_kombat_game_rom_u-105.u105", 0x0_0000, 0x8_0000, 0x2077_2bbd),
    rom_b16("proto9_mortal_kombat_game_rom_u-89.u89", 0x0_0001, 0x8_0000, 0x3238_d45b),
];
static MKPROT8_MAIN: &[RomEntry] = &[
    rom_b16("proto8_mortal_kombat_game_rom_u-105.u105", 0x0_0000, 0x8_0000, 0x2f3c_095d),
    rom_b16("proto8_mortal_kombat_game_rom_u-89.u89", 0x0_0001, 0x8_0000, 0xedcf_217f),
];
static MKPROT4_MAIN: &[RomEntry] = &[
    rom_b16("proto4_mortal_kombat_game_rom_u-105.u105", 0x0_0000, 0x8_0000, 0xd7f8_d78b),
    rom_b16("proto4_mortal_kombat_game_rom_u-89.u89", 0x0_0001, 0x8_0000, 0xa6b5_d6d2),
];
static MKYTURBO_MAIN: &[RomEntry] = &[
    rom_b16("kombo-rom-u105.bin", 0x0_0000, 0x8_0000, 0x80d5_618c),
    rom_b16("kombo-rom-u89.bin", 0x0_0001, 0x8_0000, 0x4507_88e3),
];
static MKYTURBOE_MAIN: &[RomEntry] = &[
    rom_b16("turbo30.u105", 0x0_0000, 0x8_0000, 0x5974_7c59),
    rom_b16("turbo30.u89", 0x0_0001, 0x8_0000, 0x84d6_6a75),
];
static MKNIFTY_MAIN: &[RomEntry] = &[
    rom_b16("nifty.105", 0x0_0000, 0x8_0000, 0xc66f_d38d),
    rom_b16("nifty.89", 0x0_0001, 0x8_0000, 0xbbf8_738d),
];
static MKNIFTY666_MAIN: &[RomEntry] = &[
    rom_b16("mortall_kombo_rom_u105-j4.u105.bin", 0x0_0000, 0x8_0000, 0x243d_8009),
    rom_b16("kombo-u89.u89", 0x0_0001, 0x8_0000, 0x7b26_a6b1),
];

static MKLA3BL_SCPU: &[RomEntry] = &[rom("m1-a003", 0x1_0000, 0x4_0000, 0xc615_844c)];
static MKLA3BL_SOKI: &[RomEntry] = &[
    rom("m1-a001", 0x0_0000, 0x4_0000, 0x258b_d7f9),
    rom("m1-a001", 0x4_0000, 0x4_0000, 0x258b_d7f9),
    rom("m1-a002", 0x8_0000, 0x4_0000, 0x7b7e_c3b6),
    rom("m1-a002", 0xc_0000, 0x4_0000, 0x7b7e_c3b6),
];
static MKLA3BL_MAIN: &[RomEntry] = &[
    rom_b16("ax422-m1-5", 0x0_0000, 0x8_0000, 0x2ce8_43c5),
    rom_b16("ax422-m1-4", 0x0_0001, 0x8_0000, 0x49a4_6e10),
];
static MKLA3BL_GFX: &[RomEntry] = &[
    rom("pw3412-m1-a", 0x00_0000, 0x20_0000, 0x8777_6f14),
    rom("pw3412-m1-b", 0x20_0000, 0x20_0000, 0x3072_4e04),
    rom("pw3412-m1-c", 0x40_0000, 0x20_0000, 0x9661_2f94),
];

adpcm_regions!(MKLA4_REGIONS, MKLA4_MAIN, MKY_SCPU, MKY_SOKI, MKY_GFX);
adpcm_regions!(MKLA3_REGIONS, MKLA3_MAIN, MKY_SCPU, MKY_SOKI, MKY_GFX);
adpcm_regions!(MKLA2_REGIONS, MKLA2_MAIN, MKY_SCPU, MKY_SOKI, MKY_GFX);
adpcm_regions!(MKLA1_REGIONS, MKLA1_MAIN, MKY_SCPU, MKY_SOKI, MKY_GFX);
adpcm_regions!(MKPROT9_REGIONS, MKPROT9_MAIN, MKY_SCPU, MKY_SOKI, MKY_GFX);
adpcm_regions!(MKPROT8_REGIONS, MKPROT8_MAIN, MKY_SCPU, MKY_SOKI, MKY_GFX);
adpcm_regions!(MKPROT4_REGIONS, MKPROT4_MAIN, MKY_SCPU, MKY_SOKI, MKY_GFX);
adpcm_regions!(MKYTURBO_REGIONS, MKYTURBO_MAIN, MKY_SCPU, MKY_SOKI, MKY_GFX);
adpcm_regions!(MKYTURBOE_REGIONS, MKYTURBOE_MAIN, MKY_SCPU, MKY_SOKI, MKY_GFX);
adpcm_regions!(MKNIFTY_REGIONS, MKNIFTY_MAIN, MKY_SCPU, MKY_SOKI, MKY_GFX);
adpcm_regions!(MKNIFTY666_REGIONS, MKNIFTY666_MAIN, MKY_SCPU, MKY_SOKI, MKY_GFX);
adpcm_regions!(MKLA3BL_REGIONS, MKLA3BL_MAIN, MKLA3BL_SCPU, MKLA3BL_SOKI, MKLA3BL_GFX);

// ---------------------------------------------------------------------------
// Total Carnage (Y-Unit 6bpp 48 MHz ADPCM, 3 sets)
// ---------------------------------------------------------------------------

static TOTCARN_SCPU: &[RomEntry] = &[
    rom("sl1_total_carnage_sound_rom_u3.u3", 0x1_0000, 0x2_0000, 0x5bdb_4665),
    rom("sl1_total_carnage_sound_rom_u3.u3", 0x3_0000, 0x2_0000, 0x5bdb_4665),
];

static TOTCARN_SOKI: &[RomEntry] = &[
    rom("sl1_total_carnage_sound_rom_u12.u12", 0x0_0000, 0x4_0000, 0xd000_0ac7),
    rom("sl1_total_carnage_sound_rom_u12.u12", 0x4_0000, 0x4_0000, 0xd000_0ac7),
    rom("sl1_total_carnage_sound_rom_u13.u13", 0x8_0000, 0x4_0000, 0xe48e_6f0c),
    rom("sl1_total_carnage_sound_rom_u13.u13", 0xc_0000, 0x4_0000, 0xe48e_6f0c),
];

static TOTCARN_GFX: &[RomEntry] = &[
    rom("la1_total_carnage_game_rom_u111.u111", 0x00_0000, 0x4_0000, 0x13f3_f231),
    rom("la1_total_carnage_game_rom_u112.u112", 0x04_0000, 0x4_0000, 0x72e4_5007),
    rom("la1_total_carnage_game_rom_u113.u113", 0x08_0000, 0x4_0000, 0x2c8e_c753),
    rom("la1_total_carnage_game_rom_u114.u114", 0x0c_0000, 0x4_0000, 0x6210_c36c),
    rom("la1_total_carnage_game_rom_u95.u95", 0x20_0000, 0x4_0000, 0x579c_aeba),
    rom("la1_total_carnage_game_rom_u96.u96", 0x24_0000, 0x4_0000, 0xf43f_1ffe),
    rom("la1_total_carnage_game_rom_u97.u97", 0x28_0000, 0x4_0000, 0x1675_e50d),
    rom("la1_total_carnage_game_rom_u98.u98", 0x2c_0000, 0x4_0000, 0xab06_c885),
    rom("la1_total_carnage_game_rom_u106.u106", 0x40_0000, 0x4_0000, 0x146e_3863),
    rom("la1_total_carnage_game_rom_u107.u107", 0x44_0000, 0x4_0000, 0x9532_3320),
    rom("la1_total_carnage_game_rom_u108.u108", 0x48_0000, 0x4_0000, 0xed15_2acc),
    rom("la1_total_carnage_game_rom_u109.u109", 0x4c_0000, 0x4_0000, 0x8071_5252),
];

static TOTCARN_MAIN: &[RomEntry] = &[
    rom_b16("la1_total_carnage_game_rom_u105.u105", 0x8_0000, 0x4_0000, 0x7c65_1047),
    rom_b16("la1_total_carnage_game_rom_u89.u89", 0x8_0001, 0x4_0000, 0x6761_daf3),
];
static TOTCARNP2_MAIN: &[RomEntry] = &[
    rom_b16("proto2_total_carnage_game_rom_u105.u105", 0x8_0000, 0x4_0000, 0xe273_d43c),
    rom_b16("proto2_total_carnage_game_rom_u89.u89", 0x8_0001, 0x4_0000, 0xe759_078b),
];
static TOTCARNP1_MAIN: &[RomEntry] = &[
    rom_b16("proto1_total_carnage_game_rom_u105.u105", 0x8_0000, 0x4_0000, 0x7a78_2cae),
    rom_b16("proto1_total_carnage_game_rom_u89.u89", 0x8_0001, 0x4_0000, 0x1c89_9a8d),
];

adpcm_regions!(TOTCARN_REGIONS, TOTCARN_MAIN, TOTCARN_SCPU, TOTCARN_SOKI, TOTCARN_GFX);
adpcm_regions!(TOTCARNP2_REGIONS, TOTCARNP2_MAIN, TOTCARN_SCPU, TOTCARN_SOKI, TOTCARN_GFX);
adpcm_regions!(TOTCARNP1_REGIONS, TOTCARNP1_MAIN, TOTCARN_SCPU, TOTCARN_SOKI, TOTCARN_GFX);

// ---------------------------------------------------------------------------
// Y-Unit Test ROM (1 set)
// ---------------------------------------------------------------------------

static YUNITTST_SND: &[RomEntry] = &[rom_nodump("y_unit_test_snd", 0x0_0000, 0x9_0000)];
static YUNITTST_MAIN: &[RomEntry] = &[
    rom_b16("y_unit_test_u105.u105", 0xc_0000, 0x2_0000, 0xbd29_a7d1),
    rom_b16("y_unit_test_u89.u89", 0xc_0001, 0x2_0000, 0x6db6_e0cd),
];
static YUNITTST_GFX: &[RomEntry] = &[rom_nodump("y_unit_test_gfx", 0x00_0000, 0x80_0000)];

cvsd_regions!(YUNITTST_REGIONS, YUNITTST_MAIN, YUNITTST_SND, YUNITTST_GFX);

// ---------------------------------------------------------------------------
// Complete manifest table (54 sets: 9 parents + 45 clones)
// ---------------------------------------------------------------------------

macro_rules! yunit_set {
    ($short:expr, $parent:expr, $desc:expr, $year:expr, $mfg:expr, $screen:expr, $pl:expr, $btn:expr, $ptr:expr, $ana:expr, $regs:expr) => {
        RomSetDesc {
            shortname: $short,
            parent: $parent,
            bios: None,
            description: $desc,
            year: $year,
            manufacturer: $mfg,
            driver_id: DRIVER_ID,
            screen: $screen,
            players: $pl,
            buttons: $btn,
            uses_pointer: $ptr,
            uses_analog: $ana,
            regions: $regs,
        }
    };
}

/// All 54 audited Williams / Midway Y-Unit and Z-Unit ROM set descriptors.
pub static ROM_SETS: &[RomSetDesc] = &[
    // Narc (Z-Unit, 1 parent + 5 clones)
    yunit_set!(
        "narc",
        None,
        "Narc (rev 7.00)",
        "1988",
        "Williams",
        ZUNIT_SCREEN,
        2,
        4,
        false,
        false,
        NARC_REGIONS
    ),
    yunit_set!(
        "narc6",
        Some("narc"),
        "Narc (rev 6.00)",
        "1988",
        "Williams",
        ZUNIT_SCREEN,
        2,
        4,
        false,
        false,
        NARC6_REGIONS
    ),
    yunit_set!(
        "narc4",
        Some("narc"),
        "Narc (rev 4.00)",
        "1988",
        "Williams",
        ZUNIT_SCREEN,
        2,
        4,
        false,
        false,
        NARC4_REGIONS
    ),
    yunit_set!(
        "narc3",
        Some("narc"),
        "Narc (rev 3.20)",
        "1988",
        "Williams",
        ZUNIT_SCREEN,
        2,
        4,
        false,
        false,
        NARC3_REGIONS
    ),
    yunit_set!(
        "narc2",
        Some("narc"),
        "Narc (rev 2.00)",
        "1988",
        "Williams",
        ZUNIT_SCREEN,
        2,
        4,
        false,
        false,
        NARC2_REGIONS
    ),
    yunit_set!(
        "narc1",
        Some("narc"),
        "Narc (rev 1.80)",
        "1988",
        "Williams",
        ZUNIT_SCREEN,
        2,
        4,
        false,
        false,
        NARC1_REGIONS
    ),
    // Trog (Y-Unit 4bpp CVSD, 1 parent + 7 clones)
    yunit_set!(
        "trog",
        None,
        "Trog (rev LA5 3/29/91)",
        "1990",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        TROG_REGIONS
    ),
    yunit_set!(
        "trog4",
        Some("trog"),
        "Trog (rev LA4 3/11/91)",
        "1990",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        TROG4_REGIONS
    ),
    yunit_set!(
        "trog3",
        Some("trog"),
        "Trog (rev LA3 2/14/91)",
        "1990",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        TROG3_REGIONS
    ),
    yunit_set!(
        "trog3a",
        Some("trog"),
        "Trog (rev LA3 2/10/91)",
        "1990",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        TROG3A_REGIONS
    ),
    yunit_set!(
        "trogpa6",
        Some("trog"),
        "Trog (prototype, rev PA6-PAC 9/09/90)",
        "1990",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        TROGPA6_REGIONS
    ),
    yunit_set!(
        "trogpa5",
        Some("trog"),
        "Trog (prototype, rev PA5-PAC 8/28/90)",
        "1990",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        TROGPA5_REGIONS
    ),
    yunit_set!(
        "trogpa4",
        Some("trog"),
        "Trog (prototype, rev 4.00 7/27/90)",
        "1990",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        TROGPA4_REGIONS
    ),
    yunit_set!(
        "mazebl",
        Some("trog"),
        "Maze (Trog rev LA4 3/11/91 bootleg)",
        "1990",
        "bootleg",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        MAZEBL_REGIONS
    ),
    // Smash T.V. (Y-Unit 6bpp CVSD, twin-stick, 1 parent + 4 clones)
    yunit_set!(
        "smashtv",
        None,
        "Smash T.V. (rev 8.00)",
        "1990",
        "Williams",
        YUNIT_SCREEN,
        2,
        4,
        false,
        true,
        SMASHTV_REGIONS
    ),
    yunit_set!(
        "smashtv6",
        Some("smashtv"),
        "Smash T.V. (rev 6.00)",
        "1990",
        "Williams",
        YUNIT_SCREEN,
        2,
        4,
        false,
        true,
        SMASHTV6_REGIONS
    ),
    yunit_set!(
        "smashtv5",
        Some("smashtv"),
        "Smash T.V. (rev 5.00)",
        "1990",
        "Williams",
        YUNIT_SCREEN,
        2,
        4,
        false,
        true,
        SMASHTV5_REGIONS
    ),
    yunit_set!(
        "smashtv4",
        Some("smashtv"),
        "Smash T.V. (rev 4.00)",
        "1990",
        "Williams",
        YUNIT_SCREEN,
        2,
        4,
        false,
        true,
        SMASHTV4_REGIONS
    ),
    yunit_set!(
        "smashtv3",
        Some("smashtv"),
        "Smash T.V. (rev 3.01)",
        "1990",
        "Williams",
        YUNIT_SCREEN,
        2,
        4,
        false,
        true,
        SMASHTV3_REGIONS
    ),
    // High Impact Football (Y-Unit 6bpp CVSD, 4P, 1 parent + 5 clones)
    yunit_set!(
        "hiimpact",
        None,
        "High Impact Football (rev LA5 02/15/91)",
        "1990",
        "Williams",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        HIIMPACT_REGIONS
    ),
    yunit_set!(
        "hiimpact4",
        Some("hiimpact"),
        "High Impact Football (rev LA4 02/04/91)",
        "1990",
        "Williams",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        HIIMPACT4_REGIONS
    ),
    yunit_set!(
        "hiimpact3",
        Some("hiimpact"),
        "High Impact Football (rev LA3 12/27/90)",
        "1990",
        "Williams",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        HIIMPACT3_REGIONS
    ),
    yunit_set!(
        "hiimpact2",
        Some("hiimpact"),
        "High Impact Football (rev LA2 12/26/90)",
        "1990",
        "Williams",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        HIIMPACT2_REGIONS
    ),
    yunit_set!(
        "hiimpact1",
        Some("hiimpact"),
        "High Impact Football (rev LA1 12/16/90)",
        "1990",
        "Williams",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        HIIMPACT1_REGIONS
    ),
    yunit_set!(
        "hiimpactp",
        Some("hiimpact"),
        "High Impact Football (prototype, revision0 proto 8.6 12/09/90)",
        "1990",
        "Williams",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        HIIMPACTP_REGIONS
    ),
    // Super High Impact (Y-Unit 6bpp CVSD, 4P, 1 parent + 4 clones)
    yunit_set!(
        "shimpact",
        None,
        "Super High Impact (rev LA2 10/22/91)",
        "1991",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        SHIMPACT_REGIONS
    ),
    yunit_set!(
        "shimpactl1",
        Some("shimpact"),
        "Super High Impact (rev LA1 09/30/91)",
        "1991",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        SHIMPACTL1_REGIONS
    ),
    yunit_set!(
        "shimpactp6",
        Some("shimpact"),
        "Super High Impact (prototype, proto 6.0 09/23/91)",
        "1991",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        SHIMPACTP6_REGIONS
    ),
    yunit_set!(
        "shimpactp5",
        Some("shimpact"),
        "Super High Impact (prototype, proto 5.0 09/15/91)",
        "1991",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        SHIMPACTP5_REGIONS
    ),
    yunit_set!(
        "shimpactp4",
        Some("shimpact"),
        "Super High Impact (prototype, proto 4.0 09/10/91)",
        "1991",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        SHIMPACTP4_REGIONS
    ),
    // Strike Force / Saurian Front (Y-Unit 4bpp 48 MHz CVSD, 1 parent + 1 clone)
    yunit_set!(
        "strkforc",
        None,
        "Strike Force (rev 1 02/25/91)",
        "1991",
        "Midway",
        YUNIT_SCREEN,
        2,
        3,
        false,
        false,
        STRKFORC_REGIONS
    ),
    yunit_set!(
        "saurnfrnt",
        Some("strkforc"),
        "Saurian Front (proto v5.0 8/07/90)",
        "1991",
        "Williams",
        YUNIT_SCREEN,
        2,
        3,
        false,
        false,
        SAURNFRNT_REGIONS
    ),
    // Terminator 2: Judgment Day (Y-Unit 6bpp 50 MHz ADPCM, light-gun, 1 parent + 5 clones)
    yunit_set!(
        "term2",
        None,
        "Terminator 2 - Judgment Day (rev LA4 08/03/92)",
        "1991",
        "Midway",
        YUNIT_SCREEN,
        2,
        2,
        true,
        true,
        TERM2_REGIONS
    ),
    yunit_set!(
        "term2la3",
        Some("term2"),
        "Terminator 2 - Judgment Day (rev LA3 03/27/92)",
        "1991",
        "Midway",
        YUNIT_SCREEN,
        2,
        2,
        true,
        true,
        TERM2LA3_REGIONS
    ),
    yunit_set!(
        "term2la2",
        Some("term2"),
        "Terminator 2 - Judgment Day (rev LA2 12/09/91)",
        "1991",
        "Midway",
        YUNIT_SCREEN,
        2,
        2,
        true,
        true,
        TERM2LA2_REGIONS
    ),
    yunit_set!(
        "term2la1",
        Some("term2"),
        "Terminator 2 - Judgment Day (rev LA1 11/01/91)",
        "1991",
        "Midway",
        YUNIT_SCREEN,
        2,
        2,
        true,
        true,
        TERM2LA1_REGIONS
    ),
    yunit_set!(
        "term2pa2",
        Some("term2"),
        "Terminator 2 - Judgment Day (prototype, rev PA2 10/18/91)",
        "1991",
        "Midway",
        YUNIT_SCREEN,
        2,
        2,
        true,
        true,
        TERM2PA2_REGIONS
    ),
    yunit_set!(
        "term2lg1",
        Some("term2"),
        "Terminator 2 - Judgment Day (German, rev LG1 11/04/91)",
        "1991",
        "Midway",
        YUNIT_SCREEN,
        2,
        2,
        true,
        true,
        TERM2LG1_REGIONS
    ),
    // Mortal Kombat Y-Unit clones (parent = "mk" in midtunit, 12 clones)
    yunit_set!(
        "mkla4",
        Some("mk"),
        "Mortal Kombat (rev 4.0 09/28/92)",
        "1992",
        "Midway",
        YUNIT_SCREEN,
        2,
        6,
        false,
        false,
        MKLA4_REGIONS
    ),
    yunit_set!(
        "mkla3",
        Some("mk"),
        "Mortal Kombat (rev 3.0 08/31/92)",
        "1992",
        "Midway",
        YUNIT_SCREEN,
        2,
        6,
        false,
        false,
        MKLA3_REGIONS
    ),
    yunit_set!(
        "mkla2",
        Some("mk"),
        "Mortal Kombat (rev 2.0 08/18/92)",
        "1992",
        "Midway",
        YUNIT_SCREEN,
        2,
        6,
        false,
        false,
        MKLA2_REGIONS
    ),
    yunit_set!(
        "mkla1",
        Some("mk"),
        "Mortal Kombat (rev 1.0 08/09/92)",
        "1992",
        "Midway",
        YUNIT_SCREEN,
        2,
        6,
        false,
        false,
        MKLA1_REGIONS
    ),
    yunit_set!(
        "mkprot9",
        Some("mk"),
        "Mortal Kombat (prototype, rev 9.0 07/28/92)",
        "1992",
        "Midway",
        YUNIT_SCREEN,
        2,
        6,
        false,
        false,
        MKPROT9_REGIONS
    ),
    yunit_set!(
        "mkprot8",
        Some("mk"),
        "Mortal Kombat (prototype, rev 8.0 07/21/92)",
        "1992",
        "Midway",
        YUNIT_SCREEN,
        2,
        6,
        false,
        false,
        MKPROT8_REGIONS
    ),
    yunit_set!(
        "mkprot4",
        Some("mk"),
        "Mortal Kombat (prototype, rev 4.0 07/14/92)",
        "1992",
        "Midway",
        YUNIT_SCREEN,
        2,
        6,
        false,
        false,
        MKPROT4_REGIONS
    ),
    yunit_set!(
        "mkyturbo",
        Some("mk"),
        "Mortal Kombat (Turbo 3.1 09/09/93, hack)",
        "1992",
        "hack",
        YUNIT_SCREEN,
        2,
        6,
        false,
        false,
        MKYTURBO_REGIONS
    ),
    yunit_set!(
        "mkyturboe",
        Some("mk"),
        "Mortal Kombat (Turbo 3.0 08/31/92, hack)",
        "1992",
        "hack",
        YUNIT_SCREEN,
        2,
        6,
        false,
        false,
        MKYTURBOE_REGIONS
    ),
    yunit_set!(
        "mknifty",
        Some("mk"),
        "Mortal Kombat (Nifty Kombo, hack)",
        "1992",
        "hack",
        YUNIT_SCREEN,
        2,
        6,
        false,
        false,
        MKNIFTY_REGIONS
    ),
    yunit_set!(
        "mknifty666",
        Some("mk"),
        "Mortal Kombat (Nifty Kombo 666, hack)",
        "1992",
        "hack",
        YUNIT_SCREEN,
        2,
        6,
        false,
        false,
        MKNIFTY666_REGIONS
    ),
    yunit_set!(
        "mkla3bl",
        Some("mk"),
        "Mortal Kombat (Victor bootleg of rev 3.0 08/31/92)",
        "1992",
        "bootleg (Victor)",
        YUNIT_SCREEN,
        2,
        6,
        false,
        false,
        MKLA3BL_REGIONS
    ),
    // Total Carnage (Y-Unit 6bpp 48 MHz ADPCM, twin-stick, 1 parent + 2 clones)
    yunit_set!(
        "totcarn",
        None,
        "Total Carnage (rev LA1 03/10/92)",
        "1992",
        "Midway",
        YUNIT_SCREEN,
        2,
        4,
        false,
        true,
        TOTCARN_REGIONS
    ),
    yunit_set!(
        "totcarnp2",
        Some("totcarn"),
        "Total Carnage (prototype, proto v 2.0 02/10/92)",
        "1992",
        "Midway",
        YUNIT_SCREEN,
        2,
        4,
        false,
        true,
        TOTCARNP2_REGIONS
    ),
    yunit_set!(
        "totcarnp1",
        Some("totcarn"),
        "Total Carnage (prototype, proto v 1.0 01/25/92)",
        "1992",
        "Midway",
        YUNIT_SCREEN,
        2,
        4,
        false,
        true,
        TOTCARNP1_REGIONS
    ),
    // Y-Unit Test ROM (1 parent)
    yunit_set!(
        "yunittst",
        None,
        "Y-Unit Test ROM (v1.40)",
        "199?",
        "Midway",
        YUNIT_SCREEN,
        4,
        1,
        false,
        false,
        YUNITTST_REGIONS
    ),
];
