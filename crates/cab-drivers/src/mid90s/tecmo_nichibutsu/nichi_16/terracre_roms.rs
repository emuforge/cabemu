//! Static ROM set manifests for the Nichibutsu Terra Cresta / Soldier Girl Amazon /
//! Kid no Hore Hore Daisakusen (`terracre`) board family.
//!
//! Includes all 3 parent sets (`terracre`, `amazon`, `horekid`) and 8 clones
//! (`terracreo`, `terracrea`, `terracren`, `amazont`, `amatelas`, `horekidb`,
//! `horekidb2`, `boobhack`) from audited MAME `mame0289` (`terracre.cpp`, BSD-3-Clause).
#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::common::{rom, rom_b16, rom_opt};
use super::terracre::DRIVER_ID;

const TERRACRE_SCREEN: ScreenSpec =
    ScreenSpec { width: 256, height: 224, refresh_hz: 60.0, orientation: Orientation::Rotate270 };

// ---------------------------------------------------------------------------
// Terra Cresta (`terracre`, `terracreo`, `terracrea`, `terracren`)
// ---------------------------------------------------------------------------

static TERRACRE_MAIN: &[RomEntry] = &[
    rom_b16("1.4b", 0x00001, 0x8000, 0x6093_2770),
    rom_b16("3.4d", 0x00000, 0x8000, 0xCB36_240E),
    rom_b16("2.6b", 0x10001, 0x8000, 0x5393_52F2),
    rom_b16("4.6d", 0x10000, 0x8000, 0x1938_7586),
];

static TERRACREO_MAIN: &[RomEntry] = &[
    rom_b16("1.4b", 0x00001, 0x4000, 0x76F1_7479),
    rom_b16("5.4d", 0x00000, 0x4000, 0x8119_F06E),
    rom_b16("2.6b", 0x08001, 0x4000, 0xBA4B_5822),
    rom_b16("6.6d", 0x08000, 0x4000, 0xCA48_52F6),
    rom_b16("3.7b", 0x10001, 0x4000, 0xD077_1BBA),
    rom_b16("7.7d", 0x10000, 0x4000, 0x029D_59D9),
    rom_b16("4.9b", 0x18001, 0x4000, 0x6922_7B56),
    rom_b16("8.9d", 0x18000, 0x4000, 0x5A67_2942),
];

static TERRACRE_AUDIO: &[RomEntry] = &[
    rom("11.15b", 0x0000, 0x4000, 0x604C_3B11),
    rom("12.17b", 0x4000, 0x4000, 0xAFFC_898D),
    rom("13.18b", 0x8000, 0x4000, 0x302D_C0AB),
];

static TERRACREA_AUDIO: &[RomEntry] = &[
    rom("11.15b", 0x0000, 0x4000, 0x604C_3B11),
    rom("12.17b", 0x4000, 0x4000, 0x9E9B_3808),
    rom("13.18b", 0x8000, 0x4000, 0x302D_C0AB),
];

static TERRACREN_AUDIO: &[RomEntry] =
    &[rom("11.15b", 0x0000, 0x4000, 0x790D_DFA9), rom("12.17b", 0x4000, 0x4000, 0xD453_1113)];

static TERRACRE_FG: &[RomEntry] = &[rom("14.16g", 0x00000, 0x2000, 0x591A_3804)];
static TERRACREO_FG: &[RomEntry] = &[rom("18.16g", 0x00000, 0x2000, 0x591A_3804)];

static TERRACRE_BG: &[RomEntry] =
    &[rom("5.15f", 0x00000, 0x8000, 0x984A_597F), rom("6.17f", 0x08000, 0x8000, 0x30E2_97FF)];

static TERRACREO_BG: &[RomEntry] =
    &[rom("9.15f", 0x00000, 0x8000, 0x984A_597F), rom("10.17f", 0x08000, 0x8000, 0x30E2_97FF)];

static TERRACRE_SPR: &[RomEntry] = &[
    rom("7.6e", 0x00000, 0x4000, 0xBCF7_740B),
    rom("8.7e", 0x04000, 0x4000, 0xA70B_565C),
    rom("9.6g", 0x08000, 0x4000, 0x4A9E_C3E6),
    rom("10.7g", 0x0C000, 0x4000, 0x4507_49FC),
];

