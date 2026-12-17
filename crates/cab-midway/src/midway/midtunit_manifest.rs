//! Midway T-Unit (`midtunit`) audited MAME `mame0289` ROM set manifests.
//!
//! Covers all 29 working T-Unit sets (5 parents + 24 clones) from
//! `src/mame/williams/midtunit.cpp` (BSD-3-Clause):
//! - Mortal Kombat T-Unit (`mk`, `mkr4`, `mktturbo`)
//! - Mortal Kombat II (`mk2`, `mk2r32e`, `mk2r31e`, `mk2r30`, `mk2r21`, `mk2r20`, `mk2r14`,
//!   `mk2r11`, `mk2r42`, `mk2r91`, `mk2chal`)
//! - Judge Dredd prototype (`jdreddp`)
//! - NBA Jam (`nbajam`, `nbajamr2`, `nbajamr1`, `nbajamp2`, `nbajamp1`)
//! - NBA Jam Tournament Edition (`nbajamte`, `nbajamte4`, `nbajamte3`, `nbajamte3a`,
//!   `nbajamte2`, `nbajamte2a`, `nbajamte1`, `nbajamtep2`, `nbajamten`)

#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Board driver identifier for Midway T-Unit hardware.
pub const DRIVER_ID: &str = "midtunit";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Midway T-Unit";

/// Visible screen width in pixels.
pub const SCREEN_W: u32 = 400;
/// Visible screen height in pixels.
pub const SCREEN_H: u32 = 254;
/// Exact vertical refresh rate (`8 MHz / (506 * 289) = 54.70684 Hz`).
pub const REFRESH_HZ: f64 = 8_000_000.0 / (506.0 * 289.0);

const SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const fn rom(
    name: &'static str,
    offset: usize,
    size: usize,
    crc32: u32,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

// ---------------------------------------------------------------------------
// Mortal Kombat T-Unit (mk + 2 clones)
// ---------------------------------------------------------------------------

static MK_ADPCM_CPU: [RomEntry; 1] =
    [rom("sl1_mortal_kombat_u3_sound_rom.u3", 0x1_0000, 0x4_0000, 0xC615_844C, RomFlags::NONE)];

static MK_ADPCM_OKI: [RomEntry; 4] = [
    rom("sl1_mortal_kombat_u12_sound_rom.u12", 0x0_0000, 0x4_0000, 0x258B_D7F9, RomFlags::NONE),
    rom("sl1_mortal_kombat_u12_sound_rom.u12", 0x4_0000, 0x4_0000, 0x258B_D7F9, RomFlags::NONE),
    rom("sl1_mortal_kombat_u13_sound_rom.u13", 0x8_0000, 0x4_0000, 0x7B7E_C3B6, RomFlags::NONE),
    rom("sl1_mortal_kombat_u13_sound_rom.u13", 0xC_0000, 0x4_0000, 0x7B7E_C3B6, RomFlags::NONE),
];

static MK_MAIN: [RomEntry; 2] = [
    rom(
        "l5_mortal_kombat_t-unit_uj12_game_rom.uj12",
        0x0_0000,
        0x8_0000,
        0xF499_0BF2,
        RomFlags::SKIP_1,
    ),
    rom(
        "l5_mortal_kombat_t-unit_ug12_game_rom.ug12",
        0x0_0001,
        0x8_0000,
        0xB06A_EAC1,
        RomFlags::SKIP_1,
    ),
];

static MKR4_MAIN: [RomEntry; 2] = [
    rom(
        "l4_mortal_kombat_t-unit_uj12_game_rom.uj12",
        0x0_0000,
        0x8_0000,
        0xA1B6_635A,
        RomFlags::SKIP_1,
    ),
    rom(
        "l4_mortal_kombat_t-unit_ug12_game_rom.ug12",
        0x0_0001,
        0x8_0000,
        0xAA94_F7EA,
        RomFlags::SKIP_1,
    ),
];

static MKTTURBO_MAIN: [RomEntry; 2] = [
    rom("kombo-rom-uj-12.bin", 0x0_0000, 0x8_0000, 0x7A44_1F2D, RomFlags::SKIP_1),
    rom("kombo-rom-ug-12.bin", 0x0_0001, 0x8_0000, 0x45BE_D5A1, RomFlags::SKIP_1),
];

static MK_VIDEO: [RomEntry; 12] = [
    rom(
        "l1_mortal_kombat_t-unit_ug14_game_rom.ug14",
        0x00_0000,
        0x8_0000,
        0x9E00_834E,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_t-unit_uj14_game_rom.uj14",
        0x00_0001,
        0x8_0000,
        0xF4B0_AAA7,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_t-unit_ug19_game_rom.ug19",
        0x00_0002,
        0x8_0000,
        0x2D8C_7BA1,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_t-unit_uj19_game_rom.uj19",
        0x00_0003,
        0x8_0000,
        0x33B9_B7A4,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_t-unit_ug16_game_rom.ug16",
        0x20_0000,
        0x8_0000,
        0x52C9_D1E5,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_t-unit_uj16_game_rom.uj16",
        0x20_0001,
        0x8_0000,
        0xC94C_58CF,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_t-unit_ug20_game_rom.ug20",
        0x20_0002,
        0x8_0000,
        0x2F7E_55D3,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_t-unit_uj20_game_rom.uj20",
        0x20_0003,
        0x8_0000,
        0xEAE9_6DF0,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_t-unit_ug17_game_rom.ug17",
        0x40_0000,
        0x8_0000,
        0xE34F_E253,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_t-unit_uj17_game_rom.uj17",
        0x40_0001,
        0x8_0000,
        0xA56E_12F5,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_t-unit_ug22_game_rom.ug22",
        0x40_0002,
        0x8_0000,
        0xB537_BB4E,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_t-unit_uj22_game_rom.uj22",
        0x40_0003,
        0x8_0000,
        0x5E12_523B,
        RomFlags::SKIP_3,
    ),
];

// ---------------------------------------------------------------------------
// Mortal Kombat II (mk2 + 10 clones)
// ---------------------------------------------------------------------------

static MK2_DCS: [RomEntry; 12] = [
    rom("l1_mortal_kombat_ii_sound_rom_u2.u2", 0x00_0000, 0x8_0000, 0x5F23_D71D, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_ii_sound_rom_u2.u2", 0x10_0000, 0x8_0000, 0x5F23_D71D, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_ii_sound_rom_u3.u3", 0x20_0000, 0x8_0000, 0xD6D9_2BF9, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_ii_sound_rom_u3.u3", 0x30_0000, 0x8_0000, 0xD6D9_2BF9, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_ii_sound_rom_u4.u4", 0x40_0000, 0x8_0000, 0xEEBC_8E0F, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_ii_sound_rom_u4.u4", 0x50_0000, 0x8_0000, 0xEEBC_8E0F, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_ii_sound_rom_u5.u5", 0x60_0000, 0x8_0000, 0x2B0B_7961, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_ii_sound_rom_u5.u5", 0x70_0000, 0x8_0000, 0x2B0B_7961, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_ii_sound_rom_u6.u6", 0x80_0000, 0x8_0000, 0xF694_B27F, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_ii_sound_rom_u6.u6", 0x90_0000, 0x8_0000, 0xF694_B27F, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_ii_sound_rom_u7.u7", 0xA0_0000, 0x8_0000, 0x2038_7E0A, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_ii_sound_rom_u7.u7", 0xB0_0000, 0x8_0000, 0x2038_7E0A, RomFlags::SKIP_1),
];

static MK2_VIDEO: [RomEntry; 12] = [
    rom(
        "l1_mortal_kombat_ii_game_rom_ug14.ug14",
        0x00_0000,
        0x10_0000,
        0x01E7_3AF6,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_ii_game_rom_uj14.uj14",
        0x00_0001,
        0x10_0000,
        0xD498_5CBB,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_ii_game_rom_ug19.ug19",
        0x00_0002,
        0x10_0000,
        0xFEC1_37BE,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_ii_game_rom_uj19.uj19",
        0x00_0003,
        0x10_0000,
        0x2D76_3156,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_ii_game_rom_ug16.ug16",
        0x40_0000,
        0x10_0000,
        0x8BA6_AE18,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_ii_game_rom_uj16.uj16",
        0x40_0001,
        0x10_0000,
        0x39D8_85B4,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_ii_game_rom_ug20.ug20",
        0x40_0002,
        0x10_0000,
        0x8091_18C1,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_ii_game_rom_uj20.uj20",
        0x40_0003,
        0x10_0000,
        0xB968_24F0,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_ii_game_rom_ug17.ug17",
        0x80_0000,
        0x10_0000,
        0x937D_8620,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_ii_game_rom_uj17.uj17",
        0x80_0001,
        0x10_0000,
        0x218D_E160,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_ii_game_rom_ug22.ug22",
        0x80_0002,
        0x10_0000,
        0x154D_53B1,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_ii_game_rom_uj22.uj22",
        0x80_0003,
        0x10_0000,
        0x8891_D785,
        RomFlags::SKIP_3,
    ),
];

static MK2_MAIN: [RomEntry; 2] = [
    rom(
        "l3.1_mortal_kombat_ii_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0xCF10_0A75,
        RomFlags::SKIP_1,
    ),
    rom(
        "l3.1_mortal_kombat_ii_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0x582C_7DFD,
        RomFlags::SKIP_1,
    ),
];

static MK2R32E_MAIN: [RomEntry; 2] = [
    rom("uj12.l32e", 0x0_0000, 0x8_0000, 0x43F7_73A6, RomFlags::SKIP_1),
    rom("ug12.l32e", 0x0_0001, 0x8_0000, 0xDCDE_9619, RomFlags::SKIP_1),
];

static MK2R31E_MAIN: [RomEntry; 2] = [
    rom("uj12.l31e", 0x0_0000, 0x8_0000, 0xF643_06D1, RomFlags::SKIP_1),
    rom("ug12.l31e", 0x0_0001, 0x8_0000, 0x4ADE_AE7E, RomFlags::SKIP_1),
];

static MK2R30_MAIN: [RomEntry; 2] = [
    rom(
        "l3_mortal_kombat_ii_game_rom_uj12.uj12.l30",
        0x0_0000,
        0x8_0000,
        0x9344_0895,
        RomFlags::SKIP_1,
    ),
    rom(
        "l3_mortal_kombat_ii_game_rom_ug12.ug12.l30",
        0x0_0001,
        0x8_0000,
        0x6153_C2D8,
        RomFlags::SKIP_1,
    ),
];

static MK2R21_MAIN: [RomEntry; 2] = [
    rom(
        "l2.1_mortal_kombat_ii_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0xD6A3_5699,
        RomFlags::SKIP_1,
    ),
    rom(
        "l2.1_mortal_kombat_ii_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0xAEB7_03FF,
        RomFlags::SKIP_1,
    ),
];

static MK2R20_MAIN: [RomEntry; 2] = [
    rom(
        "l2_mortal_kombat_ii_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0x7207_1550,
        RomFlags::SKIP_1,
    ),
    rom(
        "l2_mortal_kombat_ii_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0x86C3_CE65,
        RomFlags::SKIP_1,
    ),
];

static MK2R14_MAIN: [RomEntry; 2] = [
    rom(
        "l1.4_mortal_kombat_ii_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0x6D43_BC6D,
        RomFlags::SKIP_1,
    ),
    rom(
        "l1.4_mortal_kombat_ii_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0x42B0_DA21,
        RomFlags::SKIP_1,
    ),
];

static MK2R11_MAIN: [RomEntry; 2] = [
    rom(
        "l1.1_mortal_kombat_ii_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0x01DA_FF19,
        RomFlags::SKIP_1,
    ),
    rom(
        "l1.1_mortal_kombat_ii_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0x5404_2EB7,
        RomFlags::SKIP_1,
    ),
];

static MK2R42_MAIN: [RomEntry; 2] = [
    rom("mk242j12.bin", 0x0_0000, 0x8_0000, 0xC7FB_1525, RomFlags::SKIP_1),
    rom("mk242g12.bin", 0x0_0001, 0x8_0000, 0x443D_0E0A, RomFlags::SKIP_1),
];

static MK2R91_MAIN: [RomEntry; 2] = [
    rom("uj12.l91", 0x0_0000, 0x8_0000, 0x4195_3903, RomFlags::SKIP_1),
    rom("ug12.l91", 0x0_0001, 0x8_0000, 0xC07F_745A, RomFlags::SKIP_1),
];

static MK2CHAL_MAIN: [RomEntry; 2] = [
    rom("immortal_kombat_ii_j-12.uj12", 0x0_0000, 0x8_0000, 0x2D5C_04E6, RomFlags::SKIP_1),
    rom("immortal_kombat_ii_g-12.ug12", 0x0_0001, 0x8_0000, 0x3E7A_4BAD, RomFlags::SKIP_1),
];

// ---------------------------------------------------------------------------
// Judge Dredd prototype (jdreddp)
// ---------------------------------------------------------------------------

static JDREDDP_ADPCM_CPU: [RomEntry; 2] = [
    rom("t1_judge_dredd_sound_rom_u3.u3", 0x1_0000, 0x2_0000, 0x6154_D108, RomFlags::NONE),
    rom("t1_judge_dredd_sound_rom_u3.u3", 0x3_0000, 0x2_0000, 0x6154_D108, RomFlags::NONE),
];

static JDREDDP_ADPCM_OKI: [RomEntry; 2] = [
    rom("t1_judge_dredd_sound_rom_u12.u12", 0x0_0000, 0x8_0000, 0xEF32_F202, RomFlags::NONE),
    rom("t1_judge_dredd_sound_rom_u13.u13", 0x8_0000, 0x8_0000, 0x3DC7_0473, RomFlags::NONE),
];

static JDREDDP_MAIN: [RomEntry; 2] = [
    rom("t1_judge_dredd_game_rom_uj12.uj12", 0x0_0000, 0x8_0000, 0x7E5C_8D5A, RomFlags::SKIP_1),
    rom("t1_judge_dredd_game_rom_ug12.ug12", 0x0_0001, 0x8_0000, 0xA16B_8A4A, RomFlags::SKIP_1),
];

static JDREDDP_VIDEO: [RomEntry; 16] = [
    rom("t1_judge_dredd_game_rom_ug14.ug14", 0x00_0000, 0x8_0000, 0x4684_84D7, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_uj14.uj14", 0x00_0001, 0x8_0000, 0xFE6E_C0EC, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_ug19.ug19", 0x00_0002, 0x8_0000, 0xE076_C08E, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_uj19.uj19", 0x00_0003, 0x8_0000, 0xBD8C_FFE0, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_ug16.ug16", 0x20_0000, 0x8_0000, 0x1D7F_12B6, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_uj16.uj16", 0x20_0001, 0x8_0000, 0x31D4_A71B, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_ug20.ug20", 0x20_0002, 0x8_0000, 0x7B8C_370A, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_uj20.uj20", 0x20_0003, 0x8_0000, 0x8FC7_BFB9, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_ug17.ug17", 0x40_0000, 0x8_0000, 0xB6D8_3D74, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_uj17.uj17", 0x40_0001, 0x8_0000, 0xDDC7_6F0B, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_ug22.ug22", 0x40_0002, 0x8_0000, 0x6705_D5B3, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_uj22.uj22", 0x40_0003, 0x8_0000, 0x7438_295E, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_ug18.ug18", 0x60_0000, 0x8_0000, 0xC8A4_5E01, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_uj18.uj18", 0x60_0001, 0x8_0000, 0x3E16_E7A9, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_ug23.ug23", 0x60_0002, 0x8_0000, 0x0C9E_DBC4, RomFlags::SKIP_3),
    rom("t1_judge_dredd_game_rom_uj23.uj23", 0x60_0003, 0x8_0000, 0x86EA_157D, RomFlags::SKIP_3),
];

// ---------------------------------------------------------------------------
// NBA Jam (nbajam + 4 clones)
// ---------------------------------------------------------------------------

static NBAJAM_ADPCM_CPU: [RomEntry; 2] = [
    rom("l2_nba_jam_u3_sound_rom.u3", 0x1_0000, 0x2_0000, 0x3A3E_A480, RomFlags::NONE),
    rom("l2_nba_jam_u3_sound_rom.u3", 0x3_0000, 0x2_0000, 0x3A3E_A480, RomFlags::NONE),
];

static NBAJAM_ADPCM_OKI: [RomEntry; 2] = [
    rom("l1_nba_jam_u12_sound_rom.u12", 0x0_0000, 0x8_0000, 0xB948_47F1, RomFlags::NONE),
    rom("l1_nba_jam_u13_sound_rom.u13", 0x8_0000, 0x8_0000, 0xB6FE_24BD, RomFlags::NONE),
];

static NBAJAMP_ADPCM_CPU: [RomEntry; 2] = [
    rom("p1_nba_jam_u3_sound_rom.u3", 0x1_0000, 0x2_0000, 0x3D13_633C, RomFlags::NONE),
    rom("p1_nba_jam_u3_sound_rom.u3", 0x3_0000, 0x2_0000, 0x3D13_633C, RomFlags::NONE),
];

static NBAJAMP_ADPCM_OKI: [RomEntry; 2] = [
    rom("p1_nba_jam_u12_sound_rom.u12", 0x0_0000, 0x8_0000, 0x009A_AD42, RomFlags::NONE),
    rom("p1_nba_jam_u13_sound_rom.u13", 0x8_0000, 0x8_0000, 0x2488_00C2, RomFlags::NONE),
];

static NBAJAM_MAIN: [RomEntry; 2] = [
    rom("l3_nba_jam_game_rom_uj12.uj12", 0x0_0000, 0x8_0000, 0xB93E_271C, RomFlags::SKIP_1),
    rom("l3_nba_jam_game_rom_ug12.ug12", 0x0_0001, 0x8_0000, 0x407D_3390, RomFlags::SKIP_1),
];

static NBAJAMR2_MAIN: [RomEntry; 2] = [
    rom("l2_nba_jam_game_rom_uj12.uj12", 0x0_0000, 0x8_0000, 0x0FE8_0B36, RomFlags::SKIP_1),
    rom("l2_nba_jam_game_rom_ug12.ug12", 0x0_0001, 0x8_0000, 0x5D10_6315, RomFlags::SKIP_1),
];

static NBAJAMR1_MAIN: [RomEntry; 2] = [
    rom("l1_nba_jam_game_rom_uj12.uj12", 0x0_0000, 0x8_0000, 0x4DB6_72EC, RomFlags::SKIP_1),
    rom("l1_nba_jam_game_rom_ug12.ug12", 0x0_0001, 0x8_0000, 0xED1D_F3F7, RomFlags::SKIP_1),
];

static NBAJAMP2_MAIN: [RomEntry; 4] = [
    rom("p2_nba_jam_game_rom_uj12.uj12", 0x0_0000, 0x4_0000, 0x4EBD_F669, RomFlags::SKIP_1),
    rom("p2_nba_jam_game_rom_uj12.uj12", 0x8_0000, 0x4_0000, 0x4EBD_F669, RomFlags::SKIP_1),
    rom("p2_nba_jam_game_rom_ug12.ug12", 0x0_0001, 0x4_0000, 0x8D60_98B6, RomFlags::SKIP_1),
    rom("p2_nba_jam_game_rom_ug12.ug12", 0x8_0001, 0x4_0000, 0x8D60_98B6, RomFlags::SKIP_1),
];

static NBAJAMP1_MAIN: [RomEntry; 4] = [
    rom("p1_nba_jam_game_rom_uj12.uj12", 0x0_0000, 0x4_0000, 0xC0FA_F310, RomFlags::SKIP_1),
    rom("p1_nba_jam_game_rom_uj12.uj12", 0x8_0000, 0x4_0000, 0xC0FA_F310, RomFlags::SKIP_1),
    rom("p1_nba_jam_game_rom_ug12.ug12", 0x0_0001, 0x4_0000, 0x5EE6_8E03, RomFlags::SKIP_1),
    rom("p1_nba_jam_game_rom_ug12.ug12", 0x8_0001, 0x4_0000, 0x5EE6_8E03, RomFlags::SKIP_1),
];

static NBAJAM_VIDEO: [RomEntry; 16] = [
    rom("l1_nba_jam_game_rom_ug14.ug14", 0x00_0000, 0x8_0000, 0x04BB_9F64, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_uj14.uj14", 0x00_0001, 0x8_0000, 0xB34B_7AF3, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_ug19.ug19", 0x00_0002, 0x8_0000, 0xA8F2_2FBB, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_uj19.uj19", 0x00_0003, 0x8_0000, 0x8130_A8A2, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_ug16.ug16", 0x20_0000, 0x8_0000, 0x8591_C572, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_uj16.uj16", 0x20_0001, 0x8_0000, 0xD2E5_54F1, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_ug20.ug20", 0x20_0002, 0x8_0000, 0x44FD_6221, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_uj20.uj20", 0x20_0003, 0x8_0000, 0xF9CE_BBB6, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_ug17.ug17", 0x40_0000, 0x8_0000, 0x6F92_1886, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_uj17.uj17", 0x40_0001, 0x8_0000, 0xB2E1_4981, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_ug22.ug22", 0x40_0002, 0x8_0000, 0xAB05_ED89, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_uj22.uj22", 0x40_0003, 0x8_0000, 0x59A9_5878, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_ug18.ug18", 0x60_0000, 0x8_0000, 0x5162_D3D6, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_uj18.uj18", 0x60_0001, 0x8_0000, 0xFDEE_0037, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_ug23.ug23", 0x60_0002, 0x8_0000, 0x7B93_4C7A, RomFlags::SKIP_3),
    rom("l1_nba_jam_game_rom_uj23.uj23", 0x60_0003, 0x8_0000, 0x427D_2EEE, RomFlags::SKIP_3),
];

static NBAJAMP_VIDEO: [RomEntry; 16] = [
    rom("p1_nba_jam_game_rom_ug14.ug14", 0x00_0000, 0x8_0000, 0x39E1_6E0B, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_uj14.uj14", 0x00_0001, 0x8_0000, 0xA9EF_8B67, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_ug19.ug19", 0x00_0002, 0x8_0000, 0xA88B_961C, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_uj19.uj19", 0x00_0003, 0x8_0000, 0xA19D_9889, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_ug16.ug16", 0x20_0000, 0x8_0000, 0x946B_2AB0, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_uj16.uj16", 0x20_0001, 0x8_0000, 0x46E1_1687, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_ug20.ug20", 0x20_0002, 0x8_0000, 0xD62B_E814, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_uj20.uj20", 0x20_0003, 0x8_0000, 0xBF80_81A5, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_ug17.ug17", 0x40_0000, 0x8_0000, 0x5E28_6F81, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_uj17.uj17", 0x40_0001, 0x8_0000, 0xA867_75E2, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_ug22.ug22", 0x40_0002, 0x8_0000, 0xB4AD_0C2F, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_uj22.uj22", 0x40_0003, 0x8_0000, 0x5B1B_B97D, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_ug18.ug18", 0x60_0000, 0x8_0000, 0x5ACF_3792, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_uj18.uj18", 0x60_0001, 0x8_0000, 0xE00F_906A, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_ug23.ug23", 0x60_0002, 0x8_0000, 0xD7F1_99F6, RomFlags::SKIP_3),
    rom("p1_nba_jam_game_rom_uj23.uj23", 0x60_0003, 0x8_0000, 0x5F87_A4CF, RomFlags::SKIP_3),
];

// ---------------------------------------------------------------------------
// NBA Jam Tournament Edition (nbajamte + 8 clones)
// ---------------------------------------------------------------------------

static NBAJAMTE_ADPCM_CPU: [RomEntry; 2] = [
    rom("l1_nba_jam_tournament_u3_sound_rom.u3", 0x1_0000, 0x2_0000, 0xD455_1195, RomFlags::NONE),
    rom("l1_nba_jam_tournament_u3_sound_rom.u3", 0x3_0000, 0x2_0000, 0xD455_1195, RomFlags::NONE),
];

static NBAJAMTE_ADPCM_OKI: [RomEntry; 2] = [
    rom("l1_nba_jam_tournament_u12_sound_rom.u12", 0x0_0000, 0x8_0000, 0x4FAC_97BC, RomFlags::NONE),
    rom("l1_nba_jam_tournament_u13_sound_rom.u13", 0x8_0000, 0x8_0000, 0x6F27_B202, RomFlags::NONE),
];

static NBAJAMTE_VIDEO: [RomEntry; 16] = [
    rom(
        "l1_nba_jam_tournament_game_rom_ug14.ug14",
        0x00_0000,
        0x8_0000,
        0x04BB_9F64,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_uj14.uj14",
        0x00_0001,
        0x8_0000,
        0xB34B_7AF3,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_ug19.ug19",
        0x00_0002,
        0x8_0000,
        0xA8F2_2FBB,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_uj19.uj19",
        0x00_0003,
        0x8_0000,
        0x8130_A8A2,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_ug16.ug16",
        0x20_0000,
        0x8_0000,
        0xC7CE_74D0,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_uj16.uj16",
        0x20_0001,
        0x8_0000,
        0x905A_D88B,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_ug20.ug20",
        0x20_0002,
        0x8_0000,
        0x8A48_728C,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_uj20.uj20",
        0x20_0003,
        0x8_0000,
        0xBF26_3D61,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_ug17.ug17",
        0x40_0000,
        0x8_0000,
        0x9401_BE62,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_uj17.uj17",
        0x40_0001,
        0x8_0000,
        0x8A85_2B9E,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_ug22.ug22",
        0x40_0002,
        0x8_0000,
        0x3B05_133B,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_uj22.uj22",
        0x40_0003,
        0x8_0000,
        0x3979_1051,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_ug18.ug18",
        0x60_0000,
        0x8_0000,
        0x6FD0_8F57,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_uj18.uj18",
        0x60_0001,
        0x8_0000,
        0x4EB7_3C26,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_ug23.ug23",
        0x60_0002,
        0x8_0000,
        0x854F_73BC,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_uj23.uj23",
        0x60_0003,
        0x8_0000,
        0xF8C3_0998,
        RomFlags::SKIP_3,
    ),
];

static NBAJAMTE_MAIN: [RomEntry; 2] = [
    rom(
        "l4_nba_jam_tournament_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0xD7C2_1BC4,
        RomFlags::SKIP_1,
    ),
    rom(
        "l4_nba_jam_tournament_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0x7AD4_9229,
        RomFlags::SKIP_1,
    ),
];

static NBAJAMTE4_MAIN: [RomEntry; 2] = [
    rom(
        "l4_nba_jam_tournament_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0xF940_74F8,
        RomFlags::SKIP_1,
    ),
    rom(
        "l4_nba_jam_tournament_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0x2C55_890B,
        RomFlags::SKIP_1,
    ),
];

static NBAJAMTE3_MAIN: [RomEntry; 2] = [
    rom(
        "l3_nba_jam_tournament_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0x8FDF_77B4,
        RomFlags::SKIP_1,
    ),
    rom(
        "l3_nba_jam_tournament_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0x6565_79ED,
        RomFlags::SKIP_1,
    ),
];

static NBAJAMTE3A_MAIN: [RomEntry; 2] = [
    rom(
        "l3_nba_jam_tournament_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0x83F0_3079,
        RomFlags::SKIP_1,
    ),
    rom(
        "l3_nba_jam_tournament_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0x121C_CB3A,
        RomFlags::SKIP_1,
    ),
];

static NBAJAMTE2_MAIN: [RomEntry; 2] = [
    rom(
        "l2.1_nba_jam_tournament_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0xD009_AA29,
        RomFlags::SKIP_1,
    ),
    rom(
        "l2.1_nba_jam_tournament_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0x6C3B_FB6A,
        RomFlags::SKIP_1,
    ),
];

static NBAJAMTE2A_MAIN: [RomEntry; 2] = [
    rom(
        "l2_nba_jam_tournament_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0xEAA6_FB32,
        RomFlags::SKIP_1,
    ),
    rom(
        "l2_nba_jam_tournament_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0x5A69_4D9A,
        RomFlags::SKIP_1,
    ),
];

static NBAJAMTE1_MAIN: [RomEntry; 2] = [
    rom(
        "l1_nba_jam_tournament_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0xA9F5_55AD,
        RomFlags::SKIP_1,
    ),
    rom(
        "l1_nba_jam_tournament_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0xBD45_79B5,
        RomFlags::SKIP_1,
    ),
];

static NBAJAMTEP2_MAIN: [RomEntry; 2] = [
    rom(
        "p2_nba_jam_tournament_game_rom_uj12.uj12",
        0x0_0000,
        0x8_0000,
        0xF90F_7450,
        RomFlags::SKIP_1,
    ),
    rom(
        "p2_nba_jam_tournament_game_rom_ug12.ug12",
        0x0_0001,
        0x8_0000,
        0xA0D9_D49A,
        RomFlags::SKIP_1,
    ),
];

static NBAJAMTEN_MAIN: [RomEntry; 2] = [
    rom("nani-uj12.bin", 0x0_0000, 0x8_0000, 0xA266_2E74, RomFlags::SKIP_1),
    rom("nani-ug12.bin", 0x0_0001, 0x8_0000, 0x40CD_A5B1, RomFlags::SKIP_1),
];

// ---------------------------------------------------------------------------
// Region tables
// ---------------------------------------------------------------------------

macro_rules! tunit_adpcm_regions {
    ($name:ident, $main:expr, $scpu:expr, $soki:expr, $video:expr) => {
        static $name: [RomRegionDesc; 4] = [
            RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: $main },
            RomRegionDesc { name: "adpcm_cpu", total_size: 0x5_0000, fill_byte: 0, entries: $scpu },
            RomRegionDesc {
                name: "adpcm_oki",
                total_size: 0x10_0000,
                fill_byte: 0,
                entries: $soki,
            },
            RomRegionDesc { name: "video", total_size: 0xC0_0000, fill_byte: 0, entries: $video },
        ];
    };
}

macro_rules! tunit_dcs_regions {
    ($name:ident, $main:expr, $dcs:expr, $video:expr) => {
        static $name: [RomRegionDesc; 3] = [
            RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: $main },
            RomRegionDesc { name: "dcs", total_size: 0xC0_0000, fill_byte: 0xFF, entries: $dcs },
            RomRegionDesc { name: "video", total_size: 0xC0_0000, fill_byte: 0, entries: $video },
        ];
    };
}

