//! Static ROM set manifests for the Nichibutsu Armed F / Terra Force / Legion /
//! Kozure Ookami / Crazy Climber 2 / Sky Robo (`armedf`) board family.
//!
//! Includes all 6 parent sets (`legion`, `terraf`, `kozure`, `cclimbr2`,
//! `armedf`, `skyrobo`) and 13 clones (`legionj`, `legionj2`, `legionjb`,
//! `legionjb2`, `terrafu`, `terrafua`, `terrafj`, `terrafjb`, `terrafb`,
//! `cclimbr2a`, `armedff`, `bigfghtr`, `skyrobobl`) from audited MAME `mame0289`
//! (`armedf.cpp`, BSD-3-Clause).
#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::armedf::DRIVER_ID;
use super::common::{rom, rom_b16, rom_opt};

const ARMEDF_REFRESH_HZ: f64 = 8_000_000.0 / (531.0 * 255.0);

const SCREEN_320_H: ScreenSpec = ScreenSpec {
    width: 320,
    height: 240,
    refresh_hz: ARMEDF_REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_320_V: ScreenSpec = ScreenSpec {
    width: 320,
    height: 240,
    refresh_hz: ARMEDF_REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

const SCREEN_288_H: ScreenSpec = ScreenSpec {
    width: 288,
    height: 224,
    refresh_hz: ARMEDF_REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_288_V: ScreenSpec = ScreenSpec {
    width: 288,
    height: 224,
    refresh_hz: ARMEDF_REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

// ---------------------------------------------------------------------------
// Legion (`legion`, `legionj`, `legionj2`, `legionjb`, `legionjb2`)
// ---------------------------------------------------------------------------

static LEGION_MAIN: &[RomEntry] = &[
    rom_b16("lg1.bin", 0x000001, 0x10000, 0xC4AE_B724),
    rom_b16("lg3.bin", 0x000000, 0x10000, 0x777E_4935),
    rom_b16("legion.1b", 0x020001, 0x10000, 0xC306_660A),
    rom_b16("legion.1d", 0x020000, 0x10000, 0xC2E4_5E1E),
];

static LEGIONJ_MAIN: &[RomEntry] = &[
    rom_b16("legion.e1", 0x000001, 0x10000, 0x977F_A324),
    rom_b16("legion.e5", 0x000000, 0x10000, 0x49E8_E1B7),
    rom_b16("legion.1b", 0x020001, 0x10000, 0xC306_660A),
    rom_b16("legion.1d", 0x020000, 0x10000, 0xC2E4_5E1E),
];

static LEGIONJ2_MAIN: &[RomEntry] = &[
    rom_b16("legion.e1", 0x000001, 0x10000, 0xB890_DA35),
    rom_b16("legion.e5", 0x000000, 0x10000, 0xD7EF_E310),
    rom_b16("legion.1b", 0x020001, 0x10000, 0xC306_660A),
    rom_b16("legion.1d", 0x020000, 0x10000, 0xC2E4_5E1E),
];

static LEGIONJB_MAIN: &[RomEntry] = &[
    rom_b16("legion.1a", 0x000001, 0x10000, 0x8C0C_DA1D),
    rom_b16("legion.1c", 0x000000, 0x10000, 0x2122_6660),
    rom_b16("legion.1b", 0x020001, 0x10000, 0xC306_660A),
    rom_b16("legion.1d", 0x020000, 0x10000, 0xC2E4_5E1E),
];

static LEGIONJB2_MAIN: &[RomEntry] = &[
    rom_b16("6-legion-27512.e1", 0x000001, 0x10000, 0xFB3D_944F),
    rom_b16("4-legion-27512.e5", 0x000000, 0x10000, 0x73A6_8507),
    rom_b16("5-legion-27512.e3", 0x020001, 0x10000, 0xC306_660A),
    rom_b16("3-legion-27512.e7", 0x020000, 0x10000, 0xC2E4_5E1E),
];

static LEGION_AUDIO: &[RomEntry] = &[
    rom("legion.1h", 0x00000, 0x04000, 0x2CA4_F7F0),
    rom("legion.1i", 0x04000, 0x08000, 0x79F4_A827),
];

static LEGION_TEXT: &[RomEntry] = &[rom("lg8.bin", 0x00000, 0x08000, 0xE059_6570)];
static LEGIONJ_TEXT: &[RomEntry] = &[rom("legion.1g", 0x00000, 0x08000, 0xC50B_0125)];

static LEGION_FG: &[RomEntry] = &[
    rom("legion.1e", 0x00000, 0x10000, 0xA9D7_0FAF),
    rom("legion.1f", 0x18000, 0x08000, 0xF018_313B),
];

static LEGION_BG: &[RomEntry] = &[rom("legion.1l", 0x00000, 0x10000, 0x29B8_ADAA)];

static LEGION_SPR: &[RomEntry] = &[
    rom_b16("legion.1k", 0x000000, 0x10000, 0xFF5A_0DB9),
    rom_b16("legion.1j", 0x000001, 0x10000, 0xBAE2_20C8),
];

static LEGION_MCU: &[RomEntry] = &[rom("lg7.bin", 0x0000, 0x4000, 0x533E_2B58)];

static LEGION_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0, entries: LEGION_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: LEGION_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: LEGION_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: LEGION_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: LEGION_BG },
    RomRegionDesc { name: "sprite", total_size: 0x20000, fill_byte: 0, entries: LEGION_SPR },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: LEGION_MCU },
];

static LEGIONJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: LEGIONJ_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: LEGION_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: LEGIONJ_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: LEGION_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: LEGION_BG },
    RomRegionDesc { name: "sprite", total_size: 0x20000, fill_byte: 0, entries: LEGION_SPR },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: LEGION_MCU },
];

