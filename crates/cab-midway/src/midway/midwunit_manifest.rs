//! Midway Wolf-Unit (`midwunit`) audited MAME `mame0289` ROM set manifests.
//!
//! Covers all 25 working Wolf-Unit sets (6 parents + 19 clones) from
//! `src/mame/williams/midwunit.cpp` (BSD-3-Clause):
//! - Mortal Kombat 3 (`mk3`, `mk3r20`, `mk3r10`, `mk3p40`)
//! - Ultimate Mortal Kombat 3 (`umk3`, `umk3r11`, `umk3r10`)
//! - WWF: Wrestlemania (`wwfmania`, `wwfmaniab`, `wwfmaniac`, `wwfmaniap`)
//! - NHL Open Ice: 2 on 2 Challenge (`openice`, `openicea`)
//! - NBA Hangtime & Maximum Hangtime (`nbahangt`, `nbahangtm13`, `nbahangtl12`, `nbahangtm12`,
//!   `nbahangtl11`, `nbahangtm11`, `nbamht`, `nbamhtl10`, `nbamhtm10`, `nbamhtp`)
//! - Rampage: World Tour (`rmpgwt`, `rmpgwt11`)

#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Board driver identifier for Midway Wolf-Unit hardware.
pub const DRIVER_ID: &str = "midwunit";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Midway Wolf-Unit";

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
// Mortal Kombat 3 (mk3 + 3 clones)
// ---------------------------------------------------------------------------