static TERRACREO_SPR: &[RomEntry] = &[
    rom("14.6e", 0x00000, 0x4000, 0xBCF7_740B),
    rom("15.7e", 0x04000, 0x4000, 0xA70B_565C),
    rom("16.6g", 0x08000, 0x4000, 0x4A9E_C3E6),
    rom("17.7g", 0x0C000, 0x4000, 0x4507_49FC),
];

static TERRACRE_PROMS: &[RomEntry] = &[
    rom("3.10f", 0x0000, 0x0100, 0xCE07_C544),
    rom("2.11f", 0x0100, 0x0100, 0x566D_323A),
    rom("1.12f", 0x0200, 0x0100, 0x7EA6_3946),
    rom("4.2g", 0x0300, 0x0100, 0x0860_9BAD),
];

static TERRACRE_PALBANK: &[RomEntry] = &[rom("5.4e", 0x0000, 0x0100, 0x2C43_991F)];

static TERRACRE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0, entries: TERRACRE_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: TERRACRE_AUDIO },
    RomRegionDesc { name: "fgtiles", total_size: 0x02000, fill_byte: 0, entries: TERRACRE_FG },
    RomRegionDesc { name: "bgtiles", total_size: 0x10000, fill_byte: 0, entries: TERRACRE_BG },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: TERRACRE_SPR },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: TERRACRE_PROMS },
    RomRegionDesc {
        name: "palbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: TERRACRE_PALBANK,
    },
];

static TERRACREO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0, entries: TERRACREO_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: TERRACRE_AUDIO },
    RomRegionDesc { name: "fgtiles", total_size: 0x02000, fill_byte: 0, entries: TERRACREO_FG },
    RomRegionDesc { name: "bgtiles", total_size: 0x10000, fill_byte: 0, entries: TERRACREO_BG },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: TERRACREO_SPR },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: TERRACRE_PROMS },
    RomRegionDesc {
        name: "palbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: TERRACRE_PALBANK,
    },
];

static TERRACREA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0, entries: TERRACREO_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: TERRACREA_AUDIO },
    RomRegionDesc { name: "fgtiles", total_size: 0x02000, fill_byte: 0, entries: TERRACREO_FG },
    RomRegionDesc { name: "bgtiles", total_size: 0x10000, fill_byte: 0, entries: TERRACREO_BG },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: TERRACREO_SPR },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: TERRACRE_PROMS },
    RomRegionDesc {
        name: "palbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: TERRACRE_PALBANK,
    },
];

static TERRACREN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0, entries: TERRACREO_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: TERRACREN_AUDIO },
    RomRegionDesc { name: "fgtiles", total_size: 0x02000, fill_byte: 0, entries: TERRACREO_FG },
    RomRegionDesc { name: "bgtiles", total_size: 0x10000, fill_byte: 0, entries: TERRACREO_BG },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: TERRACREO_SPR },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: TERRACRE_PROMS },
    RomRegionDesc {
        name: "palbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: TERRACRE_PALBANK,
    },
];

// ---------------------------------------------------------------------------
// Soldier Girl Amazon / Amatelass (`amazon`, `amazont`, `amatelas`)
// ---------------------------------------------------------------------------

static AMAZON_MAIN: &[RomEntry] = &[
    rom_b16("11.4d", 0x00000, 0x8000, 0x6C7F_85C5),
    rom_b16("9.4b", 0x00001, 0x8000, 0xE1B7_A989),
    rom_b16("12.6d", 0x10000, 0x8000, 0x4DE8_A3EE),
    rom_b16("10.6b", 0x10001, 0x8000, 0xD86B_AD81),
];

static AMAZONT_MAIN: &[RomEntry] = &[
    rom_b16("5.4d", 0x00000, 0x8000, 0xAE39_432F),
    rom_b16("7.4b", 0x00001, 0x8000, 0xA74C_DCEA),
    rom_b16("4.6d", 0x10000, 0x8000, 0x0C6B_0772),
    rom_b16("6.6b", 0x10001, 0x8000, 0xEDBA_AD3F),
];

static AMATELAS_MAIN: &[RomEntry] = &[
    rom_b16("a11.4d", 0x00000, 0x8000, 0x3D22_6D0B),
    rom_b16("a9.4b", 0x00001, 0x8000, 0xE2A0_D21D),
    rom_b16("a12.6d", 0x10000, 0x8000, 0xE660_7C51),
    rom_b16("a10.6b", 0x10001, 0x8000, 0xDBC1_F1B4),
];