static LEGIONJ2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: LEGIONJ2_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: LEGION_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: LEGIONJ_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: LEGION_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: LEGION_BG },
    RomRegionDesc { name: "sprite", total_size: 0x20000, fill_byte: 0, entries: LEGION_SPR },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: LEGION_MCU },
];

static LEGIONJB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: LEGIONJB_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: LEGION_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: LEGIONJ_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: LEGION_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: LEGION_BG },
    RomRegionDesc { name: "sprite", total_size: 0x20000, fill_byte: 0, entries: LEGION_SPR },
];

static LEGIONJB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: LEGIONJB2_MAIN,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: LEGION_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: LEGIONJ_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: LEGION_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: LEGION_BG },
    RomRegionDesc { name: "sprite", total_size: 0x20000, fill_byte: 0, entries: LEGION_SPR },
];

// ---------------------------------------------------------------------------
// Terra Force (`terraf`, `terrafu`, `terrafua`, `terrafj`, `terrafjb`, `terrafb`)
// ---------------------------------------------------------------------------

static TERRAF_MAIN: &[RomEntry] = &[
    rom_b16("8.6e", 0x00000, 0x10000, 0xFD58_FA06),
    rom_b16("3.6h", 0x00001, 0x10000, 0x5482_3A7D),
    rom_b16("7.4e", 0x20000, 0x10000, 0xFDE8_DE7E),
    rom_b16("2.4h", 0x20001, 0x10000, 0xDB98_7414),
    rom_b16("6.3e", 0x40000, 0x10000, 0xA5BB_8C3B),
    rom_b16("1.3h", 0x40001, 0x10000, 0xD2DE_6D28),
];

static TERRAFU_MAIN: &[RomEntry] = &[
    rom_b16("tf-8.6e", 0x00000, 0x10000, 0xFEA6_DD64),
    rom_b16("tf-3.6h", 0x00001, 0x10000, 0x02F9_D05A),
    rom_b16("tf-7.4e", 0x20000, 0x10000, 0xFDE8_DE7E),
    rom_b16("tf-2.4h", 0x20001, 0x10000, 0xDB98_7414),
    rom_b16("tf-6.3e", 0x40000, 0x08000, 0xB91E_9BA3),
    rom_b16("tf-1.3h", 0x40001, 0x08000, 0xD6E2_2375),
];

static TERRAFUA_MAIN: &[RomEntry] = &[
    rom_b16("8.6e", 0x00000, 0x10000, 0xFEA6_DD64),
    rom_b16("3.6h", 0x00001, 0x10000, 0x02F9_D05A),
    rom_b16("7.4e", 0x20000, 0x10000, 0xFDE8_DE7E),
    rom_b16("2.4h", 0x20001, 0x10000, 0xDB98_7414),
    rom_b16("6.3e", 0x40000, 0x10000, 0x9625_85BF),
    rom_b16("1.3h", 0x40001, 0x10000, 0x3F06_0451),
];