static MK3_DCS: [RomEntry; 4] = [
    rom("l1_mortal_kombat_3_u2_music_spch.u2", 0x00_0000, 0x10_0000, 0x5273_436F, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_3_u3_music_spch.u3", 0x20_0000, 0x10_0000, 0x856F_E411, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_3_u4_music_spch.u4", 0x40_0000, 0x10_0000, 0x428A_406F, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_3_u5_music_spch.u5", 0x60_0000, 0x10_0000, 0x3B98_A09F, RomFlags::SKIP_1),
];

static MK3_MAIN: [RomEntry; 2] = [
    rom("mk321u54.bin", 0x0_0000, 0x8_0000, 0x9E34_4401, RomFlags::SKIP_1),
    rom("mk321u63.bin", 0x0_0001, 0x8_0000, 0x64D3_4776, RomFlags::SKIP_1),
];

static MK3R20_MAIN: [RomEntry; 2] = [
    rom("mk320u54.bin", 0x0_0000, 0x8_0000, 0x453D_A302, RomFlags::SKIP_1),
    rom("mk320u63.bin", 0x0_0001, 0x8_0000, 0xF8DC_0600, RomFlags::SKIP_1),
];

static MK3R10_MAIN: [RomEntry; 2] = [
    rom("mk310u54.bin", 0x0_0000, 0x8_0000, 0x4182_9228, RomFlags::SKIP_1),
    rom("mk310u63.bin", 0x0_0001, 0x8_0000, 0xB074_E1E8, RomFlags::SKIP_1),
];

static MK3P40_MAIN: [RomEntry; 2] = [
    rom("mk3p40.u54", 0x0_0000, 0x8_0000, 0x4DFB_0748, RomFlags::SKIP_1),
    rom("mk3p40.u63", 0x0_0001, 0x8_0000, 0xF25A_8083, RomFlags::SKIP_1),
];

static MK3_VIDEO: [RomEntry; 20] = [
    rom(
        "l1_mortal_kombat_3_u133_game_rom.u133",
        0x000_0000,
        0x10_0000,
        0x79B9_4667,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u132_game_rom.u132",
        0x000_0001,
        0x10_0000,
        0x13E9_5228,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u131_game_rom.u131",
        0x000_0002,
        0x10_0000,
        0x4100_1E30,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u130_game_rom.u130",
        0x000_0003,
        0x10_0000,
        0x4937_9DD7,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u129_game_rom.u129",
        0x040_0000,
        0x10_0000,
        0xA8B4_1803,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u128_game_rom.u128",
        0x040_0001,
        0x10_0000,
        0xB410_D72F,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u127_game_rom.u127",
        0x040_0002,
        0x10_0000,
        0xBD98_5BE7,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u126_game_rom.u126",
        0x040_0003,
        0x10_0000,
        0xE7C3_2CF4,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u125_game_rom.u125",
        0x080_0000,
        0x10_0000,
        0x9A52_227E,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u124_game_rom.u124",
        0x080_0001,
        0x10_0000,
        0x5C75_0EBC,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u123_game_rom.u123",
        0x080_0002,
        0x10_0000,
        0xF0AB_88A8,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u122_game_rom.u122",
        0x080_0003,
        0x10_0000,
        0x9B87_CDAC,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u121_game_rom.u121",
        0x0C0_0000,
        0x10_0000,
        0xB6C6_296A,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u120_game_rom.u120",
        0x0C0_0001,
        0x10_0000,
        0x8D1C_CC3B,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u119_game_rom.u119",
        0x0C0_0002,
        0x10_0000,
        0x6321_5B59,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u118_game_rom.u118",
        0x0C0_0003,
        0x10_0000,
        0x8B68_1E34,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u117_game_rom.u117",
        0x100_0000,
        0x08_0000,
        0x1AB2_0377,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u116_game_rom.u116",
        0x100_0001,
        0x08_0000,
        0xBA24_6AD0,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u115_game_rom.u115",
        0x100_0002,
        0x08_0000,
        0x3EE8_B124,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u114_game_rom.u114",
        0x100_0003,
        0x08_0000,
        0xA8D9_9922,
        RomFlags::SKIP_3,
    ),
];

// ---------------------------------------------------------------------------
// Ultimate Mortal Kombat 3 (umk3 + 2 clones)
// ---------------------------------------------------------------------------

static UMK3_DCS: [RomEntry; 4] = [
    rom("l2.0_mortal_kombat_3_u2_ultimate.u2", 0x00_0000, 0x10_0000, 0x3838_CFE5, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_3_u3_music_spch.u3", 0x20_0000, 0x10_0000, 0x856F_E411, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_3_u4_music_spch.u4", 0x40_0000, 0x10_0000, 0x428A_406F, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_3_u5_music_spch.u5", 0x60_0000, 0x10_0000, 0x3B98_A09F, RomFlags::SKIP_1),
];

static UMK3R10_DCS: [RomEntry; 4] = [
    rom("l1.0_mortal_kombat_3_u2_ultimate.u2", 0x00_0000, 0x10_0000, 0x3838_CFE5, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_3_u3_music_spch.u3", 0x20_0000, 0x10_0000, 0x856F_E411, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_3_u4_music_spch.u4", 0x40_0000, 0x10_0000, 0x428A_406F, RomFlags::SKIP_1),
    rom("l1_mortal_kombat_3_u5_music_spch.u5", 0x60_0000, 0x10_0000, 0x3B98_A09F, RomFlags::SKIP_1),
];

static UMK3_MAIN: [RomEntry; 2] = [
    rom("l1.2_mortal_kombat_3_u54_ultimate.u54", 0x0_0000, 0x8_0000, 0x712B_4DB6, RomFlags::SKIP_1),
    rom("l1.2_mortal_kombat_3_u63_ultimate.u63", 0x0_0001, 0x8_0000, 0x6D30_1FAF, RomFlags::SKIP_1),
];

static UMK3R11_MAIN: [RomEntry; 2] = [
    rom("l1.1_mortal_kombat_3_u54_ultimate.u54", 0x0_0000, 0x8_0000, 0x8BB2_7659, RomFlags::SKIP_1),
    rom("l1.1_mortal_kombat_3_u63_ultimate.u63", 0x0_0001, 0x8_0000, 0xEA73_1783, RomFlags::SKIP_1),
];

static UMK3R10_MAIN: [RomEntry; 2] = [
    rom("l1.0_mortal_kombat_3_u54_ultimate.u54", 0x0_0000, 0x8_0000, 0xDFD7_35DA, RomFlags::SKIP_1),
    rom("l1.0_mortal_kombat_3_u63_ultimate.u63", 0x0_0001, 0x8_0000, 0x2DFF_0C83, RomFlags::SKIP_1),
];

static UMK3_PIC: [RomEntry; 1] =
    [rom("463_mk3_ultimate.u64", 0x0000, 0x1009, 0x4F42_5218, RomFlags::NONE)];

static UMK3_VIDEO: [RomEntry; 20] = [
    rom(
        "l1_mortal_kombat_3_u133_game_rom.u133",
        0x000_0000,
        0x10_0000,
        0x79B9_4667,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u132_game_rom.u132",
        0x000_0001,
        0x10_0000,
        0x13E9_5228,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u131_game_rom.u131",
        0x000_0002,
        0x10_0000,
        0x4100_1E30,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u130_game_rom.u130",
        0x000_0003,
        0x10_0000,
        0x4937_9DD7,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u129_game_rom.u129",
        0x040_0000,
        0x10_0000,
        0xA8B4_1803,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u128_game_rom.u128",
        0x040_0001,
        0x10_0000,
        0xB410_D72F,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u127_game_rom.u127",
        0x040_0002,
        0x10_0000,
        0xBD98_5BE7,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u126_game_rom.u126",
        0x040_0003,
        0x10_0000,
        0xE7C3_2CF4,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u125_game_rom.u125",
        0x080_0000,
        0x10_0000,
        0x9A52_227E,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u124_game_rom.u124",
        0x080_0001,
        0x10_0000,
        0x5C75_0EBC,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u123_game_rom.u123",
        0x080_0002,
        0x10_0000,
        0xF0AB_88A8,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u122_game_rom.u122",
        0x080_0003,
        0x10_0000,
        0x9B87_CDAC,
        RomFlags::SKIP_3,
    ),
    rom("umk-u121.bin", 0x0C0_0000, 0x10_0000, 0xCC4B_95DB, RomFlags::SKIP_3),
    rom("umk-u120.bin", 0x0C0_0001, 0x10_0000, 0x1C81_44CD, RomFlags::SKIP_3),
    rom("umk-u119.bin", 0x0C0_0002, 0x10_0000, 0x5F10_C543, RomFlags::SKIP_3),
    rom("umk-u118.bin", 0x0C0_0003, 0x10_0000, 0xDE0C_4488, RomFlags::SKIP_3),
    rom("umk-u113.bin", 0x140_0000, 0x10_0000, 0x99D7_4A1E, RomFlags::SKIP_3),
    rom("umk-u112.bin", 0x140_0001, 0x10_0000, 0xB5A4_6488, RomFlags::SKIP_3),
    rom("umk-u111.bin", 0x140_0002, 0x10_0000, 0xA875_23C8, RomFlags::SKIP_3),
    rom("umk-u110.bin", 0x140_0003, 0x10_0000, 0x0038_F205, RomFlags::SKIP_3),
];

static UMK3R11_VIDEO: [RomEntry; 20] = [
    rom(
        "l1_mortal_kombat_3_u133_game_rom.u133",
        0x000_0000,
        0x10_0000,
        0x79B9_4667,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u132_game_rom.u132",
        0x000_0001,
        0x10_0000,
        0x13E9_5228,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u131_game_rom.u131",
        0x000_0002,
        0x10_0000,
        0x4100_1E30,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u130_game_rom.u130",
        0x000_0003,
        0x10_0000,
        0x4937_9DD7,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u129_game_rom.u129",
        0x040_0000,
        0x10_0000,
        0xA8B4_1803,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u128_game_rom.u128",
        0x040_0001,
        0x10_0000,
        0xB410_D72F,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u127_game_rom.u127",
        0x040_0002,
        0x10_0000,
        0xBD98_5BE7,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u126_game_rom.u126",
        0x040_0003,
        0x10_0000,
        0xE7C3_2CF4,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u125_game_rom.u125",
        0x080_0000,
        0x10_0000,
        0x9A52_227E,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u124_game_rom.u124",
        0x080_0001,
        0x10_0000,
        0x5C75_0EBC,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u123_game_rom.u123",
        0x080_0002,
        0x10_0000,
        0xF0AB_88A8,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1_mortal_kombat_3_u122_game_rom.u122",
        0x080_0003,
        0x10_0000,
        0x9B87_CDAC,
        RomFlags::SKIP_3,
    ),
    rom(
        "mortal_kombat_iii_ultimate_u121_video_image.u121",
        0x0C0_0000,
        0x10_0000,
        0xCC4B_95DB,
        RomFlags::SKIP_3,
    ),
    rom(
        "mortal_kombat_iii_ultimate_u120_video_image.u120",
        0x0C0_0001,
        0x10_0000,
        0x1C81_44CD,
        RomFlags::SKIP_3,
    ),
    rom(
        "mortal_kombat_iii_ultimate_u119_video_image.u119",
        0x0C0_0002,
        0x10_0000,
        0x5F10_C543,
        RomFlags::SKIP_3,
    ),
    rom(
        "mortal_kombat_iii_ultimate_u118_video_image.u118",
        0x0C0_0003,
        0x10_0000,
        0xDE0C_4488,
        RomFlags::SKIP_3,
    ),
    rom(
        "mortal_kombat_iii_ultimate_u113_video_image.u113",
        0x140_0000,
        0x10_0000,
        0x99D7_4A1E,
        RomFlags::SKIP_3,
    ),
    rom(
        "mortal_kombat_iii_ultimate_u112_video_image.u112",
        0x140_0001,
        0x10_0000,
        0xB5A4_6488,
        RomFlags::SKIP_3,
    ),
    rom(
        "mortal_kombat_iii_ultimate_u111_video_image.u111",
        0x140_0002,
        0x10_0000,
        0xA875_23C8,
        RomFlags::SKIP_3,
    ),
    rom(
        "mortal_kombat_iii_ultimate_u110_video_image.u110",
        0x140_0003,
        0x10_0000,
        0x0038_F205,
        RomFlags::SKIP_3,
    ),
];

// ---------------------------------------------------------------------------
// NHL Open Ice: 2 on 2 Challenge (openice + 1 clone)
// ---------------------------------------------------------------------------

static OPENICE_DCS: [RomEntry; 4] = [
    rom("open_ice_l1.2.u2", 0x00_0000, 0x10_0000, 0x8ADB_5AAB, RomFlags::SKIP_1),
    rom("open_ice_l1.u3", 0x20_0000, 0x10_0000, 0x11C6_1AD6, RomFlags::SKIP_1),
    rom("open_ice_l1.u4", 0x40_0000, 0x10_0000, 0x0427_9290, RomFlags::SKIP_1),
    rom("open_ice_l1.u5", 0x60_0000, 0x10_0000, 0xE90A_D61F, RomFlags::SKIP_1),
];

static OPENICE_MAIN: [RomEntry; 2] = [
    rom("open_ice_l1.21.u54", 0x0_0000, 0x8_0000, 0xE422_5284, RomFlags::SKIP_1),
    rom("open_ice_l1.21.u63", 0x0_0001, 0x8_0000, 0x97D3_08A3, RomFlags::SKIP_1),
];

static OPENICEA_MAIN: [RomEntry; 2] = [
    rom("open_ice_781c_r1.2a.u54", 0x0_0000, 0x8_0000, 0x6329_6053, RomFlags::SKIP_1),
    rom("open_ice_6937_r1.2a.u63", 0x0_0001, 0x8_0000, 0x0444_1034, RomFlags::SKIP_1),
];

static OPENICE_VIDEO: [RomEntry; 16] = [
    rom("open_ice_l1.2.u133", 0x000_0000, 0x10_0000, 0x8A81_605C, RomFlags::SKIP_3),
    rom("open_ice_l1.2.u132", 0x000_0001, 0x10_0000, 0xCFDD_6702, RomFlags::SKIP_3),
    rom("open_ice_l1.2.u131", 0x000_0002, 0x10_0000, 0xCC42_8EB7, RomFlags::SKIP_3),
    rom("open_ice_l1.2.u130", 0x000_0003, 0x10_0000, 0x74C2_D50C, RomFlags::SKIP_3),
    rom("open_ice_l1.2.u129", 0x040_0000, 0x10_0000, 0x9E2F_F012, RomFlags::SKIP_3),
    rom("open_ice_l1.2.u128", 0x040_0001, 0x10_0000, 0x35D2_E610, RomFlags::SKIP_3),
    rom("open_ice_l1.2.u127", 0x040_0002, 0x10_0000, 0xBCBF_19FE, RomFlags::SKIP_3),
    rom("open_ice_l1.2.u126", 0x040_0003, 0x10_0000, 0x8E31_06AE, RomFlags::SKIP_3),
    rom("open_ice_l1.u125", 0x080_0000, 0x10_0000, 0xA7B5_4550, RomFlags::SKIP_3),
    rom("open_ice_l1.u124", 0x080_0001, 0x10_0000, 0x7C02_CB50, RomFlags::SKIP_3),
    rom("open_ice_l1.u123", 0x080_0002, 0x10_0000, 0xD543_BD9D, RomFlags::SKIP_3),
    rom("open_ice_l1.u122", 0x080_0003, 0x10_0000, 0x3744_D291, RomFlags::SKIP_3),
    rom("open_ice_l1.2.u121", 0x0C0_0000, 0x10_0000, 0xACD2_F7C7, RomFlags::SKIP_3),
    rom("open_ice_l1.2.u120", 0x0C0_0001, 0x10_0000, 0x4295_686A, RomFlags::SKIP_3),
    rom("open_ice_l1.2.u119", 0x0C0_0002, 0x10_0000, 0x948B_9B27, RomFlags::SKIP_3),
    rom("open_ice_l1.2.u118", 0x0C0_0003, 0x10_0000, 0x9EAA_F93E, RomFlags::SKIP_3),
];

// ---------------------------------------------------------------------------
// NBA Hangtime & Maximum Hangtime (nbahangt + 9 clones)
// ---------------------------------------------------------------------------

static NBAHANGT_DCS: [RomEntry; 4] = [
    rom("l1.0_nba_hangtime_u_2_music_spch.u2", 0x00_0000, 0x10_0000, 0x3F0B_0D0A, RomFlags::SKIP_1),
    rom("l1.0_nba_hangtime_u_3_music_spch.u3", 0x20_0000, 0x10_0000, 0xEC1D_B988, RomFlags::SKIP_1),
    rom("l1.0_nba_hangtime_u_4_music_spch.u4", 0x40_0000, 0x10_0000, 0xC7F8_47A3, RomFlags::SKIP_1),
    rom("l1.0_nba_hangtime_u_5_music_spch.u5", 0x60_0000, 0x10_0000, 0xEF19_316A, RomFlags::SKIP_1),
];

static NBAHANGT_PIC: [RomEntry; 1] =
    [rom("459_nba_hang_time_u64.u64", 0x0000, 0x2000, 0x0E64_2B39, RomFlags::NONE)];

static NBAHANGT_VIDEO: [RomEntry; 20] = [
    rom(
        "l1.0_nba_hangtime_u_133_image_rom.u133",
        0x000_0000,
        0x10_0000,
        0x3163_FEED,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_132_image_rom.u132",
        0x000_0001,
        0x10_0000,
        0x428E_AF44,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_131_image_rom.u131",
        0x000_0002,
        0x10_0000,
        0x5F7C_5111,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_130_image_rom.u130",
        0x000_0003,
        0x10_0000,
        0xC7C0_C514,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_129_image_rom.u129",
        0x040_0000,
        0x10_0000,
        0xB3D0_DAA0,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_128_image_rom.u128",
        0x040_0001,
        0x10_0000,
        0x3704_EE69,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_127_image_rom.u127",
        0x040_0002,
        0x10_0000,
        0x4EA6_4D5A,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_126_image_rom.u126",
        0x040_0003,
        0x10_0000,
        0x0C5C_19B7,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_125_image_rom.u125",
        0x080_0000,
        0x10_0000,
        0x46C4_3D67,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_124_image_rom.u124",
        0x080_0001,
        0x10_0000,
        0xED49_5156,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_123_image_rom.u123",
        0x080_0002,
        0x10_0000,
        0xB48A_A5DA,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_122_image_rom.u122",
        0x080_0003,
        0x10_0000,
        0xB18C_D181,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_121_image_rom.u121",
        0x0C0_0000,
        0x10_0000,
        0x5ACB_267A,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_120_image_rom.u120",
        0x0C0_0001,
        0x10_0000,
        0x28E0_5F86,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_119_image_rom.u119",
        0x0C0_0002,
        0x10_0000,
        0xB4F6_04EA,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_118_image_rom.u118",
        0x0C0_0003,
        0x10_0000,
        0xA257_B973,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_113_image_rom.u113",
        0x140_0000,
        0x10_0000,
        0xD712_A779,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_112_image_rom.u112",
        0x140_0001,
        0x10_0000,
        0x644E_1BCA,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_111_image_rom.u111",
        0x140_0002,
        0x10_0000,
        0x10D3_B768,
        RomFlags::SKIP_3,
    ),
    rom(
        "l1.0_nba_hangtime_u_110_image_rom.u110",
        0x140_0003,
        0x10_0000,
        0x8575_AEB2,
        RomFlags::SKIP_3,
    ),
];

static NBAHANGT_MAIN: [RomEntry; 2] = [
    rom("l1.3_nba_hangtime_u_54_game_rom.u54", 0x0_0000, 0x8_0000, 0xFD9C_CCA2, RomFlags::SKIP_1),
    rom("l1.3_nba_hangtime_u_63_game_rom.u63", 0x0_0001, 0x8_0000, 0x57DE_886F, RomFlags::SKIP_1),
];

static NBAHANGTM13_MAIN: [RomEntry; 2] = [
    rom("m1.3_nba_hangtime_u_54_game_rom.u54", 0x0_0000, 0x8_0000, 0x3EE3_A9F4, RomFlags::SKIP_1),
    rom("m1.3_nba_hangtime_u_63_game_rom.u63", 0x0_0001, 0x8_0000, 0x42E6_AECA, RomFlags::SKIP_1),
];

static NBAHANGTL12_MAIN: [RomEntry; 2] = [
    rom("l1.2_nba_hangtime_u_54_game_rom.u54", 0x0_0000, 0x8_0000, 0xC90D_C3CD, RomFlags::SKIP_1),
    rom("l1.2_nba_hangtime_u_63_game_rom.u63", 0x0_0001, 0x8_0000, 0x1883_C461, RomFlags::SKIP_1),
];

static NBAHANGTM12_MAIN: [RomEntry; 2] = [
    rom("m1.2_nba_hangtime_u_54_game_rom.u54", 0x0_0000, 0x8_0000, 0x3BE4_7F64, RomFlags::SKIP_1),
    rom("m1.2_nba_hangtime_u_63_game_rom.u63", 0x0_0001, 0x8_0000, 0xBA43_44AE, RomFlags::SKIP_1),
];

static NBAHANGTL11_MAIN: [RomEntry; 2] = [
    rom("l1.1_nba_hangtime_u_54_game_rom.u54", 0x0_0000, 0x8_0000, 0xC287_5D98, RomFlags::SKIP_1),
    rom("l1.1_nba_hangtime_u_63_game_rom.u63", 0x0_0001, 0x8_0000, 0x6F47_28C3, RomFlags::SKIP_1),
];

static NBAHANGTM11_MAIN: [RomEntry; 2] = [
    rom("m1.1_nba_hangtime_u_54_game_rom.u54", 0x0_0000, 0x8_0000, 0x113B_37F4, RomFlags::SKIP_1),
    rom("m1.1_nba_hangtime_u_63_game_rom.u63", 0x0_0001, 0x8_0000, 0xBEAA_3E92, RomFlags::SKIP_1),
];

static NBAMHT_MAIN: [RomEntry; 2] = [
    rom(
        "l1.03_maximum_hangtime_u54_l_version.u54",
        0x0_0000,
        0x8_0000,
        0x21B0_D9E1,
        RomFlags::SKIP_1,
    ),
    rom(
        "l1.03_maximum_hangtime_u63_l_version.u63",
        0x0_0001,
        0x8_0000,
        0xC6FD_BB97,
        RomFlags::SKIP_1,
    ),
];

static NBAMHTL10_MAIN: [RomEntry; 2] = [
    rom(
        "l1.0_maximum_hangtime_u54_l_version.u54",
        0x0_0000,
        0x8_0000,
        0xDFB6_B3AE,
        RomFlags::SKIP_1,
    ),
    rom(
        "l1.0_maximum_hangtime_u63_l_version.u63",
        0x0_0001,
        0x8_0000,
        0x78DA_472C,
        RomFlags::SKIP_1,
    ),
];

static NBAMHTM10_MAIN: [RomEntry; 2] = [
    rom(
        "m1.0_maximum_hangtime_u54_m_version.u54",
        0x0_0000,
        0x8_0000,
        0xE4E6_65D5,
        RomFlags::SKIP_1,
    ),
    rom(
        "m1.0_maximum_hangtime_u63_m_version.u63",
        0x0_0001,
        0x8_0000,
        0x51CF_DA55,
        RomFlags::SKIP_1,
    ),
];

static NBAMHTP_MAIN: [RomEntry; 2] = [
    rom(
        "l0.9_maximum_hangtime_u54_l_version.u54",
        0x0_0000,
        0x8_0000,
        0x0FBE_D60E,
        RomFlags::SKIP_1,
    ),
    rom(
        "l0.9_maximum_hangtime_u63_l_version.u63",
        0x0_0001,
        0x8_0000,
        0xA064_645A,
        RomFlags::SKIP_1,
    ),
];

// ---------------------------------------------------------------------------
// Rampage: World Tour (rmpgwt + 1 clone)
// ---------------------------------------------------------------------------

static RMPGWT_DCS: [RomEntry; 4] = [
    rom("1.0_rampage_world_tour_u2_sound.u2", 0x00_0000, 0x10_0000, 0x0E82_F83D, RomFlags::SKIP_1),
    rom("1.0_rampage_world_tour_u3_sound.u3", 0x20_0000, 0x10_0000, 0x3FF5_4D15, RomFlags::SKIP_1),
    rom("1.0_rampage_world_tour_u4_sound.u4", 0x40_0000, 0x10_0000, 0x5C7F_5656, RomFlags::SKIP_1),
    rom("1.0_rampage_world_tour_u5_sound.u5", 0x60_0000, 0x10_0000, 0xFD9A_AF24, RomFlags::SKIP_1),
];

static RMPGWT_MAIN: [RomEntry; 2] = [
    rom("1.3_rampage_world_u54_game.u54", 0x0_0000, 0x8_0000, 0x2A8F_6E1E, RomFlags::SKIP_1),
    rom("1.3_rampage_world_u63_game.u63", 0x0_0001, 0x8_0000, 0x403A_E41E, RomFlags::SKIP_1),
];

static RMPGWT11_MAIN: [RomEntry; 2] = [
    rom("1.1_rampage_world_u54_game.u54", 0x0_0000, 0x8_0000, 0x3AA5_14EB, RomFlags::SKIP_1),
    rom("1.1_rampage_world_u63_game.u63", 0x0_0001, 0x8_0000, 0x031C_908F, RomFlags::SKIP_1),
];

static RMPGWT_PIC: [RomEntry; 1] =
    [rom("465_rampage_wt.u64", 0x0000, 0x1009, 0x5C14_D850, RomFlags::NONE)];

static RMPGWT_VIDEO: [RomEntry; 16] = [
    rom(
        "1.0_rampage_world_tour_u133_image.u133",
        0x000_0000,
        0x10_0000,
        0x5B5A_C449,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u132_image.u132",
        0x000_0001,
        0x10_0000,
        0x7B3F_09C6,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u131_image.u131",
        0x000_0002,
        0x10_0000,
        0xFDEC_F12E,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u130_image.u130",
        0x000_0003,
        0x10_0000,
        0x4A98_3B05,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u129_image.u129",
        0x040_0000,
        0x10_0000,
        0xDC49_5C6E,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u128_image.u128",
        0x040_0001,
        0x10_0000,
        0x5545_503D,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u127_image.u127",
        0x040_0002,
        0x10_0000,
        0x6E17_56BA,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u126_image.u126",
        0x040_0003,
        0x10_0000,
        0xC300_EB1B,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u125_image.u125",
        0x080_0000,
        0x10_0000,
        0x7369_BF5D,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u124_image.u124",
        0x080_0001,
        0x10_0000,
        0xC0BF_88C8,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u123_image.u123",
        0x080_0002,
        0x10_0000,
        0xAC4C_712A,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u122_image.u122",
        0x080_0003,
        0x10_0000,
        0x6098_62A2,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u121_image.u121",
        0x0C0_0000,
        0x10_0000,
        0xF651_19B7,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u120_image.u120",
        0x0C0_0001,
        0x10_0000,
        0x6D64_3DEE,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u119_image.u119",
        0x0C0_0002,
        0x10_0000,
        0x4E49_C133,
        RomFlags::SKIP_3,
    ),
    rom(
        "1.0_rampage_world_tour_u118_image.u118",
        0x0C0_0003,
        0x10_0000,
        0x43A6_F51E,
        RomFlags::SKIP_3,
    ),
];

// ---------------------------------------------------------------------------
// WWF: Wrestlemania (wwfmania + 3 clones)
// ---------------------------------------------------------------------------

static WWFMANIA_DCS: [RomEntry; 4] = [
    rom("wwf_music-spch_l1.u2", 0x00_0000, 0x10_0000, 0xA9AC_B250, RomFlags::SKIP_1),
    rom("wwf_music-spch_l1.u3", 0x20_0000, 0x10_0000, 0x9442_B6C9, RomFlags::SKIP_1),
    rom("wwf_music-spch_l1.u4", 0x40_0000, 0x10_0000, 0xCEE7_8FAC, RomFlags::SKIP_1),
    rom("wwf_music-spch_l1.u5", 0x60_0000, 0x10_0000, 0x5B31_FD40, RomFlags::SKIP_1),
];

static WWFMANIA_MAIN: [RomEntry; 2] = [
    rom("wwf_game_rom_l1.30.u54", 0x0_0000, 0x8_0000, 0xEEB7_BF58, RomFlags::SKIP_1),
    rom("wwf_game_rom_l1.30.u63", 0x0_0001, 0x8_0000, 0x0975_9529, RomFlags::SKIP_1),
];

static WWFMANIAB_MAIN: [RomEntry; 2] = [
    rom("wwf_game_rom_l1.20.u54", 0x0_0000, 0x8_0000, 0x1B2D_CE48, RomFlags::SKIP_1),
    rom("wwf_game_rom_l1.20.u63", 0x0_0001, 0x8_0000, 0x1262_F0BB, RomFlags::SKIP_1),
];

static WWFMANIAC_MAIN: [RomEntry; 2] = [
    rom("wwf_game_rom_l1.10.u54", 0x0_0000, 0x8_0000, 0xAE1A_3195, RomFlags::SKIP_1),
    rom("wwf_game_rom_l1.10.u63", 0x0_0001, 0x8_0000, 0xD809_EB60, RomFlags::SKIP_1),
];

static WWFMANIAP_MAIN: [RomEntry; 2] = [
    rom("wwf_game_rom_p2.01.u54", 0x0_0000, 0x8_0000, 0xA3D0_B6D1, RomFlags::SKIP_1),
    rom("wwf_game_rom_p2.01.u63", 0x0_0001, 0x8_0000, 0x22B8_0AE4, RomFlags::SKIP_1),
];

static WWFMANIA_VIDEO: [RomEntry; 16] = [
    rom("wwf_image_rom_l1.u133", 0x000_0000, 0x10_0000, 0x5E1B_1E3D, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u132", 0x000_0001, 0x10_0000, 0x5943_B3B2, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u131", 0x000_0002, 0x10_0000, 0x0815_DB22, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u130", 0x000_0003, 0x10_0000, 0x9EE9_A145, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u129", 0x040_0000, 0x10_0000, 0xC644_C2F4, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u128", 0x040_0001, 0x10_0000, 0xFCDA_4E9A, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u127", 0x040_0002, 0x10_0000, 0x45BE_7428, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u126", 0x040_0003, 0x10_0000, 0xEAA2_76A8, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u125", 0x080_0000, 0x10_0000, 0xA19E_BEED, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u124", 0x080_0001, 0x10_0000, 0xDC7D_3DBB, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u123", 0x080_0002, 0x10_0000, 0xE0AD_E56F, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u122", 0x080_0003, 0x10_0000, 0x2800_C78D, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u121", 0x0C0_0000, 0x10_0000, 0xA28F_FCBA, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u120", 0x0C0_0001, 0x10_0000, 0x3A05_D371, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u119", 0x0C0_0002, 0x10_0000, 0x97FF_A659, RomFlags::SKIP_3),
    rom("wwf_image_rom_l1.u118", 0x0C0_0003, 0x10_0000, 0x4666_8E97, RomFlags::SKIP_3),
];

// ---------------------------------------------------------------------------
// Region tables
// ---------------------------------------------------------------------------

macro_rules! wunit_regions_sim {
    ($name:ident, $main:expr, $dcs:expr, $video:expr) => {
        static $name: [RomRegionDesc; 3] = [
            RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: $main },
            RomRegionDesc { name: "dcs", total_size: 0x80_0000, fill_byte: 0xFF, entries: $dcs },
            RomRegionDesc { name: "video", total_size: 0x200_0000, fill_byte: 0, entries: $video },
        ];
    };
}

macro_rules! wunit_regions_pic {
    ($name:ident, $main:expr, $dcs:expr, $video:expr, $pic:expr, $pic_size:expr) => {
        static $name: [RomRegionDesc; 4] = [
            RomRegionDesc { name: "maincpu", total_size: 0x10_0000, fill_byte: 0, entries: $main },
            RomRegionDesc { name: "dcs", total_size: 0x80_0000, fill_byte: 0xFF, entries: $dcs },
            RomRegionDesc { name: "video", total_size: 0x200_0000, fill_byte: 0, entries: $video },
            RomRegionDesc { name: "pic", total_size: $pic_size, fill_byte: 0, entries: $pic },
        ];
    };
}

wunit_regions_sim!(MK3_REGIONS, &MK3_MAIN, &MK3_DCS, &MK3_VIDEO);
wunit_regions_sim!(MK3R20_REGIONS, &MK3R20_MAIN, &MK3_DCS, &MK3_VIDEO);
wunit_regions_sim!(MK3R10_REGIONS, &MK3R10_MAIN, &MK3_DCS, &MK3_VIDEO);
wunit_regions_sim!(MK3P40_REGIONS, &MK3P40_MAIN, &MK3_DCS, &MK3_VIDEO);

wunit_regions_pic!(UMK3_REGIONS, &UMK3_MAIN, &UMK3_DCS, &UMK3_VIDEO, &UMK3_PIC, 0x1009);
wunit_regions_pic!(UMK3R11_REGIONS, &UMK3R11_MAIN, &UMK3_DCS, &UMK3R11_VIDEO, &UMK3_PIC, 0x1009);
wunit_regions_pic!(UMK3R10_REGIONS, &UMK3R10_MAIN, &UMK3R10_DCS, &UMK3R11_VIDEO, &UMK3_PIC, 0x1009);

wunit_regions_sim!(WWFMANIA_REGIONS, &WWFMANIA_MAIN, &WWFMANIA_DCS, &WWFMANIA_VIDEO);
wunit_regions_sim!(WWFMANIAB_REGIONS, &WWFMANIAB_MAIN, &WWFMANIA_DCS, &WWFMANIA_VIDEO);
wunit_regions_sim!(WWFMANIAC_REGIONS, &WWFMANIAC_MAIN, &WWFMANIA_DCS, &WWFMANIA_VIDEO);
wunit_regions_sim!(WWFMANIAP_REGIONS, &WWFMANIAP_MAIN, &WWFMANIA_DCS, &WWFMANIA_VIDEO);

wunit_regions_sim!(OPENICE_REGIONS, &OPENICE_MAIN, &OPENICE_DCS, &OPENICE_VIDEO);
wunit_regions_sim!(OPENICEA_REGIONS, &OPENICEA_MAIN, &OPENICE_DCS, &OPENICE_VIDEO);

wunit_regions_pic!(
    NBAHANGT_REGIONS,
    &NBAHANGT_MAIN,
    &NBAHANGT_DCS,
    &NBAHANGT_VIDEO,
    &NBAHANGT_PIC,
    0x2000
);
wunit_regions_pic!(
    NBAHANGTM13_REGIONS,
    &NBAHANGTM13_MAIN,
    &NBAHANGT_DCS,
    &NBAHANGT_VIDEO,
    &NBAHANGT_PIC,
    0x2000
);
wunit_regions_pic!(
    NBAHANGTL12_REGIONS,
    &NBAHANGTL12_MAIN,
    &NBAHANGT_DCS,
    &NBAHANGT_VIDEO,
    &NBAHANGT_PIC,
    0x2000
);
wunit_regions_pic!(
    NBAHANGTM12_REGIONS,
    &NBAHANGTM12_MAIN,
    &NBAHANGT_DCS,
    &NBAHANGT_VIDEO,
    &NBAHANGT_PIC,
    0x2000
);
wunit_regions_pic!(
    NBAHANGTL11_REGIONS,
    &NBAHANGTL11_MAIN,
    &NBAHANGT_DCS,
    &NBAHANGT_VIDEO,
    &NBAHANGT_PIC,
    0x2000
);
wunit_regions_pic!(
    NBAHANGTM11_REGIONS,
    &NBAHANGTM11_MAIN,
    &NBAHANGT_DCS,
    &NBAHANGT_VIDEO,
    &NBAHANGT_PIC,
    0x2000
);
wunit_regions_pic!(
    NBAMHT_REGIONS,
    &NBAMHT_MAIN,
    &NBAHANGT_DCS,
    &NBAHANGT_VIDEO,
    &NBAHANGT_PIC,
    0x2000
);
wunit_regions_pic!(
    NBAMHTL10_REGIONS,
    &NBAMHTL10_MAIN,
    &NBAHANGT_DCS,
    &NBAHANGT_VIDEO,
    &NBAHANGT_PIC,
    0x2000
);
wunit_regions_pic!(
    NBAMHTM10_REGIONS,
    &NBAMHTM10_MAIN,
    &NBAHANGT_DCS,
    &NBAHANGT_VIDEO,
    &NBAHANGT_PIC,
    0x2000
);
wunit_regions_pic!(
    NBAMHTP_REGIONS,
    &NBAMHTP_MAIN,
    &NBAHANGT_DCS,
    &NBAHANGT_VIDEO,
    &NBAHANGT_PIC,
    0x2000
);

wunit_regions_pic!(RMPGWT_REGIONS, &RMPGWT_MAIN, &RMPGWT_DCS, &RMPGWT_VIDEO, &RMPGWT_PIC, 0x1009);
wunit_regions_pic!(
    RMPGWT11_REGIONS,
    &RMPGWT11_MAIN,
    &RMPGWT_DCS,
    &RMPGWT_VIDEO,
    &RMPGWT_PIC,
    0x1009
);

macro_rules! wunit_set {
    ($id:ident, $short:literal, $parent:expr, $desc:literal, $year:literal, $pl:expr, $btn:expr, $regions:expr) => {
        static $id: RomSetDesc = RomSetDesc {
            shortname: $short,
            parent: $parent,
            bios: None,
            description: $desc,
            manufacturer: "Midway",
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

wunit_set!(MK3_SET, "mk3", None, "Mortal Kombat 3 (rev 2.1)", "1994", 2, 6, &MK3_REGIONS);
wunit_set!(
    MK3R20_SET,
    "mk3r20",
    Some("mk3"),
    "Mortal Kombat 3 (rev 2.0)",
    "1994",
    2,
    6,
    &MK3R20_REGIONS
);
wunit_set!(
    MK3R10_SET,
    "mk3r10",
    Some("mk3"),
    "Mortal Kombat 3 (rev 1.0)",
    "1994",
    2,
    6,
    &MK3R10_REGIONS
);
wunit_set!(
    MK3P40_SET,
    "mk3p40",
    Some("mk3"),
    "Mortal Kombat 3 (rev 1 chip label p4.0)",
    "1994",
    2,
    6,
    &MK3P40_REGIONS
);

wunit_set!(
    UMK3_SET,
    "umk3",
    None,
    "Ultimate Mortal Kombat 3 (rev 1.2)",
    "1994",
    2,
    6,
    &UMK3_REGIONS
);
wunit_set!(
    UMK3R11_SET,
    "umk3r11",
    Some("umk3"),
    "Ultimate Mortal Kombat 3 (rev 1.1)",
    "1994",
    2,
    6,
    &UMK3R11_REGIONS
);
wunit_set!(
    UMK3R10_SET,
    "umk3r10",
    Some("umk3"),
    "Ultimate Mortal Kombat 3 (rev 1.0)",
    "1994",
    2,
    6,
    &UMK3R10_REGIONS
);

wunit_set!(
    WWFMANIA_SET,
    "wwfmania",
    None,
    "WWF: Wrestlemania (rev 1.30 08/10/95)",
    "1995",
    2,
    6,
    &WWFMANIA_REGIONS
);
wunit_set!(
    WWFMANIAB_SET,
    "wwfmaniab",
    Some("wwfmania"),
    "WWF: Wrestlemania (rev 1.20 08/02/95)",
    "1995",
    2,
    6,
    &WWFMANIAB_REGIONS
);
wunit_set!(
    WWFMANIAC_SET,
    "wwfmaniac",
    Some("wwfmania"),
    "WWF: Wrestlemania (rev 1.1 07/11/95)",
    "1995",
    2,
    6,
    &WWFMANIAC_REGIONS
);
wunit_set!(
    WWFMANIAP_SET,
    "wwfmaniap",
    Some("wwfmania"),
    "WWF: Wrestlemania (proto 2.01 06/07/95)",
    "1995",
    2,
    6,
    &WWFMANIAP_REGIONS
);

wunit_set!(
    OPENICE_SET,
    "openice",
    None,
    "NHL Open Ice: 2 on 2 Challenge (rev 1.21)",
    "1995",
    4,
    3,
    &OPENICE_REGIONS
);
wunit_set!(
    OPENICEA_SET,
    "openicea",
    Some("openice"),
    "NHL Open Ice: 2 on 2 Challenge (rev 1.2A)",
    "1995",
    4,
    3,
    &OPENICEA_REGIONS
);

wunit_set!(
    NBAHANGT_SET,
    "nbahangt",
    None,
    "NBA Hangtime (ver L1.3 10/10/96)",
    "1996",
    4,
    3,
    &NBAHANGT_REGIONS
);
wunit_set!(
    NBAHANGTM13_SET,
    "nbahangtm13",
    Some("nbahangt"),
    "NBA Hangtime (ver M1.3 10/10/96)",
    "1996",
    4,
    3,
    &NBAHANGTM13_REGIONS
);
wunit_set!(
    NBAHANGTL12_SET,
    "nbahangtl12",
    Some("nbahangt"),
    "NBA Hangtime (ver L1.2 8/29/96)",
    "1996",
    4,
    3,
    &NBAHANGTL12_REGIONS
);
wunit_set!(
    NBAHANGTM12_SET,
    "nbahangtm12",
    Some("nbahangt"),
    "NBA Hangtime (ver M1.2 8/29/96)",
    "1996",
    4,
    3,
    &NBAHANGTM12_REGIONS
);
wunit_set!(
    NBAHANGTL11_SET,
    "nbahangtl11",
    Some("nbahangt"),
    "NBA Hangtime (ver L1.1 4/16/96)",
    "1996",
    4,
    3,
    &NBAHANGTL11_REGIONS
);
wunit_set!(
    NBAHANGTM11_SET,
    "nbahangtm11",
    Some("nbahangt"),
    "NBA Hangtime (ver M1.1 4/16/96)",
    "1996",
    4,
    3,
    &NBAHANGTM11_REGIONS
);
wunit_set!(
    NBAMHT_SET,
    "nbamht",
    Some("nbahangt"),
    "NBA Maximum Hangtime (ver L1.03 06/09/97)",
    "1996",
    4,
    3,
    &NBAMHT_REGIONS
);
wunit_set!(
    NBAMHTL10_SET,
    "nbamhtl10",
    Some("nbahangt"),
    "NBA Maximum Hangtime (ver L1.0 11/08/96)",
    "1996",
    4,
    3,
    &NBAMHTL10_REGIONS
);
wunit_set!(
    NBAMHTM10_SET,
    "nbamhtm10",
    Some("nbahangt"),
    "NBA Maximum Hangtime (ver M1.0 11/08/96)",
    "1996",
    4,
    3,
    &NBAMHTM10_REGIONS
);
wunit_set!(
    NBAMHTP_SET,
    "nbamhtp",
    Some("nbahangt"),
    "NBA Maximum Hangtime (ver L0.9 10/30/96)",
    "1996",
    4,
    3,
    &NBAMHTP_REGIONS
);

wunit_set!(
    RMPGWT_SET,
    "rmpgwt",
    None,
    "Rampage: World Tour (rev 1.3)",
    "1997",
    3,
    3,
    &RMPGWT_REGIONS
);
wunit_set!(
    RMPGWT11_SET,
    "rmpgwt11",
    Some("rmpgwt"),
    "Rampage: World Tour (rev 1.1)",
    "1997",
    3,
    3,
    &RMPGWT11_REGIONS
);

/// Complete audited `mame0289` Wolf-Unit ROM set catalog (6 parents + 19 clones = 25 sets).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &MK3_SET,
    &MK3R20_SET,
    &MK3R10_SET,
    &MK3P40_SET,
    &UMK3_SET,
    &UMK3R11_SET,
    &UMK3R10_SET,
    &WWFMANIA_SET,
    &WWFMANIAB_SET,
    &WWFMANIAC_SET,
    &WWFMANIAP_SET,
    &OPENICE_SET,
    &OPENICEA_SET,
    &NBAHANGT_SET,
    &NBAHANGTM13_SET,
    &NBAHANGTL12_SET,
    &NBAHANGTM12_SET,
    &NBAHANGTL11_SET,
    &NBAHANGTM11_SET,
    &NBAMHT_SET,
    &NBAMHTL10_SET,
    &NBAMHTM10_SET,
    &NBAMHTP_SET,
    &RMPGWT_SET,
    &RMPGWT11_SET,
];