static AMAZON_AUDIO: &[RomEntry] = &[
    rom("1.15b", 0x00000, 0x4000, 0x55A8_B5E7),
    rom("2.17b", 0x04000, 0x4000, 0x427A_7CCA),
    rom("3.18b", 0x08000, 0x4000, 0xB8CC_EAF7),
];

static AMAZON_FG: &[RomEntry] = &[rom("8.16g", 0x0000, 0x2000, 0x0CEC_8644)];
static AMATELAS_FG: &[RomEntry] = &[rom("a8.16g", 0x0000, 0x2000, 0xAEBA_2102)];

static AMAZON_BG: &[RomEntry] = &[
    rom("13.15f", 0x00000, 0x8000, 0x415F_F4D9),
    rom("14.17f", 0x08000, 0x8000, 0x492B_5C48),
    rom("15.18f", 0x10000, 0x8000, 0xB1AC_0B9D),
];

static AMAZON_SPR: &[RomEntry] = &[
    rom("4.6e", 0x0000, 0x4000, 0xF77C_ED7A),
    rom("5.7e", 0x4000, 0x4000, 0x16EF_1465),
    rom("6.6g", 0x8000, 0x4000, 0x936E_C941),
    rom("7.7g", 0xC000, 0x4000, 0x66DD_718E),
];

static AMATELAS_SPR: &[RomEntry] = &[
    rom("4.6e", 0x0000, 0x4000, 0xF77C_ED7A),
    rom("a5.7e", 0x4000, 0x4000, 0x5FBF_9A16),
    rom("6.6g", 0x8000, 0x4000, 0x936E_C941),
    rom("7.7g", 0xC000, 0x4000, 0x66DD_718E),
];

static AMAZON_PROMS: &[RomEntry] = &[
    rom("clr.10f", 0x000, 0x100, 0x6440_B341),
    rom("clr.11f", 0x100, 0x100, 0x271E_947F),
    rom("clr.12f", 0x200, 0x100, 0x7D38_621B),
    rom("2g", 0x300, 0x100, 0x44CA_16B9),
];

static AMAZON_PALBANK: &[RomEntry] = &[rom("4e", 0x000, 0x100, 0x035F_2C7B)];
static AMAZON_PROT: &[RomEntry] = &[rom("16.18g", 0x0000, 0x2000, 0x1D8D_592B)];

static AMAZON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0, entries: AMAZON_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: AMAZON_AUDIO },
    RomRegionDesc { name: "fgtiles", total_size: 0x02000, fill_byte: 0, entries: AMAZON_FG },
    RomRegionDesc { name: "bgtiles", total_size: 0x20000, fill_byte: 0, entries: AMAZON_BG },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: AMAZON_SPR },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: AMAZON_PROMS },
    RomRegionDesc {
        name: "palbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: AMAZON_PALBANK,
    },
    RomRegionDesc { name: "prot_chip", total_size: 0x02000, fill_byte: 0, entries: AMAZON_PROT },
];

static AMAZONT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0, entries: AMAZONT_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: AMAZON_AUDIO },
    RomRegionDesc { name: "fgtiles", total_size: 0x02000, fill_byte: 0, entries: AMAZON_FG },
    RomRegionDesc { name: "bgtiles", total_size: 0x20000, fill_byte: 0, entries: AMAZON_BG },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: AMAZON_SPR },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: AMAZON_PROMS },
    RomRegionDesc {
        name: "palbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: AMAZON_PALBANK,
    },
    RomRegionDesc { name: "prot_chip", total_size: 0x02000, fill_byte: 0, entries: AMAZON_PROT },
];

static AMATELAS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0, entries: AMATELAS_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: AMAZON_AUDIO },
    RomRegionDesc { name: "fgtiles", total_size: 0x02000, fill_byte: 0, entries: AMATELAS_FG },
    RomRegionDesc { name: "bgtiles", total_size: 0x20000, fill_byte: 0, entries: AMAZON_BG },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: AMATELAS_SPR },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: AMAZON_PROMS },
    RomRegionDesc {
        name: "palbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: AMAZON_PALBANK,
    },
    RomRegionDesc { name: "prot_chip", total_size: 0x02000, fill_byte: 0, entries: AMAZON_PROT },
];