static TERRAFJ_MAIN: &[RomEntry] = &[
    rom_b16("tfj-8.bin", 0x00000, 0x10000, 0xB11A_6FA7),
    rom_b16("tfj-3.bin", 0x00001, 0x10000, 0x6C6A_A7ED),
    rom_b16("tfj-7.bin", 0x20000, 0x10000, 0xFDE8_DE7E),
    rom_b16("tfj-2.bin", 0x20001, 0x10000, 0xDB98_7414),
    rom_b16("tfj-6.bin", 0x40000, 0x10000, 0x4911_DFBF),
    rom_b16("tfj-1.bin", 0x40001, 0x10000, 0x9306_3D9A),
];

static TERRAFJB_MAIN: &[RomEntry] = &[
    rom_b16("tfj-8.bin", 0x00000, 0x10000, 0xB11A_6FA7),
    rom_b16("tfj-3.bin", 0x00001, 0x10000, 0x6C6A_A7ED),
    rom_b16("tfj-7.bin", 0x20000, 0x10000, 0xFDE8_DE7E),
    rom_b16("tfj-2.bin", 0x20001, 0x10000, 0xDB98_7414),
    rom_b16("tfb-6.bin", 0x40000, 0x08000, 0x552C_3C63),
    rom_b16("tfb-1.bin", 0x40001, 0x08000, 0x6A0B_94C7),
];

static TERRAFB_MAIN: &[RomEntry] = &[
    rom_b16("f-14.4s", 0x00000, 0x10000, 0x8E5F_557F),
    rom_b16("f-11.3s", 0x00001, 0x10000, 0x5320_162A),
    rom_b16("f-13.4p", 0x20000, 0x10000, 0xA869_51E0),
    rom_b16("f-9.3p", 0x20001, 0x10000, 0x58B5_F43B),
    rom_b16("f-12.4m", 0x40000, 0x08000, 0x4F0E_1D76),
    rom_b16("f-8.3m", 0x40001, 0x08000, 0xD101_4280),
];

static TERRAF_AUDIO: &[RomEntry] = &[rom("11.17k", 0x00000, 0x10000, 0x4407_D475)];
static TERRAFU_AUDIO: &[RomEntry] = &[rom("tf-001.17k", 0x00000, 0x10000, 0xEB6B_4138)];
static TERRAFUA_AUDIO: &[RomEntry] = &[rom("11.17k", 0x00000, 0x10000, 0xD4D6_0A51)];
static TERRAFJB_EXTRA: &[RomEntry] = &[rom("tfb-10.bin", 0x0000, 0x4000, 0x3F9A_A367)];
static TERRAF_TEXT: &[RomEntry] = &[rom("9.11e", 0x00000, 0x08000, 0xBC6F_7CBC)];

static TERRAF_FG: &[RomEntry] =
    &[rom("5.15h", 0x00000, 0x10000, 0x25D2_3DFD), rom("4.13h", 0x10000, 0x10000, 0xB9B0_FE27)];

static TERRAF_BG: &[RomEntry] =
    &[rom("15.8a", 0x00000, 0x10000, 0x2144_D8E0), rom("14.6a", 0x10000, 0x10000, 0x744F_5C9E)];

static TERRAF_SPR: &[RomEntry] = &[
    rom_b16("12.7d", 0x00000, 0x10000, 0x2D1F_2CEB),
    rom_b16("13.9d", 0x00001, 0x10000, 0x1D2F_92D6),
];

static TERRAFU_SPR: &[RomEntry] = &[
    rom_b16("tf-003.7d", 0x00000, 0x10000, 0xD740_85A1),
    rom_b16("tf-002.9d", 0x00001, 0x10000, 0x148A_A0C5),
];

static TERRAF_MCU: &[RomEntry] = &[rom("10.11c", 0x0000, 0x4000, 0xAC70_5812)];

static TERRAF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: TERRAF_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: TERRAF_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: TERRAF_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: TERRAF_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: TERRAF_BG },
    RomRegionDesc { name: "sprite", total_size: 0x20000, fill_byte: 0, entries: TERRAF_SPR },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: TERRAF_MCU },
];

static TERRAFU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: TERRAFU_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: TERRAFU_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: TERRAF_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: TERRAF_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: TERRAF_BG },
    RomRegionDesc { name: "sprite", total_size: 0x20000, fill_byte: 0, entries: TERRAFU_SPR },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: TERRAF_MCU },
];