tunit_adpcm_regions!(MK_REGIONS, &MK_MAIN, &MK_ADPCM_CPU, &MK_ADPCM_OKI, &MK_VIDEO);
tunit_adpcm_regions!(MKR4_REGIONS, &MKR4_MAIN, &MK_ADPCM_CPU, &MK_ADPCM_OKI, &MK_VIDEO);
tunit_adpcm_regions!(MKTTURBO_REGIONS, &MKTTURBO_MAIN, &MK_ADPCM_CPU, &MK_ADPCM_OKI, &MK_VIDEO);

tunit_dcs_regions!(MK2_REGIONS, &MK2_MAIN, &MK2_DCS, &MK2_VIDEO);
tunit_dcs_regions!(MK2R32E_REGIONS, &MK2R32E_MAIN, &MK2_DCS, &MK2_VIDEO);
tunit_dcs_regions!(MK2R31E_REGIONS, &MK2R31E_MAIN, &MK2_DCS, &MK2_VIDEO);
tunit_dcs_regions!(MK2R30_REGIONS, &MK2R30_MAIN, &MK2_DCS, &MK2_VIDEO);
tunit_dcs_regions!(MK2R21_REGIONS, &MK2R21_MAIN, &MK2_DCS, &MK2_VIDEO);
tunit_dcs_regions!(MK2R20_REGIONS, &MK2R20_MAIN, &MK2_DCS, &MK2_VIDEO);
tunit_dcs_regions!(MK2R14_REGIONS, &MK2R14_MAIN, &MK2_DCS, &MK2_VIDEO);
tunit_dcs_regions!(MK2R11_REGIONS, &MK2R11_MAIN, &MK2_DCS, &MK2_VIDEO);
tunit_dcs_regions!(MK2R42_REGIONS, &MK2R42_MAIN, &MK2_DCS, &MK2_VIDEO);
tunit_dcs_regions!(MK2R91_REGIONS, &MK2R91_MAIN, &MK2_DCS, &MK2_VIDEO);
tunit_dcs_regions!(MK2CHAL_REGIONS, &MK2CHAL_MAIN, &MK2_DCS, &MK2_VIDEO);