// ---------------------------------------------------------------------------
// Kid no Hore Hore Daisakusen (`horekid`, `horekidb`, `horekidb2`, `boobhack`)
// ---------------------------------------------------------------------------

static HOREKID_MAIN: &[RomEntry] = &[
    rom_b16("horekid.03", 0x00000, 0x8000, 0x90EC_840F),
    rom_b16("horekid.01", 0x00001, 0x8000, 0xA282_FAF8),
    rom_b16("horekid.04", 0x10000, 0x8000, 0x375C_0C50),
    rom_b16("horekid.02", 0x10001, 0x8000, 0xEE7D_52BB),
];

static HOREKIDB_MAIN: &[RomEntry] = &[
    rom_b16("knhhd5", 0x00000, 0x8000, 0x7866_19C7),
    rom_b16("knhhd7", 0x00001, 0x8000, 0x3BBB_475B),
    rom_b16("horekid.04", 0x10000, 0x8000, 0x375C_0C50),
    rom_b16("horekid.02", 0x10001, 0x8000, 0xEE7D_52BB),
];

static HOREKIDB2_MAIN: &[RomEntry] = &[
    rom_b16("5.bin", 0x00000, 0x8000, 0x2DF0_E086),
    rom_b16("1.bin", 0x00001, 0x8000, 0xAF9C_DD7E),
    rom_b16("6.bin", 0x10000, 0x8000, 0x375C_0C50),
    rom_b16("2.bin", 0x10001, 0x8000, 0xEE7D_52BB),
];

static BOOBHACK_MAIN: &[RomEntry] = &[
    rom_b16("1-c.bin", 0x00000, 0x8000, 0x7866_19C7),
    rom_b16("1-b.bin", 0x00001, 0x8000, 0x3BBB_475B),
    rom_b16("1-d.bin", 0x10000, 0x8000, 0x375C_0C50),
    rom_b16("1-a.bin", 0x10001, 0x8000, 0xEE7D_52BB),
];

static HOREKID_AUDIO: &[RomEntry] = &[
    rom("horekid.09", 0x0000, 0x4000, 0x49CD_3B81),
    rom("horekid.10", 0x4000, 0x4000, 0xC1EA_A938),
    rom("horekid.11", 0x8000, 0x4000, 0x0A2B_C702),
];

// `horekidb2` audio ROMs are 32 KiB each (0xFF in first half, Z80 code in second half).
static HOREKIDB2_AUDIO: &[RomEntry] = &[
    rom("11b.bin", 0x00000, 0x8000, 0x3B85_E6EF),
    rom("12b.bin", 0x08000, 0x8000, 0xB3A2_7456),
    rom("13b.bin", 0x10000, 0x8000, 0x7863_1A6C),
];

static BOOBHACK_AUDIO: &[RomEntry] = &[
    rom("1-i.bin", 0x0000, 0x4000, 0x49CD_3B81),
    rom("1-j.bin", 0x4000, 0x4000, 0xC1EA_A938),
    rom("1-k.bin", 0x8000, 0x4000, 0x0A2B_C702),
];

static HOREKID_FG: &[RomEntry] = &[rom("horekid.16", 0x0000, 0x2000, 0x104B_77CC)];
static BOOBHACK_FG: &[RomEntry] = &[rom("1-p.bin", 0x0000, 0x2000, 0x104B_77CC)];

static HOREKID_BG: &[RomEntry] = &[
    rom("horekid.05", 0x00000, 0x8000, 0xDA25_AE10),
    rom("horekid.06", 0x08000, 0x8000, 0x616E_4321),
    rom("horekid.07", 0x10000, 0x8000, 0x8C7D_2BE2),
    rom("horekid.08", 0x18000, 0x8000, 0xA006_6B02),
];

static HOREKIDB2_BG: &[RomEntry] = &[
    rom("9.bin", 0x00000, 0x8000, 0xDA25_AE10),
    rom("10.bin", 0x08000, 0x8000, 0x616E_4321),
    rom("11.bin", 0x10000, 0x8000, 0x8C7D_2BE2),
    rom("12.bin", 0x18000, 0x8000, 0xA006_6B02),
];