static TERRAFUA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: TERRAFUA_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: TERRAFUA_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: TERRAF_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: TERRAF_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: TERRAF_BG },
    RomRegionDesc { name: "sprite", total_size: 0x20000, fill_byte: 0, entries: TERRAFU_SPR },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: TERRAF_MCU },
];

static TERRAFJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: TERRAFJ_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: TERRAF_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: TERRAF_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: TERRAF_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: TERRAF_BG },
    RomRegionDesc { name: "sprite", total_size: 0x20000, fill_byte: 0, entries: TERRAFU_SPR },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: TERRAF_MCU },
];

static TERRAFJB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: TERRAFJB_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: TERRAFU_AUDIO },
    RomRegionDesc { name: "extra", total_size: 0x04000, fill_byte: 0, entries: TERRAFJB_EXTRA },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: TERRAF_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: TERRAF_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: TERRAF_BG },
    RomRegionDesc { name: "sprite", total_size: 0x20000, fill_byte: 0, entries: TERRAFU_SPR },
];

static TERRAFB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: TERRAFB_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: TERRAFU_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: TERRAF_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: TERRAF_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: TERRAF_BG },
    RomRegionDesc { name: "sprite", total_size: 0x20000, fill_byte: 0, entries: TERRAFU_SPR },
];

// ---------------------------------------------------------------------------
// Kozure Ookami (`kozure`)
// ---------------------------------------------------------------------------

static KOZURE_MAIN: &[RomEntry] = &[
    rom_b16("kozure8.6e", 0x00000, 0x10000, 0x6BBF_B1E6),
    rom_b16("kozure3.6h", 0x00001, 0x10000, 0xF917_8EC8),
    rom_b16("kozure7.5e", 0x20000, 0x10000, 0xA7EE_09BB),
    rom_b16("kozure2.5h", 0x20001, 0x10000, 0x236D_820F),
    rom_b16("kozure6.3e", 0x40000, 0x10000, 0x9120_E728),
    rom_b16("kozure1.3h", 0x40001, 0x10000, 0x345F_E7A5),
];

static KOZURE_AUDIO: &[RomEntry] = &[rom("kozure11.17k", 0x00000, 0x10000, 0xDBA5_1E2D)];
static KOZURE_TEXT: &[RomEntry] = &[rom("kozure9.11e", 0x00000, 0x08000, 0xE041_356E)];

static KOZURE_FG: &[RomEntry] = &[
    rom("kozure5.15h", 0x00000, 0x20000, 0x0B51_0258),
    rom("kozure4.14h", 0x20000, 0x10000, 0xFB8E_13E6),
];

static KOZURE_BG: &[RomEntry] = &[rom("kozure14.8a", 0x00000, 0x10000, 0x94A9_C3D0)];

static KOZURE_SPR: &[RomEntry] = &[
    rom_b16("kozure12.8d", 0x00000, 0x20000, 0x15F4_021D),
    rom_b16("kozure13.9d", 0x00001, 0x20000, 0xB3B6_C753),
];

static KOZURE_MCU: &[RomEntry] = &[rom("kozure10.11c", 0x0000, 0x4000, 0xF48B_E21D)];

static KOZURE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0, entries: KOZURE_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: KOZURE_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: KOZURE_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x40000, fill_byte: 0, entries: KOZURE_FG },
    RomRegionDesc { name: "background", total_size: 0x10000, fill_byte: 0, entries: KOZURE_BG },
    RomRegionDesc { name: "sprite", total_size: 0x40000, fill_byte: 0, entries: KOZURE_SPR },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: KOZURE_MCU },
];

// ---------------------------------------------------------------------------
// Crazy Climber 2 (`cclimbr2`, `cclimbr2a`)
// ---------------------------------------------------------------------------

static CCLIMBR2_MAIN: &[RomEntry] = &[
    rom_b16("4.bin", 0x00000, 0x10000, 0x7922_EA14),
    rom_b16("1.bin", 0x00001, 0x10000, 0x2AC7_ED67),
    rom_b16("6.bin", 0x20000, 0x10000, 0x7905_C992),
    rom_b16("5.bin", 0x20001, 0x10000, 0x47BE_6C1E),
    rom_b16("3.bin", 0x40000, 0x10000, 0x1FB1_10D6),
    rom_b16("2.bin", 0x40001, 0x10000, 0x0024_C15B),
];