tunit_adpcm_regions!(
    JDREDDP_REGIONS,
    &JDREDDP_MAIN,
    &JDREDDP_ADPCM_CPU,
    &JDREDDP_ADPCM_OKI,
    &JDREDDP_VIDEO
);

tunit_adpcm_regions!(
    NBAJAM_REGIONS,
    &NBAJAM_MAIN,
    &NBAJAM_ADPCM_CPU,
    &NBAJAM_ADPCM_OKI,
    &NBAJAM_VIDEO
);
tunit_adpcm_regions!(
    NBAJAMR2_REGIONS,
    &NBAJAMR2_MAIN,
    &NBAJAM_ADPCM_CPU,
    &NBAJAM_ADPCM_OKI,
    &NBAJAM_VIDEO
);
tunit_adpcm_regions!(
    NBAJAMR1_REGIONS,
    &NBAJAMR1_MAIN,
    &NBAJAM_ADPCM_CPU,
    &NBAJAM_ADPCM_OKI,
    &NBAJAM_VIDEO
);
tunit_adpcm_regions!(
    NBAJAMP2_REGIONS,
    &NBAJAMP2_MAIN,
    &NBAJAMP_ADPCM_CPU,
    &NBAJAMP_ADPCM_OKI,
    &NBAJAMP_VIDEO
);
tunit_adpcm_regions!(
    NBAJAMP1_REGIONS,
    &NBAJAMP1_MAIN,
    &NBAJAMP_ADPCM_CPU,
    &NBAJAMP_ADPCM_OKI,
    &NBAJAMP_VIDEO
);

