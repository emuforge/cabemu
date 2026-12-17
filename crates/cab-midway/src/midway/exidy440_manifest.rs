//! Audited MAME `mame0289` ROM set manifests for Exidy 440 hardware (`exidy/exidy440.cpp`,
//! BSD-3-Clause, Aaron Giles).
//!
//! Covers all 11 working parent sets and 4 working clones (15 sets total; `showdown4` is
//! marked `MACHINE_NOT_WORKING` in MAME 0.289 due to missing PLD and is excluded).

#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Board driver identifier for Exidy 440 hardware.
pub const DRIVER_ID: &str = "exidy440";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Exidy 440";

/// Standard Exidy 440 display specification (`320 x 240` @ `60.0 Hz`).
pub const EXIDY440_SCREEN: ScreenSpec =
    ScreenSpec { width: 320, height: 240, refresh_hz: 60.0, orientation: Orientation::Horizontal };

/// Top Secret display specification (`320 x 236` @ `60.0 Hz`, larger VBlank area).
pub const TOPSECEX_SCREEN: ScreenSpec =
    ScreenSpec { width: 320, height: 236, refresh_hz: 60.0, orientation: Orientation::Horizontal };

const fn rom(
    name: &'static str,
    offset: usize,
    size: usize,
    crc32: u32,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

// Common timing PROM region (not required by runtime, listed as optional "proms").
static EXIDY440_PROMS: [RomEntry; 9] = [
    rom("xbl.12h", 0x000, 0x100, 0x375C_8BFC, RomFlags::OPTIONAL),
    rom("xbl.9h", 0x100, 0x100, 0x2E7D_5562, RomFlags::OPTIONAL),
    rom("xbl.2h", 0x200, 0x100, 0xB078_C1E4, RomFlags::OPTIONAL),
    rom("xml-3k_mmi_6331.bin", 0x300, 0x020, 0xAFA2_89D1, RomFlags::OPTIONAL),
    rom("xbl.4k", 0x400, 0x100, 0x31A9_549C, RomFlags::OPTIONAL),
    rom("xbl.5k", 0x500, 0x100, 0x1379_BB2A, RomFlags::OPTIONAL),
    rom("xbl.6k", 0x600, 0x100, 0x5889_69F7, RomFlags::OPTIONAL),
    rom("xbl.7k", 0x700, 0x100, 0xEDA3_60B8, RomFlags::OPTIONAL),
    rom("xbl.8k", 0x800, 0x100, 0x9D43_4CB1, RomFlags::OPTIONAL),
];

static TOPSECEX_PROMS: [RomEntry; 9] = [
    rom("77l.12h", 0x000, 0x100, 0xEF54_343E, RomFlags::OPTIONAL),
    rom("xbl.9h", 0x100, 0x100, 0x2E7D_5562, RomFlags::OPTIONAL),
    rom("xbl.2h", 0x200, 0x100, 0xB078_C1E4, RomFlags::OPTIONAL),
    rom("xml-3k_mmi_6331.bin", 0x300, 0x020, 0xAFA2_89D1, RomFlags::OPTIONAL),
    rom("xbl.4k", 0x400, 0x100, 0x31A9_549C, RomFlags::OPTIONAL),
    rom("xbl.5k", 0x500, 0x100, 0x1379_BB2A, RomFlags::OPTIONAL),
    rom("xbl.6k", 0x600, 0x100, 0x5889_69F7, RomFlags::OPTIONAL),
    rom("xbl.7k", 0x700, 0x100, 0xEDA3_60B8, RomFlags::OPTIONAL),
    rom("xbl.8k", 0x800, 0x100, 0x9D43_4CB1, RomFlags::OPTIONAL),
];

static WHODUNIT_PROMS: [RomEntry; 10] = [
    rom("xbl.12h", 0x000, 0x100, 0x375C_8BFC, RomFlags::OPTIONAL),
    rom("xbl.9h", 0x100, 0x100, 0x2E7D_5562, RomFlags::OPTIONAL),
    rom("xbl.2h", 0x200, 0x100, 0xB078_C1E4, RomFlags::OPTIONAL),
    rom("xbl-3k_mmi_6331.bin", 0x300, 0x020, 0xAFA2_89D1, RomFlags::OPTIONAL),
    rom("xbl.4k", 0x400, 0x100, 0x31A9_549C, RomFlags::OPTIONAL),
    rom("xbl.5k", 0x500, 0x100, 0x1379_BB2A, RomFlags::OPTIONAL),
    rom("xbl.6k", 0x600, 0x100, 0x5889_69F7, RomFlags::OPTIONAL),
    rom("xbl.7k", 0x700, 0x100, 0xEDA3_60B8, RomFlags::OPTIONAL),
    rom("xbl.8k", 0x800, 0x100, 0x9D43_4CB1, RomFlags::OPTIONAL),
    rom("11b_xicor_2804a.bin", 0x900, 0x200, 0xEC4A_70E2, RomFlags::OPTIONAL),
];

// --- Crossbow ---
static CROSSBOW_MAIN: [RomEntry; 31] = [
    rom("xbl-2.1a", 0x08000, 0x2000, 0xBD53_AC46, RomFlags::NONE),
    rom("xbl-2.3a", 0x0A000, 0x2000, 0x703E_1376, RomFlags::NONE),
    rom("xbl-2.4a", 0x0C000, 0x2000, 0x52C5_DAA1, RomFlags::NONE),
    rom("xbl-2.6a", 0x0E000, 0x2000, 0xF42A_68F7, RomFlags::NONE),
    rom("xbl-1.1e", 0x10000, 0x2000, 0x2834_258E, RomFlags::NONE),
    rom("xbl-1.3e", 0x12000, 0x2000, 0x587B_186C, RomFlags::NONE),
    rom("xbl-1.4e", 0x14000, 0x2000, 0x23FB_FA8E, RomFlags::NONE),
    rom("xbl-1.6e", 0x16000, 0x2000, 0xA3EB_CC92, RomFlags::NONE),
    rom("xbl-1.7e", 0x18000, 0x2000, 0x945B_3A68, RomFlags::NONE),
    rom("xbl-1.8e", 0x1A000, 0x2000, 0x0D1C_5D24, RomFlags::NONE),
    rom("xbl-1.10e", 0x1C000, 0x2000, 0xCA30_788B, RomFlags::NONE),
    rom("xbl-1.11e", 0x1E000, 0x2000, 0x6661_C5EE, RomFlags::NONE),
    rom("xbl-1.1d", 0x20000, 0x2000, 0xA141_6191, RomFlags::NONE),
    rom("xbl-1.3d", 0x22000, 0x2000, 0x7322_B5E1, RomFlags::NONE),
    rom("xbl-1.4d", 0x24000, 0x2000, 0x425D_51EF, RomFlags::NONE),
    rom("xbl-1.6d", 0x26000, 0x2000, 0xC923_C9F5, RomFlags::NONE),
    rom("xbl-1.7d", 0x28000, 0x2000, 0x46CD_F117, RomFlags::NONE),
    rom("xbl-1.8d", 0x2A000, 0x2000, 0x62BA_D9B6, RomFlags::NONE),
    rom("xbl-1.10d", 0x2C000, 0x2000, 0xD4AA_A382, RomFlags::NONE),
    rom("xbl-1.11d", 0x2E000, 0x2000, 0xEFC7_7790, RomFlags::NONE),
    rom("xbl-1.1c", 0x30000, 0x2000, 0xDBBD_35CB, RomFlags::NONE),
    rom("xbl-1.3c", 0x32000, 0x2000, 0xF011_F98D, RomFlags::NONE),
    rom("xbl-1.4c", 0x34000, 0x2000, 0x1257_B947, RomFlags::NONE),
    rom("xbl-1.6c", 0x36000, 0x2000, 0x48DA_9081, RomFlags::NONE),
    rom("xbl-1.7c", 0x38000, 0x2000, 0x8D4D_4855, RomFlags::NONE),
    rom("xbl-1.8c", 0x3A000, 0x2000, 0x4C52_B85A, RomFlags::NONE),
    rom("xbl-1.10c", 0x3C000, 0x2000, 0x5986_130B, RomFlags::NONE),
    rom("xbl-1.11c", 0x3E000, 0x2000, 0x163A_6AE0, RomFlags::NONE),
    rom("xbl-1.1b", 0x40000, 0x2000, 0x36EA_0269, RomFlags::NONE),
    rom("xbl-1.3b", 0x42000, 0x2000, 0x4A03_C2C9, RomFlags::NONE),
    rom("xbl-1.4b", 0x44000, 0x2000, 0x7E21_C624, RomFlags::NONE),
];
static CROSSBOW_AUDIO: [RomEntry; 1] =
    [rom("xba-11.1h", 0x0000, 0x2000, 0x1B61_D0C1, RomFlags::NONE)];
static CROSSBOW_SAMPLES: [RomEntry; 16] = [
    rom("xba-1.2k", 0x00000, 0x2000, 0xB6E5_7685, RomFlags::NONE),
    rom("xba-1.2l", 0x02000, 0x2000, 0x2C24_CB35, RomFlags::NONE),
    rom("xba-1.2m", 0x04000, 0x2000, 0xF3A4_F2BE, RomFlags::NONE),
    rom("xba-1.2n", 0x06000, 0x2000, 0x15CF_362D, RomFlags::NONE),
    rom("xba-1.2p", 0x08000, 0x2000, 0x56F5_3AF9, RomFlags::NONE),
    rom("xba-1.2r", 0x0A000, 0x2000, 0x3D82_77B0, RomFlags::NONE),
    rom("xba-1.2s", 0x0C000, 0x2000, 0x14DD_8993, RomFlags::NONE),
    rom("xba-1.2t", 0x0E000, 0x2000, 0xDFA7_83E4, RomFlags::NONE),
    rom("xba-1.1k", 0x10000, 0x2000, 0x4F01_F9E6, RomFlags::NONE),
    rom("xba-1.1l", 0x12000, 0x2000, 0xFB11_9ACF, RomFlags::NONE),
    rom("xba-1.1m", 0x14000, 0x2000, 0x18D0_97AC, RomFlags::NONE),
    rom("xba-1.1n", 0x16000, 0x2000, 0x2E85_5698, RomFlags::NONE),
    rom("xba-1.1p", 0x18000, 0x2000, 0x788B_FAC6, RomFlags::NONE),
    rom("xba-1.1r", 0x1A000, 0x2000, 0xB8EC_43B3, RomFlags::NONE),
    rom("xba-1.1s", 0x1C000, 0x2000, 0xC9EA_D134, RomFlags::NONE),
    rom("xba-1.1t", 0x1E000, 0x2000, 0x5F41_C282, RomFlags::NONE),
];

// --- Cheyenne ---
static CHEYENNE_MAIN: [RomEntry; 30] = [
    rom("cyl-1.1a", 0x08000, 0x2000, 0x504C_3FA6, RomFlags::NONE),
    rom("cyl-1.3a", 0x0A000, 0x2000, 0x09B7_903B, RomFlags::NONE),
    rom("cyl-1.4a", 0x0C000, 0x2000, 0xB708_646B, RomFlags::NONE),
    rom("cyl-1.6a", 0x0E000, 0x2000, 0x5D1E_708D, RomFlags::NONE),
    rom("cyl-1.1e", 0x10000, 0x2000, 0x8778_E317, RomFlags::NONE),
    rom("cyl-1.3e", 0x12000, 0x2000, 0xC8A9_CA1B, RomFlags::NONE),
    rom("cyl-1.4e", 0x14000, 0x2000, 0x86C4_125A, RomFlags::NONE),
    rom("cyl-1.6e", 0x16000, 0x2000, 0x51F4_F060, RomFlags::NONE),
    rom("cyl-1.7e", 0x18000, 0x2000, 0x4924_D0C1, RomFlags::NONE),
    rom("cyl-1.8e", 0x1A000, 0x2000, 0x5C7C_4DD7, RomFlags::NONE),
    rom("cyl-1.10e", 0x1C000, 0x2000, 0x5723_2888, RomFlags::NONE),
    rom("cyl-1.11e", 0x1E000, 0x2000, 0x2A76_7252, RomFlags::NONE),
    rom("cyl-1.1d", 0x20000, 0x2000, 0xCD59_0E99, RomFlags::NONE),
    rom("cyl-1.3d", 0x22000, 0x2000, 0x1FDD_CCDB, RomFlags::NONE),
    rom("cyl-1.4d", 0x24000, 0x2000, 0x6C5E_E6D7, RomFlags::NONE),
    rom("cyl-1.6d", 0x26000, 0x2000, 0x0E7C_16C2, RomFlags::NONE),
    rom("cyl-1.7d", 0x28000, 0x2000, 0xABE1_1728, RomFlags::NONE),
    rom("cyl-1.8d", 0x2A000, 0x2000, 0x95BB_9A72, RomFlags::NONE),
    rom("cyl-1.10d", 0x2C000, 0x2000, 0x5BC2_51BE, RomFlags::NONE),
    rom("cyl-1.7c", 0x38000, 0x2000, 0xE9F6_CE96, RomFlags::NONE),
    rom("cyl-1.8c", 0x3A000, 0x2000, 0xCB3F_8E9E, RomFlags::NONE),
    rom("cyl-1.10c", 0x3C000, 0x2000, 0x49F9_0633, RomFlags::NONE),
    rom("cyl-1.11c", 0x3E000, 0x2000, 0x70B6_9CF1, RomFlags::NONE),
    rom("cyl-1.1b", 0x40000, 0x2000, 0xC372_E018, RomFlags::NONE),
    rom("cyl-1.3b", 0x42000, 0x2000, 0x6A58_3FEB, RomFlags::NONE),
    rom("cyl-1.4b", 0x44000, 0x2000, 0x670E_127D, RomFlags::NONE),
    rom("cyl-1.6b", 0x46000, 0x2000, 0xED24_5268, RomFlags::NONE),
    rom("cyl-1.7b", 0x48000, 0x2000, 0xDCC5_6D6C, RomFlags::NONE),
    rom("cyl-1.8b", 0x4A000, 0x2000, 0xC065_3D3E, RomFlags::NONE),
    rom("cyl-1.10b", 0x4C000, 0x2000, 0x7FC6_7D19, RomFlags::NONE),
];
static CHEYENNE_AUDIO: [RomEntry; 1] =
    [rom("cya-1.1h", 0x0000, 0x2000, 0x5AED_3D8C, RomFlags::NONE)];
static CHEYENNE_SAMPLES: [RomEntry; 14] = [
    rom("cya-1.2k", 0x00000, 0x2000, 0xDC2B_716D, RomFlags::NONE),
    rom("cya-1.2l", 0x02000, 0x2000, 0x091A_D047, RomFlags::NONE),
    rom("cya-1.2m", 0x04000, 0x2000, 0x5908_5362, RomFlags::NONE),
    rom("cya-1.2n", 0x06000, 0x2000, 0x9C2E_23C7, RomFlags::NONE),
    rom("cya-1.2p", 0x08000, 0x2000, 0xEFF1_8766, RomFlags::NONE),
    rom("cya-1.2r", 0x0A000, 0x2000, 0x8E73_0C98, RomFlags::NONE),
    rom("cya-1.2s", 0x0C000, 0x2000, 0x4651_5454, RomFlags::NONE),
    rom("cya-1.2t", 0x0E000, 0x2000, 0x5868_FA84, RomFlags::NONE),
    rom("cya-1.1k", 0x10000, 0x2000, 0x45A3_06A6, RomFlags::NONE),
    rom("cya-1.1l", 0x12000, 0x2000, 0x3C7E_2127, RomFlags::NONE),
    rom("cya-1.1m", 0x14000, 0x2000, 0x39DD_C9F7, RomFlags::NONE),
    rom("cya-1.1n", 0x16000, 0x2000, 0x5FCE_E4FD, RomFlags::NONE),
    rom("cya-1.1p", 0x18000, 0x2000, 0x81A4_A876, RomFlags::NONE),
    rom("cya-1.1r", 0x1A000, 0x2000, 0xDFD8_4E73, RomFlags::NONE),
];

// --- Combat & Catch-22 ---
static COMBAT_MAIN: [RomEntry; 24] = [
    rom("1a", 0x08000, 0x2000, 0x159A_573B, RomFlags::NONE),
    rom("3a", 0x0A000, 0x2000, 0x59AE_51A7, RomFlags::NONE),
    rom("4a", 0x0C000, 0x2000, 0x95A1_F3D0, RomFlags::NONE),
    rom("6a", 0x0E000, 0x2000, 0xAF3F_EF5F, RomFlags::NONE),
    rom("6d", 0x26000, 0x2000, 0x43D3_EB61, RomFlags::NONE),
    rom("7d", 0x28000, 0x2000, 0xEF31_659C, RomFlags::NONE),
    rom("8d", 0x2A000, 0x2000, 0xFB29_C5CD, RomFlags::NONE),
    rom("10d", 0x2C000, 0x2000, 0x2CA0_EAA4, RomFlags::NONE),
    rom("11d", 0x2E000, 0x2000, 0xCC9F_2001, RomFlags::NONE),
    rom("1c", 0x30000, 0x2000, 0xB7B9_C5AD, RomFlags::NONE),
    rom("3c", 0x32000, 0x2000, 0xB700_E6EC, RomFlags::NONE),
    rom("4c", 0x34000, 0x2000, 0x89FC_2B2D, RomFlags::NONE),
    rom("6c", 0x36000, 0x2000, 0x6A8D_0DCF, RomFlags::NONE),
    rom("7c", 0x38000, 0x2000, 0x9DF7_172D, RomFlags::NONE),
    rom("8c", 0x3A000, 0x2000, 0x63B2_E4F3, RomFlags::NONE),
    rom("10c", 0x3C000, 0x2000, 0x3B43_0ADC, RomFlags::NONE),
    rom("11c", 0x3E000, 0x2000, 0x0430_1032, RomFlags::NONE),
    rom("1b", 0x40000, 0x2000, 0x70E2_5CAE, RomFlags::NONE),
    rom("3b", 0x42000, 0x2000, 0xD09D_167E, RomFlags::NONE),
    rom("4b", 0x44000, 0x2000, 0xF46A_BA0D, RomFlags::NONE),
    rom("6b", 0x46000, 0x2000, 0x8EB4_6F40, RomFlags::NONE),
    rom("7b", 0x48000, 0x2000, 0x3BE9_B1BD, RomFlags::NONE),
    rom("8b", 0x4A000, 0x2000, 0xAE97_7F4C, RomFlags::NONE),
    rom("10b", 0x4C000, 0x2000, 0x502D_A003, RomFlags::NONE),
];
static CATCH22_MAIN: [RomEntry; 24] = [
    rom("22l-8_0.1a", 0x08000, 0x2000, 0x232E_8723, RomFlags::NONE),
    rom("22l-8_0.3a", 0x0A000, 0x2000, 0xA94A_FCE6, RomFlags::NONE),
    rom("22l-8_0.4a", 0x0C000, 0x2000, 0x0983_AB83, RomFlags::NONE),
    rom("22l-8_0.6a", 0x0E000, 0x2000, 0x9084_A23A, RomFlags::NONE),
    rom("6d", 0x26000, 0x2000, 0x43D3_EB61, RomFlags::NONE),
    rom("7d", 0x28000, 0x2000, 0xEF31_659C, RomFlags::NONE),
    rom("8d", 0x2A000, 0x2000, 0xFB29_C5CD, RomFlags::NONE),
    rom("10d", 0x2C000, 0x2000, 0x2CA0_EAA4, RomFlags::NONE),
    rom("11d", 0x2E000, 0x2000, 0xCC9F_2001, RomFlags::NONE),
    rom("1c", 0x30000, 0x2000, 0xB7B9_C5AD, RomFlags::NONE),
    rom("3c", 0x32000, 0x2000, 0xB700_E6EC, RomFlags::NONE),
    rom("4c", 0x34000, 0x2000, 0x89FC_2B2D, RomFlags::NONE),
    rom("6c", 0x36000, 0x2000, 0x6A8D_0DCF, RomFlags::NONE),
    rom("7c", 0x38000, 0x2000, 0x9DF7_172D, RomFlags::NONE),
    rom("8c", 0x3A000, 0x2000, 0x63B2_E4F3, RomFlags::NONE),
    rom("10c", 0x3C000, 0x2000, 0x3B43_0ADC, RomFlags::NONE),
    rom("11c", 0x3E000, 0x2000, 0x0430_1032, RomFlags::NONE),
    rom("1b", 0x40000, 0x2000, 0x70E2_5CAE, RomFlags::NONE),
    rom("3b", 0x42000, 0x2000, 0xD09D_167E, RomFlags::NONE),
    rom("4b", 0x44000, 0x2000, 0xF46A_BA0D, RomFlags::NONE),
    rom("6b", 0x46000, 0x2000, 0x8EB4_6F40, RomFlags::NONE),
    rom("7b", 0x48000, 0x2000, 0x3BE9_B1BD, RomFlags::NONE),
    rom("8b", 0x4A000, 0x2000, 0xAE97_7F4C, RomFlags::NONE),
    rom("10b", 0x4C000, 0x2000, 0x502D_A003, RomFlags::NONE),
];
static COMBAT_AUDIO: [RomEntry; 1] = [rom("1h", 0x0000, 0x2000, 0x8F3D_D350, RomFlags::NONE)];
static COMBAT_SAMPLES: [RomEntry; 14] = [
    rom("2k", 0x00000, 0x2000, 0x1C9D_F8B5, RomFlags::NONE),
    rom("2l", 0x02000, 0x2000, 0x6B73_3306, RomFlags::NONE),
    rom("2m", 0x04000, 0x2000, 0xDC07_4733, RomFlags::NONE),
    rom("2n", 0x06000, 0x2000, 0x7985_867F, RomFlags::NONE),
    rom("2p", 0x08000, 0x2000, 0x8868_4DCF, RomFlags::NONE),
    rom("2r", 0x0A000, 0x2000, 0x5857_321E, RomFlags::NONE),
    rom("2s", 0x0C000, 0x2000, 0x371E_5235, RomFlags::NONE),
    rom("2t", 0x0E000, 0x2000, 0x7AE6_5F05, RomFlags::NONE),
    rom("1k", 0x10000, 0x2000, 0xF748_EA87, RomFlags::NONE),
    rom("xba-1.2s", 0x16000, 0x2000, 0x14DD_8993, RomFlags::NONE),
    rom("xba-1.1n", 0x18000, 0x2000, 0x2E85_5698, RomFlags::NONE),
    rom("xba-1.1p", 0x1A000, 0x2000, 0x788B_FAC6, RomFlags::NONE),
    rom("xba-1.2l", 0x1C000, 0x2000, 0x2C24_CB35, RomFlags::NONE),
    rom("xba-1.1t", 0x1E000, 0x2000, 0x5F41_C282, RomFlags::NONE),
];

// --- Crackshot ---
static CRACKSHT_MAIN: [RomEntry; 20] = [
    rom("csl2.1a", 0x08000, 0x2000, 0x16FD_0171, RomFlags::NONE),
    rom("csl2.3a", 0x0A000, 0x2000, 0x906F_3209, RomFlags::NONE),
    rom("csl2.4a", 0x0C000, 0x2000, 0x9996_D2BF, RomFlags::NONE),
    rom("csl2.6a", 0x0E000, 0x2000, 0xC8D6_E945, RomFlags::NONE),
    rom("csl2.11d", 0x2E000, 0x2000, 0xB117_3DD3, RomFlags::NONE),
    rom("csl2.1c", 0x30000, 0x2000, 0xE449_75A7, RomFlags::NONE),
    rom("csl2.3c", 0x32000, 0x2000, 0xA3AB_11E9, RomFlags::NONE),
    rom("csl2.4c", 0x34000, 0x2000, 0x8926_6302, RomFlags::NONE),
    rom("csl2.6c", 0x36000, 0x2000, 0xBB0F_8D32, RomFlags::NONE),
    rom("csl2.7c", 0x38000, 0x2000, 0xE203_ED0B, RomFlags::NONE),
    rom("csl2.8c", 0x3A000, 0x2000, 0x3E02_8A62, RomFlags::NONE),
    rom("csl2.10c", 0x3C000, 0x2000, 0xC549_4F9F, RomFlags::NONE),
    rom("csl2.11c", 0x3E000, 0x2000, 0x0159_BDCB, RomFlags::NONE),
    rom("csl2.1b", 0x40000, 0x2000, 0x8ADF_33FC, RomFlags::NONE),
    rom("csl2.3b", 0x42000, 0x2000, 0x7561_BE69, RomFlags::NONE),
    rom("csl2.4b", 0x44000, 0x2000, 0x848E_3AFF, RomFlags::NONE),
    rom("csl2.6b", 0x46000, 0x2000, 0xD0FD_87DF, RomFlags::NONE),
    rom("csl2.7b", 0x48000, 0x2000, 0x7E0A_6A31, RomFlags::NONE),
    rom("csl2.8b", 0x4A000, 0x2000, 0xAF1C_8CB8, RomFlags::NONE),
    rom("csl2.10b", 0x4C000, 0x2000, 0x8A0D_6AD0, RomFlags::NONE),
];
static CRACKSHT_AUDIO: [RomEntry; 1] =
    [rom("csa3.1h", 0x0000, 0x2000, 0x5BA8_B4AC, RomFlags::NONE)];
static CRACKSHT_SAMPLES: [RomEntry; 16] = [
    rom("csa3.2k", 0x00000, 0x2000, 0x067A_4F71, RomFlags::NONE),
    rom("csa3.2l", 0x02000, 0x2000, 0x5716_C59E, RomFlags::NONE),
    rom("csa3.2m", 0x04000, 0x2000, 0xB3FF_659B, RomFlags::NONE),
    rom("csa3.2n", 0x06000, 0x2000, 0xA896_8342, RomFlags::NONE),
    rom("csa3.2p", 0x08000, 0x2000, 0x5DB2_25B8, RomFlags::NONE),
    rom("csa3.2r", 0x0A000, 0x2000, 0xFDA2_669D, RomFlags::NONE),
    rom("csa3.2s", 0x0C000, 0x2000, 0xE8D2_413F, RomFlags::NONE),
    rom("csa3.2t", 0x0E000, 0x2000, 0x841A_1855, RomFlags::NONE),
    rom("csa3.1k", 0x10000, 0x2000, 0x27DD_A69B, RomFlags::NONE),
    rom("csa3.1l", 0x12000, 0x2000, 0x86EE_A479, RomFlags::NONE),
    rom("csa3.1m", 0x14000, 0x2000, 0x2C24_CB35, RomFlags::NONE),
    rom("csa3.1n", 0x16000, 0x2000, 0xF3A4_F2BE, RomFlags::NONE),
    rom("csa3.1p", 0x18000, 0x2000, 0x14DD_8993, RomFlags::NONE),
    rom("csa3.1r", 0x1A000, 0x2000, 0xDFA7_83E4, RomFlags::NONE),
    rom("csa3.1s", 0x1C000, 0x2000, 0x18D0_97AC, RomFlags::NONE),
    rom("csa3.1t", 0x1E000, 0x2000, 0x5F41_C282, RomFlags::NONE),
];

// --- Clay Pigeon ---
static CLAYPIGN_MAIN: [RomEntry; 12] = [
    rom("claypige.1a", 0x08000, 0x2000, 0x446D_7004, RomFlags::NONE),
    rom("claypige.3a", 0x0A000, 0x2000, 0xDF39_701B, RomFlags::NONE),
    rom("claypige.4a", 0x0C000, 0x2000, 0xF205_AFB8, RomFlags::NONE),
    rom("claypige.6a", 0x0E000, 0x2000, 0x97C3_6C6C, RomFlags::NONE),
    rom("claypige.10c", 0x3C000, 0x2000, 0x3D29_57CD, RomFlags::NONE),
    rom("claypige.11c", 0x3E000, 0x2000, 0xE162_A3AF, RomFlags::NONE),
    rom("claypige.1b", 0x40000, 0x2000, 0x90F1_E534, RomFlags::NONE),
    rom("claypige.3b", 0x42000, 0x2000, 0x150C_5993, RomFlags::NONE),
    rom("claypige.4b", 0x44000, 0x2000, 0xDABB_99FB, RomFlags::NONE),
    rom("claypige.6b", 0x46000, 0x2000, 0xC3B8_6D26, RomFlags::NONE),
    rom("claypige.7b", 0x48000, 0x2000, 0x6140_B026, RomFlags::NONE),
    rom("claypige.8b", 0x4A000, 0x2000, 0xD0F9_D170, RomFlags::NONE),
];
static CLAYPIGN_AUDIO: [RomEntry; 1] =
    [rom("claypige.h1", 0x0000, 0x2000, 0x9EED_C68D, RomFlags::NONE)];
static CLAYPIGN_SAMPLES: [RomEntry; 11] = [
    rom("claypige.k2", 0x00000, 0x2000, 0x0DD9_3C6C, RomFlags::NONE),
    rom("claypige.l2", 0x02000, 0x2000, 0xE1D6_7C42, RomFlags::NONE),
    rom("claypige.m2", 0x04000, 0x2000, 0xB56D_8BD5, RomFlags::NONE),
    rom("claypige.n2", 0x06000, 0x2000, 0x9E38_1CB5, RomFlags::NONE),
    rom("xba-1.2l", 0x08000, 0x2000, 0x2C24_CB35, RomFlags::NONE),
    rom("xba-1.2k", 0x0A000, 0x2000, 0xB6E5_7685, RomFlags::NONE),
    rom("xba-1.1m", 0x0C000, 0x2000, 0x18D0_97AC, RomFlags::NONE),
    rom("xba-1.1t", 0x0E000, 0x2000, 0x5F41_C282, RomFlags::NONE),
    rom("claypige.k1", 0x10000, 0x2000, 0x07F1_2D18, RomFlags::NONE),
    rom("claypige.l1", 0x12000, 0x2000, 0xF448_EB4F, RomFlags::NONE),
    rom("claypige.m1", 0x14000, 0x2000, 0x3686_5F5B, RomFlags::NONE),
];

// --- Chiller ---
static CHILLER_MAIN: [RomEntry; 27] = [
    rom("chl3.1a", 0x08000, 0x2000, 0x996A_D02E, RomFlags::NONE),
    rom("chl3.3a", 0x0A000, 0x2000, 0x17E6_F904, RomFlags::NONE),
    rom("chl3.4a", 0x0C000, 0x2000, 0xF30D_6E32, RomFlags::NONE),
    rom("chl3.6a", 0x0E000, 0x2000, 0xF64F_A8FE, RomFlags::NONE),
    rom("chl3.1d", 0x20000, 0x2000, 0xCE4A_A4B0, RomFlags::NONE),
    rom("chl3.3d", 0x22000, 0x2000, 0xA234_952E, RomFlags::NONE),
    rom("chl3.4d", 0x24000, 0x2000, 0x645D_BAE9, RomFlags::NONE),
    rom("chl3.6d", 0x26000, 0x2000, 0x440A_5CD7, RomFlags::NONE),
    rom("chl3.7d", 0x28000, 0x2000, 0x062A_541F, RomFlags::NONE),
    rom("chl3.8d", 0x2A000, 0x2000, 0x31FF_8F48, RomFlags::NONE),
    rom("chl3.10d", 0x2C000, 0x2000, 0x5BCE_B965, RomFlags::NONE),
    rom("chl3.11d", 0x2E000, 0x2000, 0xE16B_5DB3, RomFlags::NONE),
    rom("chl3.1c", 0x30000, 0x2000, 0xEBFD_29E8, RomFlags::NONE),
    rom("chl3.3c", 0x32000, 0x2000, 0xA042_61E5, RomFlags::NONE),
    rom("chl3.4c", 0x34000, 0x2000, 0x6FCB_B15B, RomFlags::NONE),
    rom("chl3.6c", 0x36000, 0x2000, 0xBD0E_0689, RomFlags::NONE),
    rom("chl3.7c", 0x38000, 0x2000, 0x2715_571E, RomFlags::NONE),
    rom("chl3.8c", 0x3A000, 0x2000, 0x364D_9450, RomFlags::NONE),
    rom("chl3.10c", 0x3C000, 0x2000, 0x1318_0106, RomFlags::NONE),
    rom("chl3.11c", 0x3E000, 0x2000, 0x4A7F_FE6F, RomFlags::NONE),
    rom("chl3.1b", 0x40000, 0x2000, 0x20C1_9BB6, RomFlags::NONE),
    rom("chl3.3b", 0x42000, 0x2000, 0xE1F0_7ACE, RomFlags::NONE),
    rom("chl3.4b", 0x44000, 0x2000, 0x140D_95DB, RomFlags::NONE),
    rom("chl3.6b", 0x46000, 0x2000, 0xFAAF_7CC8, RomFlags::NONE),
    rom("chl3.7b", 0x48000, 0x2000, 0x5512_B7E6, RomFlags::NONE),
    rom("chl3.8b", 0x4A000, 0x2000, 0x6172_B12F, RomFlags::NONE),
    rom("chl3.10b", 0x4C000, 0x2000, 0x5D15_342A, RomFlags::NONE),
];
static CHILLER_AUDIO: [RomEntry; 1] = [rom("cha3.1h", 0x1000, 0x1000, 0xB195_CBBA, RomFlags::NONE)];
static CHILLER_SAMPLES: [RomEntry; 16] = [
    rom("cha3.2k", 0x00000, 0x2000, 0x814A_1C6E, RomFlags::NONE),
    rom("cha3.2l", 0x02000, 0x2000, 0xB326_007F, RomFlags::NONE),
    rom("cha3.2m", 0x04000, 0x2000, 0x1107_5E8C, RomFlags::NONE),
    rom("cha3.2n", 0x06000, 0x2000, 0x8C3F_6184, RomFlags::NONE),
    rom("cha3.2p", 0x08000, 0x2000, 0x3A8B_4D0F, RomFlags::NONE),
    rom("cha3.2r", 0x0A000, 0x2000, 0xFC6C_4E00, RomFlags::NONE),
    rom("cha3.2s", 0x0C000, 0x2000, 0x2440_D5F3, RomFlags::NONE),
    rom("cha3.2t", 0x0E000, 0x2000, 0x9B2C_E556, RomFlags::NONE),
    rom("cha3.1k", 0x10000, 0x2000, 0x27F8_6FAB, RomFlags::NONE),
    rom("cha3.1l", 0x12000, 0x2000, 0x581D_FDE7, RomFlags::NONE),
    rom("cha3.1m", 0x14000, 0x2000, 0x36D4_7696, RomFlags::NONE),
    rom("cha3.1n", 0x16000, 0x2000, 0xCE47_BFFE, RomFlags::NONE),
    rom("cha3.1p", 0x18000, 0x2000, 0x788B_FAC6, RomFlags::NONE),
    rom("cha3.1r", 0x1A000, 0x2000, 0xB8EC_43B3, RomFlags::NONE),
    rom("cha3.1s", 0x1C000, 0x2000, 0x5F41_C282, RomFlags::NONE),
    rom("cha3.1t", 0x1E000, 0x2000, 0x3A3A_48AF, RomFlags::NONE),
];

// --- Top Secret ---
static TOPSECEX_MAIN: [RomEntry; 34] = [
    rom("tsl1.a1", 0x08000, 0x2000, 0x30FF_2142, RomFlags::NONE),
    rom("tsl1.a3", 0x0A000, 0x2000, 0x9295_E5B7, RomFlags::NONE),
    rom("tsl1.a4", 0x0C000, 0x2000, 0x402A_BCA4, RomFlags::NONE),
    rom("tsl1.a6", 0x0E000, 0x2000, 0x66EA_C7D8, RomFlags::NONE),
    rom("tsl1.e3", 0x12000, 0x2000, 0xF5B2_91FC, RomFlags::NONE),
    rom("tsl1.e4", 0x14000, 0x2000, 0xB6C6_59AE, RomFlags::NONE),
    rom("tsl1.e6", 0x16000, 0x2000, 0xCF45_7523, RomFlags::NONE),
    rom("tsl1.e7", 0x18000, 0x2000, 0x5A29_304C, RomFlags::NONE),
    rom("tsl1.e8", 0x1A000, 0x2000, 0x0750_893B, RomFlags::NONE),
    rom("tsl1.e10", 0x1C000, 0x2000, 0xFB87_A723, RomFlags::NONE),
    rom("tsl1.e11", 0x1E000, 0x2000, 0xECF7_8FAC, RomFlags::NONE),
    rom("tsl1.d1", 0x20000, 0x2000, 0x3A31_6CBE, RomFlags::NONE),
    rom("tsl1.d3", 0x22000, 0x2000, 0x5840_8A5F, RomFlags::NONE),
    rom("tsl1.d4", 0x24000, 0x2000, 0xC3C8_5C13, RomFlags::NONE),
    rom("tsl1.d6", 0x26000, 0x2000, 0xF26A_2864, RomFlags::NONE),
    rom("tsl1.d7", 0x28000, 0x2000, 0x5319_5DC6, RomFlags::NONE),
    rom("tsl1.d8", 0x2A000, 0x2000, 0x4FCF_B3C8, RomFlags::NONE),
    rom("tsl1.d10", 0x2C000, 0x2000, 0x6E20_AF8D, RomFlags::NONE),
    rom("tsl1.d11", 0x2E000, 0x2000, 0x58C6_70E7, RomFlags::NONE),
    rom("tsl1.c1", 0x30000, 0x2000, 0x6305_21F8, RomFlags::NONE),
    rom("tsl1.c3", 0x32000, 0x2000, 0xD0D7_D908, RomFlags::NONE),
    rom("tsl1.c4", 0x34000, 0x2000, 0xDC21_93C4, RomFlags::NONE),
    rom("tsl1.c6", 0x36000, 0x2000, 0xDE41_7D5F, RomFlags::NONE),
    rom("tsl1.c7", 0x38000, 0x2000, 0xD757_08C3, RomFlags::NONE),
    rom("tsl1.c8", 0x3A000, 0x2000, 0x69F6_39FD, RomFlags::NONE),
    rom("tsl1.c10", 0x3C000, 0x2000, 0x5977_E312, RomFlags::NONE),
    rom("tsl1.c11", 0x3E000, 0x2000, 0x07A6_A534, RomFlags::NONE),
    rom("tsl1.b1", 0x40000, 0x2000, 0x771E_C128, RomFlags::NONE),
    rom("tsl1.b3", 0x42000, 0x2000, 0xE57A_F802, RomFlags::NONE),
    rom("tsl1.b4", 0x44000, 0x2000, 0x7D63_FE09, RomFlags::NONE),
    rom("tsl1.b6", 0x46000, 0x2000, 0xE6C8_5D95, RomFlags::NONE),
    rom("tsl1.b7", 0x48000, 0x2000, 0xBABB_7E24, RomFlags::NONE),
    rom("tsl1.b8", 0x4A000, 0x2000, 0xCC77_0802, RomFlags::NONE),
    rom("tsl1.b10", 0x4C000, 0x2000, 0x079D_0A1D, RomFlags::NONE),
];
static TOPSECEX_AUDIO: [RomEntry; 1] =
    [rom("tsa1.1h", 0x0000, 0x2000, 0x35A1_DD40, RomFlags::NONE)];
static TOPSECEX_SAMPLES: [RomEntry; 16] = [
    rom("tsa1.2k", 0x00000, 0x2000, 0xC0B7_C8F9, RomFlags::NONE),
    rom("tsa1.2l", 0x02000, 0x2000, 0xD46F_2F23, RomFlags::NONE),
    rom("tsa1.2m", 0x04000, 0x2000, 0x0472_2EE4, RomFlags::NONE),
    rom("tsa1.2n", 0x06000, 0x2000, 0x2663_48A2, RomFlags::NONE),
    rom("tsa1.2p", 0x08000, 0x2000, 0x3349_1A21, RomFlags::NONE),
    rom("tsa1.2r", 0x0A000, 0x2000, 0x669F_B97A, RomFlags::NONE),
    rom("tsa1.2s", 0x0C000, 0x2000, 0xA916_7BC2, RomFlags::NONE),
    rom("tsa1.2t", 0x0E000, 0x2000, 0x26BC_D7FF, RomFlags::NONE),
    rom("tsa1.1k", 0x10000, 0x2000, 0x60E9_035D, RomFlags::NONE),
    rom("tsa1.1l", 0x12000, 0x2000, 0x7DE3_BFA7, RomFlags::NONE),
    rom("tsa1.1m", 0x14000, 0x2000, 0x77A8_6AEF, RomFlags::NONE),
    rom("tsa1.1n", 0x16000, 0x2000, 0x4FFC_26A7, RomFlags::NONE),
    rom("tsa1.1p", 0x18000, 0x2000, 0xD0C6_99AA, RomFlags::NONE),
    rom("tsa1.1r", 0x1A000, 0x2000, 0x753F_0A5F, RomFlags::NONE),
    rom("tsa1.1s", 0x1C000, 0x2000, 0x745F_9340, RomFlags::NONE),
    rom("tsa1.1t", 0x1E000, 0x2000, 0x0E74_B7A6, RomFlags::NONE),
];

// --- Hit 'n Miss ---
static HITNMISS_MAIN: [RomEntry; 24] = [
    rom("hml3.a1", 0x08000, 0x2000, 0xD79A_E18E, RomFlags::NONE),
    rom("hml3.a3", 0x0A000, 0x2000, 0x61BA_F38B, RomFlags::NONE),
    rom("hml3.a4", 0x0C000, 0x2000, 0x60CA_260B, RomFlags::NONE),
    rom("hml3.a6", 0x0E000, 0x2000, 0x0733_05D8, RomFlags::NONE),
    rom("hml3.d6", 0x26000, 0x2000, 0x7957_8952, RomFlags::NONE),
    rom("hml3.d7", 0x28000, 0x2000, 0x8043_B78E, RomFlags::NONE),
    rom("hml3.d8", 0x2A000, 0x2000, 0xA649_4E2E, RomFlags::NONE),
    rom("hml3.d10", 0x2C000, 0x2000, 0x0810_CC84, RomFlags::NONE),
    rom("hml3.d11", 0x2E000, 0x2000, 0x9F5C_3799, RomFlags::NONE),
    rom("hml3.c1", 0x30000, 0x2000, 0x6606_D5A8, RomFlags::NONE),
    rom("hml3.c3", 0x32000, 0x2000, 0xF6B1_2E48, RomFlags::NONE),
    rom("hml3.c4", 0x34000, 0x2000, 0xE503_1D44, RomFlags::NONE),
    rom("hml3.c6", 0x36000, 0x2000, 0x1B0F_2F28, RomFlags::NONE),
    rom("hml3.c7", 0x38000, 0x2000, 0x4492_0233, RomFlags::NONE),
    rom("hml3.c8", 0x3A000, 0x2000, 0x7DB2_6FAD, RomFlags::NONE),
    rom("hml3.c10", 0x3C000, 0x2000, 0xB8F9_9481, RomFlags::NONE),
    rom("hml3.c11", 0x3E000, 0x2000, 0xC2A0_D170, RomFlags::NONE),
    rom("hml3.b1", 0x40000, 0x2000, 0x945C_B27C, RomFlags::NONE),
    rom("hml3.b3", 0x42000, 0x2000, 0x3F02_2689, RomFlags::NONE),
    rom("hml3.b4", 0x44000, 0x2000, 0xD63F_D250, RomFlags::NONE),
    rom("hml3.b6", 0x46000, 0x2000, 0xAFC8_9EED, RomFlags::NONE),
    rom("hml3.b7", 0x48000, 0x2000, 0xF3A1_2A58, RomFlags::NONE),
    rom("hml3.b8", 0x4A000, 0x2000, 0xE0A5_A6AA, RomFlags::NONE),
    rom("hml3.b10", 0x4C000, 0x2000, 0xDE65_DFDC, RomFlags::NONE),
];
static HITNMISS2_MAIN: [RomEntry; 25] = [
    rom("hml2.a1", 0x08000, 0x2000, 0x322F_7E83, RomFlags::NONE),
    rom("hml2.a3", 0x0A000, 0x2000, 0x0E12_A721, RomFlags::NONE),
    rom("hml2.a4", 0x0C000, 0x2000, 0x6CEC_8AD2, RomFlags::NONE),
    rom("hml2.a6", 0x0E000, 0x2000, 0x0088_03EC, RomFlags::NONE),
    rom("hml2.d4", 0x24000, 0x2000, 0x6279_0789, RomFlags::NONE),
    rom("hml2.d6", 0x26000, 0x2000, 0x02D2_D07E, RomFlags::NONE),
    rom("hml2.d7", 0x28000, 0x2000, 0x0F79_5F7A, RomFlags::NONE),
    rom("hml2.d8", 0x2A000, 0x2000, 0xFE40_C51D, RomFlags::NONE),
    rom("hml2.d10", 0x2C000, 0x2000, 0x9362_C90C, RomFlags::NONE),
    rom("hml2.d11", 0x2E000, 0x2000, 0x0F77_322F, RomFlags::NONE),
    rom("hml2.c1", 0x30000, 0x2000, 0x8E58_03FF, RomFlags::NONE),
    rom("hml2.c3", 0x32000, 0x2000, 0xA747_4441, RomFlags::NONE),
    rom("hml2.c4", 0x34000, 0x2000, 0xC74B_9610, RomFlags::NONE),
    rom("hml2.c6", 0x36000, 0x2000, 0xACA6_3300, RomFlags::NONE),
    rom("hml2.c7", 0x38000, 0x2000, 0x1990_305E, RomFlags::NONE),
    rom("hml2.c8", 0x3A000, 0x2000, 0xBF08_CF05, RomFlags::NONE),
    rom("hml2.c10", 0x3C000, 0x2000, 0x9713_23CA, RomFlags::NONE),
    rom("hml2.c11", 0x3E000, 0x2000, 0xDD17_2FEB, RomFlags::NONE),
    rom("hml2.b1", 0x40000, 0x2000, 0xAF1F_CE57, RomFlags::NONE),
    rom("hml2.b3", 0x42000, 0x2000, 0x0D16_EF47, RomFlags::NONE),
    rom("hml2.b4", 0x44000, 0x2000, 0xD5A8_FF68, RomFlags::NONE),
    rom("hml2.b6", 0x46000, 0x2000, 0x13F4_39B1, RomFlags::NONE),
    rom("hml2.b7", 0x48000, 0x2000, 0x9088_C16D, RomFlags::NONE),
    rom("hml2.b8", 0x4A000, 0x2000, 0x9C2D_B94A, RomFlags::NONE),
    rom("hml2.b10", 0x4C000, 0x2000, 0xF01B_D7D4, RomFlags::NONE),
];
static HITNMISS_AUDIO: [RomEntry; 1] =
    [rom("hma3.1h", 0x0000, 0x2000, 0xF718_DA36, RomFlags::NONE)];
static HITNMISS2_AUDIO: [RomEntry; 1] =
    [rom("hma2.1h", 0x0000, 0x2000, 0x9BE4_8F45, RomFlags::NONE)];
static HITNMISS_SAMPLES: [RomEntry; 13] = [
    rom("hm2.2k", 0x00000, 0x2000, 0xD358_3B62, RomFlags::NONE),
    rom("hm2.2l", 0x02000, 0x2000, 0xC059_D51E, RomFlags::NONE),
    rom("hma.2m", 0x04000, 0x2000, 0x09BB_8495, RomFlags::NONE),
    rom("hma.2n", 0x06000, 0x2000, 0xE3D2_90DF, RomFlags::NONE),
    rom("hma.2p", 0x08000, 0x2000, 0xF93D_1AC0, RomFlags::NONE),
    rom("hma.2r", 0x0A000, 0x2000, 0x0F3A_090E, RomFlags::NONE),
    rom("hma.2s", 0x0C000, 0x2000, 0xC5D3_5F84, RomFlags::NONE),
    rom("hma.2t", 0x0E000, 0x2000, 0x9AA7_1457, RomFlags::NONE),
    rom("xba.1n", 0x16000, 0x2000, 0x2E85_5698, RomFlags::NONE),
    rom("hma.1p", 0x18000, 0x2000, 0x021D_89DD, RomFlags::NONE),
    rom("hma.1r", 0x1A000, 0x2000, 0xE8BB_33BC, RomFlags::NONE),
    rom("hma.1s", 0x1C000, 0x2000, 0x65F1_AA6E, RomFlags::NONE),
    rom("hma.1t", 0x1E000, 0x2000, 0xEB35_DFCC, RomFlags::NONE),
];

// --- Who Dunit ---
static WHODUNIT_MAIN: [RomEntry; 33] = [
    rom("wdl-9_1-a.1a", 0x08000, 0x2000, 0x903E_45F6, RomFlags::NONE),
    rom("wdl-9_3-a.3a", 0x0A000, 0x2000, 0x5D15_30F8, RomFlags::NONE),
    rom("wdl-9_4-a.4a", 0x0C000, 0x2000, 0x96C6_B81F, RomFlags::NONE),
    rom("wdl-9_6-a.6a", 0x0E000, 0x2000, 0xC9A8_64EC, RomFlags::NONE),
    rom("wdl-9_4-e.4e", 0x14000, 0x2000, 0x246C_836F, RomFlags::NONE),
    rom("wdl-9_6-e.6e", 0x16000, 0x2000, 0x65D5_51C0, RomFlags::NONE),
    rom("wdl-9_7-e.7e", 0x18000, 0x2000, 0xAEE7_A237, RomFlags::NONE),
    rom("wdl-9_8-e.8e", 0x1A000, 0x2000, 0xA1C1_E995, RomFlags::NONE),
    rom("wdl-9_10-e.10e", 0x1C000, 0x2000, 0xF24A_DDE5, RomFlags::NONE),
    rom("wdl-9_11-e.11e", 0x1E000, 0x2000, 0xAD6F_E69E, RomFlags::NONE),
    rom("wdl-9_1-d.1d", 0x20000, 0x2000, 0x3572_FB71, RomFlags::NONE),
    rom("wdl-9_3-d.3d", 0x22000, 0x2000, 0x1580_74F4, RomFlags::NONE),
    rom("wdl-9_4-d.4d", 0x24000, 0x2000, 0x601D_8BD0, RomFlags::NONE),
    rom("wdl-9_6-d.6d", 0x26000, 0x2000, 0xB72E_8F63, RomFlags::NONE),
    rom("wdl-9_7-d.7d", 0x28000, 0x2000, 0xE3F5_5A4B, RomFlags::NONE),
    rom("wdl-9_8-d.8d", 0x2A000, 0x2000, 0x9326_89C8, RomFlags::NONE),
    rom("wdl-9_10-d.10d", 0x2C000, 0x2000, 0x0C43_48F2, RomFlags::NONE),
    rom("wdl-9_11-d.11d", 0x2E000, 0x2000, 0x9239_1FFE, RomFlags::NONE),
    rom("wdl-9_1-c.1c", 0x30000, 0x2000, 0x21C6_2C90, RomFlags::NONE),
    rom("wdl-9_3-c.3c", 0x32000, 0x2000, 0xB221_188E, RomFlags::NONE),
    rom("wdl-9_4-c.4c", 0x34000, 0x2000, 0x7B58_DFAC, RomFlags::NONE),
    rom("wdl-9_6-c.6c", 0x36000, 0x2000, 0xABE0_BA57, RomFlags::NONE),
    rom("wdl-9_7-c.7c", 0x38000, 0x2000, 0x3CB3_FAAE, RomFlags::NONE),
    rom("wdl-9_8-c.8c", 0x3A000, 0x2000, 0x51E9_5D91, RomFlags::NONE),
    rom("wdl-9_10-c.10c", 0x3C000, 0x2000, 0xEAB1_2084, RomFlags::NONE),
    rom("wdl-9_11-c.11c", 0x3E000, 0x2000, 0xFE2C_532F, RomFlags::NONE),
    rom("wdl-9_1-b.1b", 0x40000, 0x2000, 0xCDAA_5CA0, RomFlags::NONE),
    rom("wdl-9_3-b.3b", 0x42000, 0x2000, 0x9BBC_8161, RomFlags::NONE),
    rom("wdl-9_4-b.4b", 0x44000, 0x2000, 0xEB7D_C583, RomFlags::NONE),
    rom("wdl-9_6-b.6b", 0x46000, 0x2000, 0x91C0_49A5, RomFlags::NONE),
    rom("wdl-9_7-b.7b", 0x48000, 0x2000, 0xFE0A_2D00, RomFlags::NONE),
    rom("wdl-9_8-b.8b", 0x4A000, 0x2000, 0x3379_2758, RomFlags::NONE),
    rom("wdl-9_10-b.10b", 0x4C000, 0x2000, 0xC5AB_5805, RomFlags::NONE),
];
static WHODUNIT8_MAIN: [RomEntry; 33] = [
    rom("wdl8.1a", 0x08000, 0x2000, 0x5065_8904, RomFlags::NONE),
    rom("wdl8.3a", 0x0A000, 0x2000, 0x5D15_30F8, RomFlags::NONE),
    rom("wdl8.4a", 0x0C000, 0x2000, 0x0323_D6B8, RomFlags::NONE),
    rom("wdl8.6a", 0x0E000, 0x2000, 0x771B_3FB1, RomFlags::NONE),
    rom("wdl8.4e", 0x14000, 0x2000, 0x33E4_4369, RomFlags::NONE),
    rom("wdl8.6e", 0x16000, 0x2000, 0x64B1_D850, RomFlags::NONE),
    rom("wdl8.7e", 0x18000, 0x2000, 0xAA54_CF90, RomFlags::NONE),
    rom("wdl8.8e", 0x1A000, 0x2000, 0xCBD6_1200, RomFlags::NONE),
    rom("wdl8.10e", 0x1C000, 0x2000, 0xF24A_DDE5, RomFlags::NONE),
    rom("wdl8.11e", 0x1E000, 0x2000, 0xAD6F_E69E, RomFlags::NONE),
    rom("wdl6.1d", 0x20000, 0x2000, 0x3572_FB71, RomFlags::NONE),
    rom("wdl6.3d", 0x22000, 0x2000, 0x1580_74F4, RomFlags::NONE),
    rom("wdl8.4d", 0x24000, 0x2000, 0x601D_8BD0, RomFlags::NONE),
    rom("wdl8.6d", 0x26000, 0x2000, 0xB72E_8F63, RomFlags::NONE),
    rom("wdl6.7d", 0x28000, 0x2000, 0xE3F5_5A4B, RomFlags::NONE),
    rom("wdl6.8d", 0x2A000, 0x2000, 0x9326_89C8, RomFlags::NONE),
    rom("wdl6.10d", 0x2C000, 0x2000, 0x0C43_48F2, RomFlags::NONE),
    rom("wdl8.11d", 0x2E000, 0x2000, 0x9239_1FFE, RomFlags::NONE),
    rom("wdl8.1c", 0x30000, 0x2000, 0x21C6_2C90, RomFlags::NONE),
    rom("wdl8.3c", 0x32000, 0x2000, 0x5A81_23BE, RomFlags::NONE),
    rom("wdl6.4c", 0x34000, 0x2000, 0x7B58_DFAC, RomFlags::NONE),
    rom("wdl6.6c", 0x36000, 0x2000, 0x9BE0_B9A9, RomFlags::NONE),
    rom("wdl6.7c", 0x38000, 0x2000, 0x3CB3_FAAE, RomFlags::NONE),
    rom("wdl6.8c", 0x3A000, 0x2000, 0x51E9_5D91, RomFlags::NONE),
    rom("wdl6.10c", 0x3C000, 0x2000, 0xEAB1_2084, RomFlags::NONE),
    rom("wdl6.11c", 0x3E000, 0x2000, 0xFE2C_532F, RomFlags::NONE),
    rom("wdl6.1b", 0x40000, 0x2000, 0xCDAA_5CA0, RomFlags::NONE),
    rom("wdl6.3b", 0x42000, 0x2000, 0x9BBC_8161, RomFlags::NONE),
    rom("wdl8.4b", 0x44000, 0x2000, 0xEB7D_C583, RomFlags::NONE),
    rom("wdl8.6b", 0x46000, 0x2000, 0x91C0_49A5, RomFlags::NONE),
    rom("wdl6.7b", 0x48000, 0x2000, 0xFE0A_2D00, RomFlags::NONE),
    rom("wdl8.8b", 0x4A000, 0x2000, 0x3379_2758, RomFlags::NONE),
    rom("wdl6.10b", 0x4C000, 0x2000, 0x2F48_CFDB, RomFlags::NONE),
];
static WHODUNIT_AUDIO: [RomEntry; 1] =
    [rom("wda-9_h-1.h1", 0x0000, 0x2000, 0xDC4B_36F0, RomFlags::NONE)];
static WHODUNIT8_AUDIO: [RomEntry; 1] =
    [rom("wda8.h1", 0x0000, 0x2000, 0x0090_E5A7, RomFlags::NONE)];
static WHODUNIT_SAMPLES: [RomEntry; 15] = [
    rom("wda-9_2-k.2k", 0x00000, 0x2000, 0xD495_1375, RomFlags::NONE),
    rom("wda-9_2-l.2l", 0x02000, 0x2000, 0xBE8D_CF07, RomFlags::NONE),
    rom("wda-9_2-m.2m", 0x04000, 0x2000, 0xFB38_9E2D, RomFlags::NONE),
    rom("wda-9_2-n.2n", 0x06000, 0x2000, 0x3849_BC78, RomFlags::NONE),
    rom("wda-9_2-p.2p", 0x08000, 0x2000, 0xD0DC_EA80, RomFlags::NONE),
    rom("wda-9_2-r.2r", 0x0A000, 0x2000, 0x748B_0930, RomFlags::NONE),
    rom("wda-9_2-s.2s", 0x0C000, 0x2000, 0x23D5_C5A9, RomFlags::NONE),
    rom("wda-9_2-t.2t", 0x0E000, 0x2000, 0xA807_536D, RomFlags::NONE),
    rom("wda-9_1-l.1l", 0x12000, 0x2000, 0x27B8_56BD, RomFlags::NONE),
    rom("wda-9_1-m.1m", 0x14000, 0x2000, 0x8E15_C601, RomFlags::NONE),
    rom("wda-9_1-n.1n", 0x16000, 0x2000, 0x2E85_5698, RomFlags::NONE),
    rom("wda-9_1-p.1p", 0x18000, 0x2000, 0x3FFA_AA22, RomFlags::NONE),
    rom("wda-9_1-r.1r", 0x1A000, 0x2000, 0x0579_A3B8, RomFlags::NONE),
    rom("wda-9_1-s.1s", 0x1C000, 0x2000, 0xF55C_3C6E, RomFlags::NONE),
    rom("wda-9_1-t.1t", 0x1E000, 0x2000, 0x3836_3B52, RomFlags::NONE),
];
static WHODUNIT8_SAMPLES: [RomEntry; 15] = [
    rom("wda6.k2", 0x00000, 0x2000, 0xD495_1375, RomFlags::NONE),
    rom("wda6.l2", 0x02000, 0x2000, 0xBE8D_CF07, RomFlags::NONE),
    rom("wda6.m2", 0x04000, 0x2000, 0xFB38_9E2D, RomFlags::NONE),
    rom("wda6.n2", 0x06000, 0x2000, 0x3849_BC78, RomFlags::NONE),
    rom("wda6.p2", 0x08000, 0x2000, 0xD0DC_EA80, RomFlags::NONE),
    rom("wda6.r2", 0x0A000, 0x2000, 0x748B_0930, RomFlags::NONE),
    rom("wda6.s2", 0x0C000, 0x2000, 0x23D5_C5A9, RomFlags::NONE),
    rom("wda6.t2", 0x0E000, 0x2000, 0xA807_536D, RomFlags::NONE),
    rom("wda8.l1", 0x12000, 0x2000, 0x27B8_56BD, RomFlags::NONE),
    rom("wda8.m1", 0x14000, 0x2000, 0x8E15_C601, RomFlags::NONE),
    rom("xba1.1n", 0x16000, 0x2000, 0x2E85_5698, RomFlags::NONE),
    rom("wda6.p1", 0x18000, 0x2000, 0x3FFA_AA22, RomFlags::NONE),
    rom("wda6.r1", 0x1A000, 0x2000, 0x0579_A3B8, RomFlags::NONE),
    rom("wda6.s1", 0x1C000, 0x2000, 0xF55C_3C6E, RomFlags::NONE),
    rom("wda6.t1", 0x1E000, 0x2000, 0x3836_3B52, RomFlags::NONE),
];

// --- Showdown ---
static SHOWDOWN_MAIN: [RomEntry; 28] = [
    rom("sld-5_1-a.1a", 0x08000, 0x2000, 0xE403_1507, RomFlags::NONE),
    rom("sld-5_3-a.3a", 0x0A000, 0x2000, 0xE7DE_171E, RomFlags::NONE),
    rom("sld-5_4-a.4a", 0x0C000, 0x2000, 0x5C86_83C9, RomFlags::NONE),
    rom("sld-5_6-a.6a", 0x0E000, 0x2000, 0x4A40_8379, RomFlags::NONE),
    rom("sld-5_11-e.11e", 0x1E000, 0x2000, 0x1C6B_34E5, RomFlags::NONE),
    rom("sld-5_1-d.1d", 0x20000, 0x2000, 0xDB4C_8CF6, RomFlags::NONE),
    rom("sld-5_3-d.3d", 0x22000, 0x2000, 0x2424_2867, RomFlags::NONE),
    rom("sld-5_4-d.4d", 0x24000, 0x2000, 0x36F2_47E9, RomFlags::NONE),
    rom("sld-5_6-d.6d", 0x26000, 0x2000, 0xC9B1_4D8D, RomFlags::NONE),
    rom("sld-5_7-d.7d", 0x28000, 0x2000, 0xFD05_4CD2, RomFlags::NONE),
    rom("sld-5_8-d.8d", 0x2A000, 0x2000, 0x8BF3_2822, RomFlags::NONE),
    rom("sld-5_10-d.10d", 0x2C000, 0x2000, 0xA205_1DA2, RomFlags::NONE),
    rom("sld-5_11-d.11d", 0x2E000, 0x2000, 0x0748_F345, RomFlags::NONE),
    rom("sld-5_1-c.1c", 0x30000, 0x2000, 0xC016_CF73, RomFlags::NONE),
    rom("sld-5_3-c.3c", 0x32000, 0x2000, 0x6525_03EE, RomFlags::NONE),
    rom("sld-5_4-c.4c", 0x34000, 0x2000, 0xB4DA_B193, RomFlags::NONE),
    rom("sld-5_6-c.6c", 0x36000, 0x2000, 0xA1E6_A2B3, RomFlags::NONE),
    rom("sld-5_7-c.7c", 0x38000, 0x2000, 0xBC1B_EA93, RomFlags::NONE),
    rom("sld-5_8-c.8c", 0x3A000, 0x2000, 0x337D_D7FA, RomFlags::NONE),
    rom("sld-5_10-c.10c", 0x3C000, 0x2000, 0x3AD3_2D71, RomFlags::NONE),
    rom("sld-5_11-c.11c", 0x3E000, 0x2000, 0x5FE9_1932, RomFlags::NONE),
    rom("sld-5_1-b.1b", 0x40000, 0x2000, 0x54FF_987E, RomFlags::NONE),
    rom("sld-5_3-b.3b", 0x42000, 0x2000, 0xE302_E915, RomFlags::NONE),
    rom("sld-5_4-b.4b", 0x44000, 0x2000, 0x1B98_1516, RomFlags::NONE),
    rom("sld-5_6-b.6b", 0x46000, 0x2000, 0x4EE0_0996, RomFlags::NONE),
    rom("sld-5_7-b.7b", 0x48000, 0x2000, 0x018B_7C00, RomFlags::NONE),
    rom("sld-5_8-b.8b", 0x4A000, 0x2000, 0x024F_E6EE, RomFlags::NONE),
    rom("sld-5_10-b.10b", 0x4C000, 0x2000, 0x0B31_8DFE, RomFlags::NONE),
];
static SHOWDOWN_AUDIO: [RomEntry; 1] =
    [rom("sda-5_h-1.h1", 0x0000, 0x2000, 0x6A10_FF47, RomFlags::NONE)];
static SHOWDOWN_SAMPLES: [RomEntry; 16] = [
    rom("sda-5_k-2.k2", 0x00000, 0x2000, 0x67A8_6F7F, RomFlags::NONE),
    rom("sda-5_l-2.l2", 0x02000, 0x2000, 0x0BB8_874B, RomFlags::NONE),
    rom("sda-5_m-2.m2", 0x04000, 0x2000, 0x8B77_EAC8, RomFlags::NONE),
    rom("sda-5_n-2.n2", 0x06000, 0x2000, 0x78E6_EED6, RomFlags::NONE),
    rom("sda-5_p-2.p2", 0x08000, 0x2000, 0x03A1_3435, RomFlags::NONE),
    rom("sda-5_r-2.r2", 0x0A000, 0x2000, 0x1B6B_7EAC, RomFlags::NONE),
    rom("sda-5_s-2.s2", 0x0C000, 0x2000, 0xB88A_EB82, RomFlags::NONE),
    rom("sda-5_t-2.t2", 0x0E000, 0x2000, 0x5C80_1F4D, RomFlags::NONE),
    rom("sda-5_k-1.k1", 0x10000, 0x2000, 0x4E1F_4F15, RomFlags::NONE),
    rom("sda-5_l-1.l1", 0x12000, 0x2000, 0x6779_A745, RomFlags::NONE),
    rom("sda-5_m-1.m1", 0x14000, 0x2000, 0x9CEB_D8EA, RomFlags::NONE),
    rom("sda-5_n-1.n1", 0x16000, 0x2000, 0x689D_8A3F, RomFlags::NONE),
    rom("sda-5_p-1.p1", 0x18000, 0x2000, 0x862B_350D, RomFlags::NONE),
    rom("sda-5_r-1.r1", 0x1A000, 0x2000, 0x95B0_99ED, RomFlags::NONE),
    rom("sda-5_s-1.s1", 0x1C000, 0x2000, 0x8F23_0881, RomFlags::NONE),
    rom("sda-5_t-1.t1", 0x1E000, 0x2000, 0x70E7_24C7, RomFlags::NONE),
];

// --- Yukon ---
static YUKON_MAIN: [RomEntry; 24] = [
    rom("yul-20.1a", 0x08000, 0x2000, 0xD892_9303, RomFlags::NONE),
    rom("yul-1.3a", 0x0A000, 0x2000, 0x165F_D218, RomFlags::NONE),
    rom("yul-1.4a", 0x0C000, 0x2000, 0x3082_32CE, RomFlags::NONE),
    rom("yul-1.6a", 0x0E000, 0x2000, 0x7DDD_6235, RomFlags::NONE),
    rom("yul-1.4d", 0x24000, 0x2000, 0xBCD5_676E, RomFlags::NONE),
    rom("yul-1.6d", 0x26000, 0x2000, 0x283C_1E25, RomFlags::NONE),
    rom("yul-1.7d", 0x28000, 0x2000, 0x7D03_232A, RomFlags::NONE),
    rom("yul-1.8d", 0x2A000, 0x2000, 0xA46A_0253, RomFlags::NONE),
    rom("yul-1.10d", 0x2C000, 0x2000, 0x9E2C_A5B3, RomFlags::NONE),
    rom("yul-1.11d", 0x2E000, 0x2000, 0x1D9F_0981, RomFlags::NONE),
    rom("yul-1.1c", 0x30000, 0x2000, 0xDC1A_8CE7, RomFlags::NONE),
    rom("yul-1.3c", 0x32000, 0x2000, 0xCE84_0607, RomFlags::NONE),
    rom("yul-1.4c", 0x34000, 0x2000, 0xF0C7_36AE, RomFlags::NONE),
    rom("yul-1.6c", 0x36000, 0x2000, 0x4877_9436, RomFlags::NONE),
    rom("yul-1.7c", 0x38000, 0x2000, 0xB653_AB9E, RomFlags::NONE),
    rom("yul-1.8c", 0x3A000, 0x2000, 0x3E29_1D7E, RomFlags::NONE),
    rom("yul-1.10c", 0x3C000, 0x2000, 0x7F67_7082, RomFlags::NONE),
    rom("yul-1.11c", 0x3E000, 0x2000, 0xB7F5_EA8D, RomFlags::NONE),
    rom("yul-1.1b", 0x40000, 0x2000, 0x75CB_768D, RomFlags::NONE),
    rom("yul-1.3b", 0x42000, 0x2000, 0xB76C_4EC9, RomFlags::NONE),
    rom("yul-1.4b", 0x44000, 0x2000, 0x1B98_1516, RomFlags::NONE),
    rom("yul-1.6b", 0x46000, 0x2000, 0xAB7B_77E2, RomFlags::NONE),
    rom("yul-1.7b", 0x48000, 0x2000, 0x30A6_2D8F, RomFlags::NONE),
    rom("yul-1.8b", 0x4A000, 0x2000, 0xFA85_B58E, RomFlags::NONE),
];
static YUKON1_MAIN: [RomEntry; 24] = [
    rom("yul-1.1a", 0x08000, 0x2000, 0x0286_411B, RomFlags::NONE),
    rom("yul-1.3a", 0x0A000, 0x2000, 0x165F_D218, RomFlags::NONE),
    rom("yul-1.4a", 0x0C000, 0x2000, 0x3082_32CE, RomFlags::NONE),
    rom("yul-1.6a", 0x0E000, 0x2000, 0x7DDD_6235, RomFlags::NONE),
    rom("yul-1.4d", 0x24000, 0x2000, 0xBCD5_676E, RomFlags::NONE),
    rom("yul-1.6d", 0x26000, 0x2000, 0x283C_1E25, RomFlags::NONE),
    rom("yul-1.7d", 0x28000, 0x2000, 0x7D03_232A, RomFlags::NONE),
    rom("yul-1.8d", 0x2A000, 0x2000, 0xA46A_0253, RomFlags::NONE),
    rom("yul-1.10d", 0x2C000, 0x2000, 0x9E2C_A5B3, RomFlags::NONE),
    rom("yul-1.11d", 0x2E000, 0x2000, 0x1D9F_0981, RomFlags::NONE),
    rom("yul-1.1c", 0x30000, 0x2000, 0xDC1A_8CE7, RomFlags::NONE),
    rom("yul-1.3c", 0x32000, 0x2000, 0xCE84_0607, RomFlags::NONE),
    rom("yul-1.4c", 0x34000, 0x2000, 0xF0C7_36AE, RomFlags::NONE),
    rom("yul-1.6c", 0x36000, 0x2000, 0x4877_9436, RomFlags::NONE),
    rom("yul-1.7c", 0x38000, 0x2000, 0xB653_AB9E, RomFlags::NONE),
    rom("yul-1.8c", 0x3A000, 0x2000, 0x3E29_1D7E, RomFlags::NONE),
    rom("yul-1.10c", 0x3C000, 0x2000, 0x7F67_7082, RomFlags::NONE),
    rom("yul-1.11c", 0x3E000, 0x2000, 0xB7F5_EA8D, RomFlags::NONE),
    rom("yul-1.1b", 0x40000, 0x2000, 0x75CB_768D, RomFlags::NONE),
    rom("yul-1.3b", 0x42000, 0x2000, 0xB76C_4EC9, RomFlags::NONE),
    rom("yul-1.4b", 0x44000, 0x2000, 0x1B98_1516, RomFlags::NONE),
    rom("yul-1.6b", 0x46000, 0x2000, 0xAB7B_77E2, RomFlags::NONE),
    rom("yul-1.7b", 0x48000, 0x2000, 0x30A6_2D8F, RomFlags::NONE),
    rom("yul-1.8b", 0x4A000, 0x2000, 0xFA85_B58E, RomFlags::NONE),
];
static YUKON_AUDIO: [RomEntry; 1] = [rom("yua-1.1h", 0x0000, 0x2000, 0xF0DF_665A, RomFlags::NONE)];
static YUKON_SAMPLES: [RomEntry; 16] = [
    rom("yua-1.2k", 0x00000, 0x2000, 0x67A8_6F7F, RomFlags::NONE),
    rom("yua-1.2l", 0x02000, 0x2000, 0x0BB8_874B, RomFlags::NONE),
    rom("yua-1.2m", 0x04000, 0x2000, 0x8B77_EAC8, RomFlags::NONE),
    rom("yua-1.2n", 0x06000, 0x2000, 0x78E6_EED6, RomFlags::NONE),
    rom("yua-1.2p", 0x08000, 0x2000, 0xA8FA_14B7, RomFlags::NONE),
    rom("yua-1.2r", 0x0A000, 0x2000, 0xCA97_8863, RomFlags::NONE),
    rom("yua-1.2s", 0x0C000, 0x2000, 0x74D5_1BE4, RomFlags::NONE),
    rom("yua-1.2t", 0x0E000, 0x2000, 0xE8A9_543E, RomFlags::NONE),
    rom("yua-1.1k", 0x10000, 0x2000, 0x4E1F_4F15, RomFlags::NONE),
    rom("yua-1.1l", 0x12000, 0x2000, 0x6779_A745, RomFlags::NONE),
    rom("yua-1.1m", 0x14000, 0x2000, 0x9CEB_D8EA, RomFlags::NONE),
    rom("yua-1.1n", 0x16000, 0x2000, 0x689D_8A3F, RomFlags::NONE),
    rom("yua-1.1p", 0x18000, 0x2000, 0x862B_350D, RomFlags::NONE),
    rom("yua-1.1r", 0x1A000, 0x2000, 0x95B0_99ED, RomFlags::NONE),
    rom("yua-1.1s", 0x1C000, 0x2000, 0x8F23_0881, RomFlags::NONE),
    rom("yua-1.1t", 0x1E000, 0x2000, 0x8092_6A5C, RomFlags::NONE),
];

macro_rules! exidy_regions {
    ($name:ident, $main:expr, $audio:expr, $samples:expr, $proms:expr, $prom_size:expr) => {
        static $name: [RomRegionDesc; 4] = [
            RomRegionDesc { name: "maincpu", total_size: 0x50000, fill_byte: 0, entries: $main },
            RomRegionDesc { name: "audiocpu", total_size: 0x02000, fill_byte: 0, entries: $audio },
            RomRegionDesc { name: "samples", total_size: 0x20000, fill_byte: 0, entries: $samples },
            RomRegionDesc { name: "proms", total_size: $prom_size, fill_byte: 0, entries: $proms },
        ];
    };
}

exidy_regions!(
    CROSSBOW_REGIONS,
    &CROSSBOW_MAIN,
    &CROSSBOW_AUDIO,
    &CROSSBOW_SAMPLES,
    &EXIDY440_PROMS,
    0x900
);
exidy_regions!(
    CHEYENNE_REGIONS,
    &CHEYENNE_MAIN,
    &CHEYENNE_AUDIO,
    &CHEYENNE_SAMPLES,
    &EXIDY440_PROMS,
    0x900
);
exidy_regions!(
    COMBAT_REGIONS,
    &COMBAT_MAIN,
    &COMBAT_AUDIO,
    &COMBAT_SAMPLES,
    &EXIDY440_PROMS,
    0x900
);
exidy_regions!(
    CATCH22_REGIONS,
    &CATCH22_MAIN,
    &COMBAT_AUDIO,
    &COMBAT_SAMPLES,
    &EXIDY440_PROMS,
    0x900
);
exidy_regions!(
    CRACKSHT_REGIONS,
    &CRACKSHT_MAIN,
    &CRACKSHT_AUDIO,
    &CRACKSHT_SAMPLES,
    &EXIDY440_PROMS,
    0x900
);
exidy_regions!(
    CLAYPIGN_REGIONS,
    &CLAYPIGN_MAIN,
    &CLAYPIGN_AUDIO,
    &CLAYPIGN_SAMPLES,
    &EXIDY440_PROMS,
    0x900
);
exidy_regions!(
    CHILLER_REGIONS,
    &CHILLER_MAIN,
    &CHILLER_AUDIO,
    &CHILLER_SAMPLES,
    &EXIDY440_PROMS,
    0x900
);
exidy_regions!(
    TOPSECEX_REGIONS,
    &TOPSECEX_MAIN,
    &TOPSECEX_AUDIO,
    &TOPSECEX_SAMPLES,
    &TOPSECEX_PROMS,
    0x900
);
exidy_regions!(
    HITNMISS_REGIONS,
    &HITNMISS_MAIN,
    &HITNMISS_AUDIO,
    &HITNMISS_SAMPLES,
    &EXIDY440_PROMS,
    0x900
);
exidy_regions!(
    HITNMISS2_REGIONS,
    &HITNMISS2_MAIN,
    &HITNMISS2_AUDIO,
    &HITNMISS_SAMPLES,
    &EXIDY440_PROMS,
    0x900
);
exidy_regions!(
    WHODUNIT_REGIONS,
    &WHODUNIT_MAIN,
    &WHODUNIT_AUDIO,
    &WHODUNIT_SAMPLES,
    &WHODUNIT_PROMS,
    0xB00
);
exidy_regions!(
    WHODUNIT8_REGIONS,
    &WHODUNIT8_MAIN,
    &WHODUNIT8_AUDIO,
    &WHODUNIT8_SAMPLES,
    &EXIDY440_PROMS,
    0x900
);
exidy_regions!(
    SHOWDOWN_REGIONS,
    &SHOWDOWN_MAIN,
    &SHOWDOWN_AUDIO,
    &SHOWDOWN_SAMPLES,
    &EXIDY440_PROMS,
    0x900
);
exidy_regions!(YUKON_REGIONS, &YUKON_MAIN, &YUKON_AUDIO, &YUKON_SAMPLES, &EXIDY440_PROMS, 0x900);
exidy_regions!(YUKON1_REGIONS, &YUKON1_MAIN, &YUKON_AUDIO, &YUKON_SAMPLES, &EXIDY440_PROMS, 0x900);

macro_rules! exidy_set {
    ($id:ident, $short:literal, $parent:expr, $desc:literal, $year:literal, $screen:expr, $ptr:expr, $ana:expr, $regions:expr) => {
        static $id: RomSetDesc = RomSetDesc {
            shortname: $short,
            parent: $parent,
            bios: None,
            description: $desc,
            manufacturer: "Exidy",
            year: $year,
            driver_id: DRIVER_ID,
            screen: $screen,
            players: 1,
            buttons: 2,
            uses_pointer: $ptr,
            uses_analog: $ana,
            regions: $regions,
        };
    };
}

exidy_set!(
    CROSSBOW_SET,
    "crossbow",
    None,
    "Crossbow (version 2.0)",
    "1983",
    EXIDY440_SCREEN,
    true,
    true,
    &CROSSBOW_REGIONS
);
exidy_set!(
    CHEYENNE_SET,
    "cheyenne",
    None,
    "Cheyenne (version 1.0)",
    "1984",
    EXIDY440_SCREEN,
    true,
    true,
    &CHEYENNE_REGIONS
);
exidy_set!(
    COMBAT_SET,
    "combat",
    None,
    "Combat (version 3.0)",
    "1985",
    EXIDY440_SCREEN,
    true,
    true,
    &COMBAT_REGIONS
);
exidy_set!(
    CATCH22_SET,
    "catch22",
    Some("combat"),
    "Catch-22 (version 8.0)",
    "1985",
    EXIDY440_SCREEN,
    true,
    true,
    &CATCH22_REGIONS
);
exidy_set!(
    CRACKSHT_SET,
    "cracksht",
    None,
    "Crackshot (version 2.0)",
    "1985",
    EXIDY440_SCREEN,
    true,
    true,
    &CRACKSHT_REGIONS
);
exidy_set!(
    CLAYPIGN_SET,
    "claypign",
    None,
    "Clay Pigeon (version 2.0)",
    "1986",
    EXIDY440_SCREEN,
    true,
    true,
    &CLAYPIGN_REGIONS
);
exidy_set!(
    CHILLER_SET,
    "chiller",
    None,
    "Chiller (version 3.0)",
    "1986",
    EXIDY440_SCREEN,
    true,
    true,
    &CHILLER_REGIONS
);
exidy_set!(
    TOPSECEX_SET,
    "topsecex",
    None,
    "Top Secret (Exidy) (version 1.0)",
    "1986",
    TOPSECEX_SCREEN,
    true,
    true,
    &TOPSECEX_REGIONS
);
exidy_set!(
    HITNMISS_SET,
    "hitnmiss",
    None,
    "Hit 'n Miss (version 3.0)",
    "1987",
    EXIDY440_SCREEN,
    true,
    true,
    &HITNMISS_REGIONS
);
exidy_set!(
    HITNMISS2_SET,
    "hitnmiss2",
    Some("hitnmiss"),
    "Hit 'n Miss (version 2.0)",
    "1987",
    EXIDY440_SCREEN,
    true,
    true,
    &HITNMISS2_REGIONS
);
exidy_set!(
    WHODUNIT_SET,
    "whodunit",
    None,
    "Who Dunit (version 9.0)",
    "1988",
    EXIDY440_SCREEN,
    true,
    true,
    &WHODUNIT_REGIONS
);
exidy_set!(
    WHODUNIT8_SET,
    "whodunit8",
    Some("whodunit"),
    "Who Dunit (version 8.0)",
    "1988",
    EXIDY440_SCREEN,
    true,
    true,
    &WHODUNIT8_REGIONS
);
exidy_set!(
    SHOWDOWN_SET,
    "showdown",
    None,
    "Showdown (version 5.0)",
    "1988",
    EXIDY440_SCREEN,
    true,
    true,
    &SHOWDOWN_REGIONS
);
exidy_set!(
    YUKON_SET,
    "yukon",
    None,
    "Yukon (version 2.0)",
    "1989",
    EXIDY440_SCREEN,
    true,
    true,
    &YUKON_REGIONS
);
exidy_set!(
    YUKON1_SET,
    "yukon1",
    Some("yukon"),
    "Yukon (version 1.0)",
    "1989",
    EXIDY440_SCREEN,
    true,
    true,
    &YUKON1_REGIONS
);

/// All registered Exidy 440 ROM sets (11 parents + 4 clones = 15 sets).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &CROSSBOW_SET,
    &CHEYENNE_SET,
    &COMBAT_SET,
    &CATCH22_SET,
    &CRACKSHT_SET,
    &CLAYPIGN_SET,
    &CHILLER_SET,
    &TOPSECEX_SET,
    &HITNMISS_SET,
    &HITNMISS2_SET,
    &WHODUNIT_SET,
    &WHODUNIT8_SET,
    &SHOWDOWN_SET,
    &YUKON_SET,
    &YUKON1_SET,
];