static CCLIMBR2A_MAIN: &[RomEntry] = &[
    rom_b16("4a.bin", 0x00000, 0x10000, 0xE1D3_192C),
    rom_b16("1a.bin", 0x00001, 0x10000, 0x3EF8_4974),
    rom_b16("6.bin", 0x20000, 0x10000, 0x7905_C992),
    rom_b16("5.bin", 0x20001, 0x10000, 0x47BE_6C1E),
    rom_b16("3.bin", 0x40000, 0x10000, 0x1FB1_10D6),
    rom_b16("2.bin", 0x40001, 0x10000, 0x0024_C15B),
];

static CCLIMBR2_AUDIO: &[RomEntry] =
    &[rom("11.bin", 0x00000, 0x04000, 0xFE01_75BE), rom("12.bin", 0x04000, 0x08000, 0x5DDF_18F2)];

static CCLIMBR2_TEXT: &[RomEntry] = &[rom("10.bin", 0x00000, 0x08000, 0x7F47_5266)];

static CCLIMBR2_FG: &[RomEntry] =
    &[rom("7.bin", 0x00000, 0x10000, 0xCBDD_3906), rom("8.bin", 0x10000, 0x10000, 0xB2A6_13C0)];

static CCLIMBR2_BG: &[RomEntry] =
    &[rom("17.bin", 0x00000, 0x10000, 0xE24B_B2D7), rom("18.bin", 0x10000, 0x10000, 0x5683_4554)];

static CCLIMBR2_SPR: &[RomEntry] = &[
    rom_b16("15.bin", 0x00000, 0x10000, 0x4BF8_38BE),
    rom_b16("13.bin", 0x00001, 0x10000, 0x6B6E_C999),
    rom_b16("16.bin", 0x20000, 0x10000, 0x21A2_65C5),
    rom_b16("14.bin", 0x20001, 0x10000, 0xF426_A4AD),
];

static CCLIMBR2_MCU: &[RomEntry] = &[rom("9.bin", 0x0000, 0x4000, 0x740D_260F)];

static CCLIMBR2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0, entries: CCLIMBR2_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: CCLIMBR2_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: CCLIMBR2_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: CCLIMBR2_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: CCLIMBR2_BG },
    RomRegionDesc { name: "sprite", total_size: 0x40000, fill_byte: 0, entries: CCLIMBR2_SPR },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: CCLIMBR2_MCU },
];

static CCLIMBR2A_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0, entries: CCLIMBR2A_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: CCLIMBR2_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: CCLIMBR2_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: CCLIMBR2_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: CCLIMBR2_BG },
    RomRegionDesc { name: "sprite", total_size: 0x40000, fill_byte: 0, entries: CCLIMBR2_SPR },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: CCLIMBR2_MCU },
];

// ---------------------------------------------------------------------------
// Armed F (`armedf`, `armedff`)
// ---------------------------------------------------------------------------

static ARMEDF_MAIN: &[RomEntry] = &[
    rom_b16("06.3d", 0x00000, 0x10000, 0x0F90_15E2),
    rom_b16("01.3f", 0x00001, 0x10000, 0x816F_F7C5),
    rom_b16("07.5d", 0x20000, 0x10000, 0x5B31_44A5),
    rom_b16("02.4f", 0x20001, 0x10000, 0xFA10_C29D),
    rom_b16("af_08.rom", 0x40000, 0x10000, 0xD1D4_3600),
    rom_b16("af_03.rom", 0x40001, 0x10000, 0xBBE1_FE2D),
];

static ARMEDFF_MAIN: &[RomEntry] = &[
    rom_b16("af_06.rom", 0x00000, 0x10000, 0xC532_6603),
    rom_b16("af_01.rom", 0x00001, 0x10000, 0x458E_9542),
    rom_b16("af_07.rom", 0x20000, 0x10000, 0xCC85_17F5),
    rom_b16("af_02.rom", 0x20001, 0x10000, 0x214E_F220),
    rom_b16("af_08.rom", 0x40000, 0x10000, 0xD1D4_3600),
    rom_b16("af_03.rom", 0x40001, 0x10000, 0xBBE1_FE2D),
];