tunit_adpcm_regions!(
    NBAJAMTE_REGIONS,
    &NBAJAMTE_MAIN,
    &NBAJAMTE_ADPCM_CPU,
    &NBAJAMTE_ADPCM_OKI,
    &NBAJAMTE_VIDEO
);
tunit_adpcm_regions!(
    NBAJAMTE4_REGIONS,
    &NBAJAMTE4_MAIN,
    &NBAJAMTE_ADPCM_CPU,
    &NBAJAMTE_ADPCM_OKI,
    &NBAJAMTE_VIDEO
);
tunit_adpcm_regions!(
    NBAJAMTE3_REGIONS,
    &NBAJAMTE3_MAIN,
    &NBAJAMTE_ADPCM_CPU,
    &NBAJAMTE_ADPCM_OKI,
    &NBAJAMTE_VIDEO
);
tunit_adpcm_regions!(
    NBAJAMTE3A_REGIONS,
    &NBAJAMTE3A_MAIN,
    &NBAJAMTE_ADPCM_CPU,
    &NBAJAMTE_ADPCM_OKI,
    &NBAJAMTE_VIDEO
);
tunit_adpcm_regions!(
    NBAJAMTE2_REGIONS,
    &NBAJAMTE2_MAIN,
    &NBAJAMTE_ADPCM_CPU,
    &NBAJAMTE_ADPCM_OKI,
    &NBAJAMTE_VIDEO
);
tunit_adpcm_regions!(
    NBAJAMTE2A_REGIONS,
    &NBAJAMTE2A_MAIN,
    &NBAJAMTE_ADPCM_CPU,
    &NBAJAMTE_ADPCM_OKI,
    &NBAJAMTE_VIDEO
);
tunit_adpcm_regions!(
    NBAJAMTE1_REGIONS,
    &NBAJAMTE1_MAIN,
    &NBAJAMTE_ADPCM_CPU,
    &NBAJAMTE_ADPCM_OKI,
    &NBAJAMTE_VIDEO
);
tunit_adpcm_regions!(
    NBAJAMTEP2_REGIONS,
    &NBAJAMTEP2_MAIN,
    &NBAJAMTE_ADPCM_CPU,
    &NBAJAMTE_ADPCM_OKI,
    &NBAJAMTE_VIDEO
);
tunit_adpcm_regions!(
    NBAJAMTEN_REGIONS,
    &NBAJAMTEN_MAIN,
    &NBAJAMTE_ADPCM_CPU,
    &NBAJAMTE_ADPCM_OKI,
    &NBAJAMTE_VIDEO
);