static BOOBHACK_BG: &[RomEntry] = &[
    rom("1-e.bin", 0x00000, 0x8000, 0xDA25_AE10),
    rom("1-f.bin", 0x08000, 0x8000, 0x616E_4321),
    rom("1-g.bin", 0x10000, 0x8000, 0x8C7D_2BE2),
    rom("1-h.bin", 0x18000, 0x8000, 0xA006_6B02),
];

static HOREKID_SPR: &[RomEntry] = &[
    rom("horekid.12", 0x00000, 0x8000, 0xA3CA_A07A),
    rom("horekid.13", 0x08000, 0x8000, 0x0E48_FF8E),
    rom("horekid.14", 0x10000, 0x8000, 0xE300_747A),
    rom("horekid.15", 0x18000, 0x8000, 0x5110_5741),
];

static HOREKIDB2_SPR: &[RomEntry] = &[
    rom("14b.bin", 0x00000, 0x8000, 0xA3CA_A07A),
    rom("15b.bin", 0x08000, 0x8000, 0x0E48_FF8E),
    rom("16b.bin", 0x10000, 0x8000, 0xE300_747A),
    rom("17b.bin", 0x18000, 0x8000, 0x5110_5741),
];

static BOOBHACK_SPR: &[RomEntry] = &[
    rom("1-l.bin", 0x00000, 0x8000, 0xA3CA_A07A),
    rom("1-m.bin", 0x08000, 0x8000, 0x15B6_CBDF),
    rom("1-n.bin", 0x10000, 0x8000, 0xE300_747A),
    rom("1-o.bin", 0x18000, 0x8000, 0xCDDC_6A6C),
];

static HOREKID_PROMS: &[RomEntry] = &[
    rom("kid_prom.10f", 0x000, 0x100, 0xCA13_CE23),
    rom("kid_prom.11f", 0x100, 0x100, 0xFB44_285A),
    rom("kid_prom.12f", 0x200, 0x100, 0x40D4_1237),
    rom("kid_prom.2g", 0x300, 0x100, 0x4B9B_E0ED),
];

static HOREKID_PALBANK: &[RomEntry] = &[rom("kid_prom.4e", 0x000, 0x100, 0xE4FB_54EE)];
static BOOBHACK_PALBANK: &[RomEntry] =
    &[rom_opt("kid_prom.4e", 0x000, 0x100, 0xE4FB_54EE, RomFlags::BAD_DUMP)];
static HOREKID_PROT: &[RomEntry] = &[rom("horekid.17", 0x0000, 0x2000, 0x1D8D_592B)];

static HOREKID_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0, entries: HOREKID_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: HOREKID_AUDIO },
    RomRegionDesc { name: "fgtiles", total_size: 0x02000, fill_byte: 0, entries: HOREKID_FG },
    RomRegionDesc { name: "bgtiles", total_size: 0x20000, fill_byte: 0, entries: HOREKID_BG },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0, entries: HOREKID_SPR },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: HOREKID_PROMS },
    RomRegionDesc {
        name: "palbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: HOREKID_PALBANK,
    },
    RomRegionDesc { name: "prot_chip", total_size: 0x02000, fill_byte: 0, entries: HOREKID_PROT },
];

static HOREKIDB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0, entries: HOREKIDB_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: HOREKID_AUDIO },
    RomRegionDesc { name: "fgtiles", total_size: 0x02000, fill_byte: 0, entries: HOREKID_FG },
    RomRegionDesc { name: "bgtiles", total_size: 0x20000, fill_byte: 0, entries: HOREKID_BG },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0, entries: HOREKID_SPR },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: HOREKID_PROMS },
    RomRegionDesc {
        name: "palbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: HOREKID_PALBANK,
    },
    RomRegionDesc { name: "prot_chip", total_size: 0x02000, fill_byte: 0, entries: HOREKID_PROT },
];

static HOREKIDB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0, entries: HOREKIDB2_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x18000, fill_byte: 0, entries: HOREKIDB2_AUDIO },
    RomRegionDesc { name: "fgtiles", total_size: 0x02000, fill_byte: 0, entries: HOREKID_FG },
    RomRegionDesc { name: "bgtiles", total_size: 0x20000, fill_byte: 0, entries: HOREKIDB2_BG },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0, entries: HOREKIDB2_SPR },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: HOREKID_PROMS },
    RomRegionDesc {
        name: "palbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: HOREKID_PALBANK,
    },
];