static ARMEDF_AUDIO: &[RomEntry] = &[rom("af_10.rom", 0x00000, 0x10000, 0xC5EA_CB87)];
static ARMEDF_TEXT: &[RomEntry] = &[rom("09.11c", 0x00000, 0x08000, 0x5C69_93D5)];
static ARMEDFF_TEXT: &[RomEntry] = &[rom("af_09.rom", 0x00000, 0x08000, 0x7025_E92D)];

static ARMEDF_FG: &[RomEntry] = &[
    rom("af_04.rom", 0x00000, 0x10000, 0x44D3_AF4F),
    rom("af_05.rom", 0x10000, 0x10000, 0x9207_6CAB),
];

static ARMEDF_BG: &[RomEntry] = &[
    rom("af_14.rom", 0x00000, 0x10000, 0x8C5D_C5A7),
    rom("af_13.rom", 0x10000, 0x10000, 0x136A_58A3),
];

static ARMEDF_SPR: &[RomEntry] = &[
    rom_b16("af_11.rom", 0x00000, 0x20000, 0xB46C_473C),
    rom_b16("af_12.rom", 0x00001, 0x20000, 0x23CB_6BFE),
];

static ARMEDF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0, entries: ARMEDF_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: ARMEDF_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: ARMEDF_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: ARMEDF_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: ARMEDF_BG },
    RomRegionDesc { name: "sprite", total_size: 0x40000, fill_byte: 0, entries: ARMEDF_SPR },
];

static ARMEDFF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0, entries: ARMEDFF_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: ARMEDF_AUDIO },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: ARMEDFF_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x20000, fill_byte: 0, entries: ARMEDF_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: ARMEDF_BG },
    RomRegionDesc { name: "sprite", total_size: 0x40000, fill_byte: 0, entries: ARMEDF_SPR },
];

// ---------------------------------------------------------------------------
// Sky Robo / Tatakae! Big Fighter (`skyrobo`, `bigfghtr`, `skyrobobl`)
// ---------------------------------------------------------------------------

static SKYROBO_MAIN: &[RomEntry] = &[
    rom_b16("3", 0x00000, 0x20000, 0x02D8_BA9F),
    rom_b16("1", 0x00001, 0x20000, 0xFCFD_9E2E),
    rom_b16("4", 0x40000, 0x20000, 0x37CE_D4B7),
    rom_b16("2", 0x40001, 0x20000, 0x88D5_2F8E),
];

static BIGFGHTR_MAIN: &[RomEntry] = &[
    rom_b16("3.ic3", 0x00000, 0x20000, 0xE1E1_F291),
    rom_b16("1.ic2", 0x00001, 0x20000, 0x1100_D991),
    rom_b16("4.ic5", 0x40000, 0x20000, 0x2464_A83B),
    rom_b16("2.ic4", 0x40001, 0x20000, 0xB47B_BCD5),
];

static SKYROBOBL_MAIN: &[RomEntry] = &[
    rom_b16("d3", 0x00000, 0x10000, 0xF29E_3C2F),
    rom_b16("f3", 0x00001, 0x10000, 0xB8F2_EA33),
    rom_b16("d5", 0x20000, 0x10000, 0x7A01_C2CD),
    rom_b16("f5", 0x20001, 0x10000, 0x070A_B490),
    rom_b16("d6", 0x40000, 0x10000, 0x509B_4BBD),
    rom_b16("f6", 0x40001, 0x10000, 0x8FA1_34A3),
    rom_b16("r", 0x60000, 0x10000, 0xEFCA_CCE6),
    rom_b16("l", 0x60001, 0x10000, 0xEB53_AB48),
];

static SKYROBO_AUDIO: &[RomEntry] = &[rom("8.17k", 0x00000, 0x10000, 0x0AEA_B61E)];
static SKYROBO_MCU: &[RomEntry] =
    &[rom_opt("i8751.bin", 0x00000, 0x1000, 0x64A0_D225, RomFlags::BAD_DUMP)];
static BIGFGHTR_MCU: &[RomEntry] = &[rom("i8751.bin", 0x00000, 0x1000, 0x64A0_D225)];
static SKYROBOBL_MCU: &[RomEntry] =
    &[rom_opt("d8748hd", 0x00000, 0x0400, 0, RomFlags::NO_DUMP.with(RomFlags::OPTIONAL))];