macro_rules! tunit_set {
    ($id:ident, $short:literal, $parent:expr, $desc:literal, $mfg:literal, $year:literal, $pl:expr, $btn:expr, $regions:expr) => {
        static $id: RomSetDesc = RomSetDesc {
            shortname: $short,
            parent: $parent,
            bios: None,
            description: $desc,
            manufacturer: $mfg,
            year: $year,
            driver_id: DRIVER_ID,
            screen: SCREEN,
            players: $pl,
            buttons: $btn,
            uses_pointer: false,
            uses_analog: false,
            regions: $regions,
        };
    };
}

tunit_set!(
    MK_SET,
    "mk",
    None,
    "Mortal Kombat (rev 5.0 T-Unit 03/19/93)",
    "Midway",
    "1992",
    2,
    6,
    &MK_REGIONS
);
tunit_set!(
    MKR4_SET,
    "mkr4",
    Some("mk"),
    "Mortal Kombat (rev 4.0 T-Unit 02/11/93)",
    "Midway",
    "1992",
    2,
    6,
    &MKR4_REGIONS
);
tunit_set!(
    MKTTURBO_SET,
    "mktturbo",
    Some("mk"),
    "Mortal Kombat (Turbo Ninja T-Unit 03/19/93, hack)",
    "hack",
    "1992",
    2,
    6,
    &MKTTURBO_REGIONS
);