static BOOBHACK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0, entries: BOOBHACK_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: BOOBHACK_AUDIO },
    RomRegionDesc { name: "fgtiles", total_size: 0x02000, fill_byte: 0, entries: BOOBHACK_FG },
    RomRegionDesc { name: "bgtiles", total_size: 0x20000, fill_byte: 0, entries: BOOBHACK_BG },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0, entries: BOOBHACK_SPR },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: HOREKID_PROMS },
    RomRegionDesc {
        name: "palbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: BOOBHACK_PALBANK,
    },
];

// ---------------------------------------------------------------------------
// Set descriptors (3 parents + 8 clones = 11 sets)
// ---------------------------------------------------------------------------

static TERRACRE_DESC: RomSetDesc = RomSetDesc {
    shortname: "terracre",
    parent: None,
    bios: None,
    description: "Terra Cresta (YM3526 set 1)",
    year: "1985",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: TERRACRE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TERRACRE_REGIONS,
};

static TERRACREO_DESC: RomSetDesc = RomSetDesc {
    shortname: "terracreo",
    parent: Some("terracre"),
    bios: None,
    description: "Terra Cresta (YM3526 set 2)",
    year: "1985",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: TERRACRE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TERRACREO_REGIONS,
};

static TERRACREA_DESC: RomSetDesc = RomSetDesc {
    shortname: "terracrea",
    parent: Some("terracre"),
    bios: None,
    description: "Terra Cresta (YM3526 set 3)",
    year: "1985",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: TERRACRE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TERRACREA_REGIONS,
};

static TERRACREN_DESC: RomSetDesc = RomSetDesc {
    shortname: "terracren",
    parent: Some("terracre"),
    bios: None,
    description: "Terra Cresta (YM2203)",
    year: "1985",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: TERRACRE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TERRACREN_REGIONS,
};

static AMAZON_DESC: RomSetDesc = RomSetDesc {
    shortname: "amazon",
    parent: None,
    bios: None,
    description: "Soldier Girl Amazon",
    year: "1986",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: TERRACRE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMAZON_REGIONS,
};

static AMAZONT_DESC: RomSetDesc = RomSetDesc {
    shortname: "amazont",
    parent: Some("amazon"),
    bios: None,
    description: "Soldier Girl Amazon (Tecfri license)",
    year: "1986",
    manufacturer: "Nichibutsu (Tecfri license)",
    driver_id: DRIVER_ID,
    screen: TERRACRE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMAZONT_REGIONS,
};

static AMATELAS_DESC: RomSetDesc = RomSetDesc {
    shortname: "amatelas",
    parent: Some("amazon"),
    bios: None,
    description: "Sei Senshi Amatelass",
    year: "1986",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: TERRACRE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AMATELAS_REGIONS,
};

static HOREKID_DESC: RomSetDesc = RomSetDesc {
    shortname: "horekid",
    parent: None,
    bios: None,
    description: "Kid no Hore Hore Daisakusen",
    year: "1987",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: TERRACRE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HOREKID_REGIONS,
};

static HOREKIDB_DESC: RomSetDesc = RomSetDesc {
    shortname: "horekidb",
    parent: Some("horekid"),
    bios: None,
    description: "Kid no Hore Hore Daisakusen (bootleg set 1)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: TERRACRE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HOREKIDB_REGIONS,
};

static HOREKIDB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "horekidb2",
    parent: Some("horekid"),
    bios: None,
    description: "Kid no Hore Hore Daisakusen (bootleg set 2)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: TERRACRE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HOREKIDB2_REGIONS,
};

static BOOBHACK_DESC: RomSetDesc = RomSetDesc {
    shortname: "boobhack",
    parent: Some("horekid"),
    bios: None,
    description: "Booby Kids (Italian manufactured graphic hack / bootleg of Kid no Hore Hore Daisakusen (bootleg))",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: TERRACRE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BOOBHACK_REGIONS,
};

/// All static ROM set manifests for the `terracre` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &TERRACRE_DESC,
    &TERRACREO_DESC,
    &TERRACREA_DESC,
    &TERRACREN_DESC,
    &AMAZON_DESC,
    &AMAZONT_DESC,
    &AMATELAS_DESC,
    &HOREKID_DESC,
    &HOREKIDB_DESC,
    &HOREKIDB2_DESC,
    &BOOBHACK_DESC,
];