static SKYROBO_TEXT: &[RomEntry] = &[rom("7", 0x00000, 0x08000, 0xF556_EF28)];
static BIGFGHTR_TEXT: &[RomEntry] = &[rom("7.11c", 0x00000, 0x08000, 0x1809_E79F)];

static SKYROBO_FG: &[RomEntry] =
    &[rom("5.13f", 0x00000, 0x20000, 0xD440_A29F), rom("6.15f", 0x20000, 0x10000, 0x2746_9A76)];

static SKYROBOBL_FG: &[RomEntry] =
    &[rom("5.13f", 0x00000, 0x20000, 0xC901_5E2E), rom("6.15f", 0x20000, 0x10000, 0x2746_9A76)];

static SKYROBO_BG: &[RomEntry] =
    &[rom("12.8a", 0x00000, 0x10000, 0xA569_4EA9), rom("11.6a", 0x10000, 0x10000, 0x10B7_4E2C)];

static SKYROBO_SPR: &[RomEntry] = &[
    rom_b16("9.8d", 0x00000, 0x20000, 0xFE67_800E),
    rom_b16("10.9d", 0x00001, 0x20000, 0xDCB8_28C4),
];

static SKYROBO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: SKYROBO_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: SKYROBO_AUDIO },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0, entries: SKYROBO_MCU },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: SKYROBO_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x30000, fill_byte: 0, entries: SKYROBO_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: SKYROBO_BG },
    RomRegionDesc { name: "sprite", total_size: 0x40000, fill_byte: 0, entries: SKYROBO_SPR },
];

static BIGFGHTR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: BIGFGHTR_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: SKYROBO_AUDIO },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0, entries: BIGFGHTR_MCU },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: BIGFGHTR_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x30000, fill_byte: 0, entries: SKYROBO_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: SKYROBO_BG },
    RomRegionDesc { name: "sprite", total_size: 0x40000, fill_byte: 0, entries: SKYROBO_SPR },
];

static SKYROBOBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: SKYROBOBL_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: SKYROBO_AUDIO },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0, entries: SKYROBOBL_MCU },
    RomRegionDesc { name: "text", total_size: 0x08000, fill_byte: 0, entries: SKYROBO_TEXT },
    RomRegionDesc { name: "foreground", total_size: 0x30000, fill_byte: 0, entries: SKYROBOBL_FG },
    RomRegionDesc { name: "background", total_size: 0x20000, fill_byte: 0, entries: SKYROBO_BG },
    RomRegionDesc { name: "sprite", total_size: 0x40000, fill_byte: 0, entries: SKYROBO_SPR },
];

// ---------------------------------------------------------------------------
// Set descriptors (6 parents + 13 clones = 19 sets)
// ---------------------------------------------------------------------------

static LEGION_DESC: RomSetDesc = RomSetDesc {
    shortname: "legion",
    parent: None,
    bios: None,
    description: "Legion - Spinner-87 (World ver 2.03)",
    year: "1987",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_288_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LEGION_REGIONS,
};

static LEGIONJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "legionj",
    parent: Some("legion"),
    bios: None,
    description: "Chouji Meikyuu Legion (Japan ver 1.05, set 1)",
    year: "1987",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_288_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LEGIONJ_REGIONS,
};

static LEGIONJ2_DESC: RomSetDesc = RomSetDesc {
    shortname: "legionj2",
    parent: Some("legion"),
    bios: None,
    description: "Chouji Meikyuu Legion (Japan ver 1.05, set 2)",
    year: "1987",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_288_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LEGIONJ2_REGIONS,
};

static LEGIONJB_DESC: RomSetDesc = RomSetDesc {
    shortname: "legionjb",
    parent: Some("legion"),
    bios: None,
    description: "Chouji Meikyuu Legion (Japan ver 1.05, bootleg set 1)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_288_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LEGIONJB_REGIONS,
};

static LEGIONJB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "legionjb2",
    parent: Some("legion"),
    bios: None,
    description: "Chouji Meikyuu Legion (Japan ver 1.05, bootleg set 2)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_288_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LEGIONJB2_REGIONS,
};

static TERRAF_DESC: RomSetDesc = RomSetDesc {
    shortname: "terraf",
    parent: None,
    bios: None,
    description: "Terra Force",
    year: "1987",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_320_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TERRAF_REGIONS,
};