tunit_set!(
    MK2_SET,
    "mk2",
    None,
    "Mortal Kombat II (rev L3.1)",
    "Midway",
    "1993",
    2,
    6,
    &MK2_REGIONS
);
tunit_set!(
    MK2R32E_SET,
    "mk2r32e",
    Some("mk2"),
    "Mortal Kombat II (rev L3.2, European)",
    "Midway",
    "1993",
    2,
    6,
    &MK2R32E_REGIONS
);
tunit_set!(
    MK2R31E_SET,
    "mk2r31e",
    Some("mk2"),
    "Mortal Kombat II (rev L3.1, European)",
    "Midway",
    "1993",
    2,
    6,
    &MK2R31E_REGIONS
);
tunit_set!(
    MK2R30_SET,
    "mk2r30",
    Some("mk2"),
    "Mortal Kombat II (rev L3.0)",
    "Midway",
    "1993",
    2,
    6,
    &MK2R30_REGIONS
);
tunit_set!(
    MK2R21_SET,
    "mk2r21",
    Some("mk2"),
    "Mortal Kombat II (rev L2.1)",
    "Midway",
    "1993",
    2,
    6,
    &MK2R21_REGIONS
);
tunit_set!(
    MK2R20_SET,
    "mk2r20",
    Some("mk2"),
    "Mortal Kombat II (rev L2.0)",
    "Midway",
    "1993",
    2,
    6,
    &MK2R20_REGIONS
);
tunit_set!(
    MK2R14_SET,
    "mk2r14",
    Some("mk2"),
    "Mortal Kombat II (rev L1.4)",
    "Midway",
    "1993",
    2,
    6,
    &MK2R14_REGIONS
);
tunit_set!(
    MK2R11_SET,
    "mk2r11",
    Some("mk2"),
    "Mortal Kombat II (rev L1.1)",
    "Midway",
    "1993",
    2,
    6,
    &MK2R11_REGIONS
);
tunit_set!(
    MK2R42_SET,
    "mk2r42",
    Some("mk2"),
    "Mortal Kombat II (rev L4.2, hack)",
    "hack",
    "1993",
    2,
    6,
    &MK2R42_REGIONS
);
tunit_set!(
    MK2R91_SET,
    "mk2r91",
    Some("mk2"),
    "Mortal Kombat II (rev L9.1, hack)",
    "hack",
    "1993",
    2,
    6,
    &MK2R91_REGIONS
);
tunit_set!(
    MK2CHAL_SET,
    "mk2chal",
    Some("mk2"),
    "Mortal Kombat II Challenger (hack)",
    "hack",
    "1993",
    2,
    6,
    &MK2CHAL_REGIONS
);

tunit_set!(
    JDREDDP_SET,
    "jdreddp",
    None,
    "Judge Dredd (rev TA1 7/12/92, location test)",
    "Midway",
    "1993",
    3,
    3,
    &JDREDDP_REGIONS
);

tunit_set!(
    NBAJAM_SET,
    "nbajam",
    None,
    "NBA Jam (rev 3.01 4/07/93)",
    "Midway",
    "1993",
    4,
    3,
    &NBAJAM_REGIONS
);
tunit_set!(
    NBAJAMR2_SET,
    "nbajamr2",
    Some("nbajam"),
    "NBA Jam (rev 2.00 2/10/93)",
    "Midway",
    "1993",
    4,
    3,
    &NBAJAMR2_REGIONS
);
tunit_set!(
    NBAJAMR1_SET,
    "nbajamr1",
    Some("nbajam"),
    "NBA Jam (rev 1.00 2/1/93)",
    "Midway",
    "1993",
    4,
    3,
    &NBAJAMR1_REGIONS
);
tunit_set!(
    NBAJAMP2_SET,
    "nbajamp2",
    Some("nbajam"),
    "NBA Jam (proto v 2.00 1/24/93)",
    "Midway",
    "1993",
    4,
    3,
    &NBAJAMP2_REGIONS
);
tunit_set!(
    NBAJAMP1_SET,
    "nbajamp1",
    Some("nbajam"),
    "NBA Jam (proto v 1.01 1/23/93)",
    "Midway",
    "1993",
    4,
    3,
    &NBAJAMP1_REGIONS
);

tunit_set!(
    NBAJAMTE_SET,
    "nbajamte",
    None,
    "NBA Jam Tournament Edition (rev 4.0 3/23/94)",
    "Midway",
    "1994",
    4,
    3,
    &NBAJAMTE_REGIONS
);
tunit_set!(
    NBAJAMTE4_SET,
    "nbajamte4",
    Some("nbajamte"),
    "NBA Jam Tournament Edition (rev 4.0 3/03/94)",
    "Midway",
    "1994",
    4,
    3,
    &NBAJAMTE4_REGIONS
);
tunit_set!(
    NBAJAMTE3_SET,
    "nbajamte3",
    Some("nbajamte"),
    "NBA Jam Tournament Edition (rev 3.0 3/04/94)",
    "Midway",
    "1994",
    4,
    3,
    &NBAJAMTE3_REGIONS
);
tunit_set!(
    NBAJAMTE3A_SET,
    "nbajamte3a",
    Some("nbajamte"),
    "NBA Jam Tournament Edition (rev 3.0 2/26/94)",
    "Midway",
    "1994",
    4,
    3,
    &NBAJAMTE3A_REGIONS
);
tunit_set!(
    NBAJAMTE2_SET,
    "nbajamte2",
    Some("nbajamte"),
    "NBA Jam Tournament Edition (rev 2.1 2/06/94)",
    "Midway",
    "1994",
    4,
    3,
    &NBAJAMTE2_REGIONS
);
tunit_set!(
    NBAJAMTE2A_SET,
    "nbajamte2a",
    Some("nbajamte"),
    "NBA Jam Tournament Edition (rev 2.0 1/28/94)",
    "Midway",
    "1994",
    4,
    3,
    &NBAJAMTE2A_REGIONS
);
tunit_set!(
    NBAJAMTE1_SET,
    "nbajamte1",
    Some("nbajamte"),
    "NBA Jam Tournament Edition (rev 1.00 1/17/94)",
    "Midway",
    "1994",
    4,
    3,
    &NBAJAMTE1_REGIONS
);
tunit_set!(
    NBAJAMTEP2_SET,
    "nbajamtep2",
    Some("nbajamte"),
    "NBA Jam Tournament Edition (proto 2.00 12/17/93)",
    "Midway",
    "1993",
    4,
    3,
    &NBAJAMTEP2_REGIONS
);
tunit_set!(
    NBAJAMTEN_SET,
    "nbajamten",
    Some("nbajamte"),
    "NBA Jam Tournament Edition (Nani Edition, rev 5.2 8/11/95, prototype)",
    "Midway",
    "1995",
    4,
    3,
    &NBAJAMTEN_REGIONS
);

/// Complete audited `mame0289` T-Unit ROM set catalog (5 parents + 24 clones = 29 sets).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &MK_SET,
    &MKR4_SET,
    &MKTTURBO_SET,
    &MK2_SET,
    &MK2R32E_SET,
    &MK2R31E_SET,
    &MK2R30_SET,
    &MK2R21_SET,
    &MK2R20_SET,
    &MK2R14_SET,
    &MK2R11_SET,
    &MK2R42_SET,
    &MK2R91_SET,
    &MK2CHAL_SET,
    &JDREDDP_SET,
    &NBAJAM_SET,
    &NBAJAMR2_SET,
    &NBAJAMR1_SET,
    &NBAJAMP2_SET,
    &NBAJAMP1_SET,
    &NBAJAMTE_SET,
    &NBAJAMTE4_SET,
    &NBAJAMTE3_SET,
    &NBAJAMTE3A_SET,
    &NBAJAMTE2_SET,
    &NBAJAMTE2A_SET,
    &NBAJAMTE1_SET,
    &NBAJAMTEP2_SET,
    &NBAJAMTEN_SET,
];