static TERRAFU_DESC: RomSetDesc = RomSetDesc {
    shortname: "terrafu",
    parent: Some("terraf"),
    bios: None,
    description: "Terra Force (US)",
    year: "1987",
    manufacturer: "Nichibutsu USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_320_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TERRAFU_REGIONS,
};

static TERRAFUA_DESC: RomSetDesc = RomSetDesc {
    shortname: "terrafua",
    parent: Some("terraf"),
    bios: None,
    description: "Terra Force (US, alternate sound)",
    year: "1987",
    manufacturer: "Nichibutsu USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_320_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TERRAFUA_REGIONS,
};

static TERRAFJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "terrafj",
    parent: Some("terraf"),
    bios: None,
    description: "Terra Force (Japan)",
    year: "1987",
    manufacturer: "Nichibutsu Japan",
    driver_id: DRIVER_ID,
    screen: SCREEN_320_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TERRAFJ_REGIONS,
};

static TERRAFJB_DESC: RomSetDesc = RomSetDesc {
    shortname: "terrafjb",
    parent: Some("terraf"),
    bios: None,
    description: "Terra Force (Japan, bootleg with additional Z80)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_320_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TERRAFJB_REGIONS,
};

static TERRAFB_DESC: RomSetDesc = RomSetDesc {
    shortname: "terrafb",
    parent: Some("terraf"),
    bios: None,
    description: "Terra Force (Japan, bootleg set 2)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_320_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TERRAFB_REGIONS,
};

static KOZURE_DESC: RomSetDesc = RomSetDesc {
    shortname: "kozure",
    parent: None,
    bios: None,
    description: "Kozure Ookami (Japan)",
    year: "1987",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_320_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KOZURE_REGIONS,
};

static CCLIMBR2_DESC: RomSetDesc = RomSetDesc {
    shortname: "cclimbr2",
    parent: None,
    bios: None,
    description: "Crazy Climber 2 (Japan)",
    year: "1988",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_288_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: CCLIMBR2_REGIONS,
};

static CCLIMBR2A_DESC: RomSetDesc = RomSetDesc {
    shortname: "cclimbr2a",
    parent: Some("cclimbr2"),
    bios: None,
    description: "Crazy Climber 2 (Japan, Harder)",
    year: "1988",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_288_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: CCLIMBR2A_REGIONS,
};

static ARMEDF_DESC: RomSetDesc = RomSetDesc {
    shortname: "armedf",
    parent: None,
    bios: None,
    description: "Armed F (Japan)",
    year: "1988",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_320_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ARMEDF_REGIONS,
};

static ARMEDFF_DESC: RomSetDesc = RomSetDesc {
    shortname: "armedff",
    parent: Some("armedf"),
    bios: None,
    description: "Armed F (Fillmore license)",
    year: "1988",
    manufacturer: "Nichibutsu (Fillmore license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_320_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ARMEDFF_REGIONS,
};

static SKYROBO_DESC: RomSetDesc = RomSetDesc {
    shortname: "skyrobo",
    parent: None,
    bios: None,
    description: "Sky Robo",
    year: "1989",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_320_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SKYROBO_REGIONS,
};

static BIGFGHTR_DESC: RomSetDesc = RomSetDesc {
    shortname: "bigfghtr",
    parent: Some("skyrobo"),
    bios: None,
    description: "Tatakae! Big Fighter (Japan)",
    year: "1989",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_320_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BIGFGHTR_REGIONS,
};

static SKYROBOBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "skyrobobl",
    parent: Some("skyrobo"),
    bios: None,
    description: "Sky Robo (bootleg)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_320_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SKYROBOBL_REGIONS,
};

/// All static ROM set manifests for the `armedf` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &LEGION_DESC,
    &LEGIONJ_DESC,
    &LEGIONJ2_DESC,
    &LEGIONJB_DESC,
    &LEGIONJB2_DESC,
    &TERRAF_DESC,
    &TERRAFU_DESC,
    &TERRAFUA_DESC,
    &TERRAFJ_DESC,
    &TERRAFJB_DESC,
    &TERRAFB_DESC,
    &KOZURE_DESC,
    &CCLIMBR2_DESC,
    &CCLIMBR2A_DESC,
    &ARMEDF_DESC,
    &ARMEDFF_DESC,
    &SKYROBO_DESC,
    &BIGFGHTR_DESC,
    &SKYROBOBL_DESC,
];
