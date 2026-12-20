//! The sets of Sega's G80 with the raster boards, from MAME 0.289's `src/mame/sega/segag80r.cpp`
//! (`BSD-3-Clause`).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use crate::vector::sets::{region, rom, unread};

/// 256 pixels by 224, of 328 by 262 clocks of the video crystal's third.
const SCREEN: ScreenSpec = ScreenSpec {
    width: 256,
    height: 224,
    refresh_hz: 15_468_480.0 / 3.0 / (328.0 * 262.0),
    orientation: Orientation::Rotate270,
};

static ASTROB_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            rom("829b.cpu-u25", 0x800, 0x14AE_953C, 0x0),
            rom("907a.prom-u1", 0x800, 0xA9AA_AF38, 0x800),
            rom("908a.prom-u2", 0x800, 0x897F_2B87, 0x1000),
            rom("909a.prom-u3", 0x800, 0x55A3_39E6, 0x1800),
            rom("910a.prom-u4", 0x800, 0x7972_B60A, 0x2000),
            rom("911a.prom-u5", 0x800, 0xAF87_520F, 0x2800),
            rom("912a.prom-u6", 0x800, 0xB656_F929, 0x3000),
            rom("913a.prom-u7", 0x800, 0x3210_74B3, 0x3800),
            rom("914a.prom-u8", 0x800, 0x90D2_493E, 0x4000),
            rom("915a.prom-u9", 0x800, 0xAAF8_28D1, 0x4800),
            rom("916a.prom-u10", 0x800, 0x56D9_2AB9, 0x5000),
            rom("917a.prom-u11", 0x800, 0x9DCD_AF2D, 0x5800),
            rom("918a.prom-u12", 0x800, 0xC9D0_9655, 0x6000),
            rom("919a.prom-u13", 0x800, 0x448B_D318, 0x6800),
            rom("920a.prom-u14", 0x800, 0x3524_A383, 0x7000),
            rom("921a.prom-u15", 0x800, 0x98C1_4834, 0x7800),
            rom("922a.prom-u16", 0x800, 0x4311_513C, 0x8000),
            rom("923a.prom-u17", 0x800, 0x50F0_462C, 0x8800),
            rom("924a.prom-u18", 0x800, 0x120A_39C7, 0x9000),
            rom("925a.prom-u19", 0x800, 0x790A_7F4E, 0x9800),
        ],
    ),
    region("speech:cpu", 0x800, &[rom("808b.speech-u7", 0x800, 0x5988_C767, 0x0)]),
    region("speech:proms", 0x20, &[unread("pr84.speech-u30", 0x20, 0xADCB_81D0, 0x0)]),
    region(
        "speech:data",
        0x4000,
        &[
            rom("809a.speech-u6", 0x800, 0x893F_228D, 0x0),
            rom("810.speech-u5", 0x800, 0xFF01_63C5, 0x800),
            rom("811.speech-u4", 0x800, 0x219F_3978, 0x1000),
            rom("812a.speech-u3", 0x800, 0x410A_D0D2, 0x1800),
        ],
    ),
    region(
        "proms",
        0x420,
        &[
            unread("316-0806.video1-u52", 0x20, 0x3581_28B6, 0x0),
            unread("316-0764.cpu-u15", 0x20, 0xC609_B79E, 0x400),
        ],
    ),
];

static SEGA005_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            rom("1346b.cpu-u25", 0x800, 0x8E68_533E, 0x0),
            rom("5092.prom-u1", 0x800, 0x29E1_0A81, 0x800),
            rom("5093.prom-u2", 0x800, 0xE1ED_C3DF, 0x1000),
            rom("5094.prom-u3", 0x800, 0x9957_73BB, 0x1800),
            rom("5095.prom-u4", 0x800, 0xF887_F575, 0x2000),
            rom("5096.prom-u5", 0x800, 0x5545_241E, 0x2800),
            rom("5097.prom-u6", 0x800, 0x428E_DB54, 0x3000),
            rom("5098.prom-u7", 0x800, 0x5BCB_9D63, 0x3800),
            rom("5099.prom-u8", 0x800, 0x0EA2_4BA3, 0x4000),
            rom("5100.prom-u9", 0x800, 0xA79A_F131, 0x4800),
            rom("5101.prom-u10", 0x800, 0x8A1C_DAE0, 0x5000),
            rom("5102.prom-u11", 0x800, 0x7082_6A15, 0x5800),
            rom("5103.prom-u12", 0x800, 0x7F80_C5B0, 0x6000),
            rom("5104.prom-u13", 0x800, 0x0140_930E, 0x6800),
            rom("5105.prom-u14", 0x800, 0x1780_7A05, 0x7000),
            rom("5106.prom-u15", 0x800, 0xC7CD_FA9D, 0x7800),
            rom("5107.prom-u16", 0x800, 0x95F8_A2E6, 0x8000),
            rom("5108.prom-u17", 0x800, 0xD371_CACD, 0x8800),
            rom("5109.prom-u18", 0x800, 0x48A2_0617, 0x9000),
            rom("5110.prom-u19", 0x800, 0x7D26_111A, 0x9800),
            rom("5111.prom-u20", 0x800, 0xA888_E175, 0xA000),
        ],
    ),
    region("005", 0x800, &[rom("epr-1286.sound-16", 0x800, 0xFBE0_D501, 0x0)]),
    region("proms", 0x20, &[rom("6331.sound-u8", 0x20, 0x1D29_8CB0, 0x0)]),
];

static SPACEOD_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            rom("so-959.cpu-25", 0x800, 0xBBAE_3CD1, 0x0),
            rom("spod941b.prom-u1", 0x800, 0xB396_C097, 0x800),
            rom("spod942a.prom-u2", 0x800, 0xE445_1554, 0x1000),
            rom("spod943a.prom-u3", 0x800, 0x0D87_A8F3, 0x1800),
            rom("spod944a.prom-u4", 0x800, 0x9C79_F505, 0x2000),
            rom("spod945a.prom-u5", 0x800, 0x3756_81E4, 0x2800),
            rom("spod946a.prom-u6", 0x800, 0x4A27_FF64, 0x3000),
            rom("spod947a.prom-u7", 0x800, 0x6170_DE1C, 0x3800),
            rom("spod948a.prom-u8", 0x800, 0x44FB_BC87, 0x4000),
            rom("spod949a.prom-u9", 0x800, 0xB270_5596, 0x4800),
            rom("so-950.prom-u10", 0x800, 0x70A7_A3B4, 0x5000),
            rom("spod951a.prom-u11", 0x800, 0x2BB7_B5A3, 0x5800),
            rom("so-952.prom-u12", 0x800, 0x5BF1_9A12, 0x6000),
            rom("so-953.prom-u13", 0x800, 0x8066_AC83, 0x6800),
            rom("so-954.prom-u14", 0x800, 0x44ED_6A0D, 0x7000),
            rom("spod955a.prom-u15", 0x800, 0x254C_A0FA, 0x7800),
            rom("so-956.prom-u16", 0x800, 0x97DE_45A9, 0x8000),
            rom("spod957a.prom-u17", 0x800, 0x1E31_D118, 0x8800),
            rom("spod958a.prom-u18", 0x800, 0xAA07_E8E7, 0x9000),
        ],
    ),
    region(
        "gfx1",
        0x6000,
        &[
            rom("epr-18.bg-u10", 0x1000, 0x24A8_1C04, 0x0),
            rom("epr-17.bg-u9", 0x1000, 0x6C74_90C0, 0x1000),
            rom("epr-16.bg-u8", 0x1000, 0xACDF_203E, 0x2000),
            rom("epr-15.bg-u7", 0x1000, 0xAE0E_5D71, 0x3000),
            rom("epr-14.bg-u6", 0x1000, 0xD2EB_D915, 0x4000),
            rom("epr-13.bg-u5", 0x1000, 0x74BD_7F9A, 0x5000),
        ],
    ),
    region(
        "gfx2",
        0x4000,
        &[
            rom("epr-09.bg-u1", 0x1000, 0xA87B_FC0A, 0x0),
            rom("epr-10.bg-u2", 0x1000, 0x8CE8_8100, 0x1000),
            rom("epr-11.bg-u3", 0x1000, 0x1BDB_DAB5, 0x2000),
            rom("epr-12.bg-u4", 0x1000, 0x629A_4A1F, 0x3000),
        ],
    ),
];

static MONSTERB_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            rom("1778.cpu-u25", 0x800, 0x1976_1BE3, 0x0),
            rom("1779c.prom-u1", 0x800, 0x5B67_DC4C, 0x800),
            rom("1780b.prom-u2", 0x800, 0xFAC5_AAC6, 0x1000),
            rom("1781b.prom-u3", 0x800, 0x3B10_4103, 0x1800),
            rom("1782b.prom-u4", 0x800, 0xC152_3553, 0x2000),
            rom("1783b.prom-u5", 0x800, 0xE0EA_08C5, 0x2800),
            rom("1784b.prom-u6", 0x800, 0x4897_6D11, 0x3000),
            rom("1785b.prom-u7", 0x800, 0x297D_33AE, 0x3800),
            rom("1786b.prom-u8", 0x800, 0xEF94_C8F4, 0x4000),
            rom("1787b.prom-u9", 0x800, 0x1B62_994E, 0x4800),
            rom("1788b.prom-u10", 0x800, 0xA2E3_2D91, 0x5000),
            rom("1789b.prom-u11", 0x800, 0x08A1_72DC, 0x5800),
            rom("1790b.prom-u12", 0x800, 0x4E32_0F9D, 0x6000),
            rom("1791b.prom-u13", 0x800, 0x3B4C_BA31, 0x6800),
            rom("1792b.prom-u14", 0x800, 0x7707_B9F8, 0x7000),
            rom("1793b.prom-u15", 0x800, 0xA5D0_5155, 0x7800),
            rom("1794b.prom-u16", 0x800, 0xE481_3DA9, 0x8000),
            rom("1795b.prom-u17", 0x800, 0x4CD6_ED88, 0x8800),
            rom("1796b.prom-u18", 0x800, 0x9F14_1A42, 0x9000),
            rom("1797b.prom-u19", 0x800, 0xEC14_AD16, 0x9800),
            rom("1798b.prom-u20", 0x800, 0x8674_3A4F, 0xA000),
            rom("1799b.prom-u21", 0x800, 0x4119_8A83, 0xA800),
            rom("1800b.prom-u22", 0x800, 0x6A06_2A04, 0xB000),
            rom("1801b.prom-u23", 0x800, 0xF384_88FE, 0xB800),
        ],
    ),
    region("soundbrd:audiocpu", 0x400, &[rom("7751.bin", 0x400, 0x6A95_34FC, 0x0)]),
    region(
        "gfx1",
        0x10000,
        &[
            rom("1516.bg-u13", 0x2000, 0xE93A_2281, 0x0),
            rom("1517.bg-u8", 0x2000, 0x1E58_9101, 0x2000),
        ],
    ),
    region("gfx2", 0x2000, &[rom("1518a.bg-u22", 0x2000, 0x2D59_32FE, 0x0)]),
    region(
        "soundbrd:upd7751",
        0x2000,
        &[
            rom("1543snd.bin", 0x1000, 0xB525_CE8F, 0x0),
            rom("1544snd.bin", 0x1000, 0x56C7_9FB0, 0x1000),
        ],
    ),
    region("prom", 0x20, &[rom("pr1512.u31", 0x20, 0x414E_BE9B, 0x0)]),
];

static PIGNEWT_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            rom("cpu.u25", 0x800, 0xECCC_814D, 0x0),
            rom("1888c.prom-u1", 0x800, 0xFD18_ED09, 0x800),
            rom("1889c.prom-u2", 0x800, 0xF633_F5FF, 0x1000),
            rom("1890c.prom-u3", 0x800, 0x2200_9D7F, 0x1800),
            rom("1891c.prom-u4", 0x800, 0x1540_A7D6, 0x2000),
            rom("1892c.prom-u5", 0x800, 0x9603_85D0, 0x2800),
            rom("1893c.prom-u6", 0x800, 0x58C5_C461, 0x3000),
            rom("1894c.prom-u7", 0x800, 0x5817_A59D, 0x3800),
            rom("1895c.prom-u8", 0x800, 0x812F_67D7, 0x4000),
            rom("1896c.prom-u9", 0x800, 0xCC0E_CDD0, 0x4800),
            rom("1897c.prom-u10", 0x800, 0x7820_E93B, 0x5000),
            rom("1898c.prom-u11", 0x800, 0xE9A1_0DED, 0x5800),
            rom("1899c.prom-u12", 0x800, 0xD7DD_F02B, 0x6000),
            rom("1900c.prom-u13", 0x800, 0x8DEF_F4E5, 0x6800),
            rom("1901c.prom-u14", 0x800, 0x4605_1305, 0x7000),
            rom("1902c.prom-u15", 0x800, 0xCB93_7E19, 0x7800),
            rom("1903c.prom-u16", 0x800, 0x5323_9F12, 0x8000),
            rom("1913c.prom-u17", 0x800, 0x4652_CB0C, 0x8800),
            rom("1914c.prom-u18", 0x800, 0xCB75_8697, 0x9000),
            rom("1915c.prom-u19", 0x800, 0x9F3B_AD66, 0x9800),
            rom("1916c.prom-u20", 0x800, 0x5BB6_F61E, 0xA000),
            rom("1917c.prom-u21", 0x800, 0x725E_2C87, 0xA800),
        ],
    ),
    region(
        "gfx1",
        0x10000,
        &[rom("1904c.bg", 0x2000, 0xE9DE_2C8B, 0x0), rom("1905c.bg", 0x2000, 0xAF7C_FE0B, 0x2000)],
    ),
    region(
        "gfx2",
        0x4000,
        &[
            rom("1906c.bg", 0x1000, 0xC79D_33CE, 0x0),
            rom("1907c.bg", 0x1000, 0xBC83_9D3C, 0x1000),
            rom("1908c.bg", 0x1000, 0x92CB_14DA, 0x2000),
        ],
    ),
];

static SINDBADM_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            rom("epr-5393.4d", 0x2000, 0x51F2_E51E, 0x0),
            rom("epr-5394.4e", 0x2000, 0xD39C_E2EE, 0x2000),
            rom("epr-5395.4h", 0x2000, 0xB1D1_5C82, 0x4000),
            rom("epr-5396.4j", 0x2000, 0xEA9D_40BF, 0x6000),
            rom("epr-5397.4l", 0x2000, 0x595D_16DC, 0x8000),
            rom("epr-5398.4m", 0x2000, 0xE57F_F63C, 0xA000),
        ],
    ),
    region("audiocpu", 0x2000, &[rom("epr-5400.4a", 0x2000, 0x5114_F18E, 0x0)]),
    region(
        "gfx1",
        0x4000,
        &[
            rom("epr-5428.9m", 0x2000, 0xF604_4A1E, 0x0),
            rom("epr-5429.9p", 0x2000, 0xB23E_CA10, 0x2000),
        ],
    ),
    region(
        "gfx2",
        0x8000,
        &[
            rom("epr-5424.9e", 0x2000, 0x4BFC_2E95, 0x0),
            rom("epr-5425.9h", 0x2000, 0xB654_841A, 0x2000),
            rom("epr-5426.9j", 0x2000, 0x9DE0_DA28, 0x4000),
            rom("epr-5427.9l", 0x2000, 0xA94F_4D41, 0x6000),
        ],
    ),
];

/// `astrob`.
pub static ASTROB: RomSetDesc = RomSetDesc {
    shortname: "astrob",
    parent: None,
    bios: None,
    description: "Astro Blaster (version 3)",
    year: "1981",
    manufacturer: "Sega",
    driver_id: super::raster::DRIVER_ID,
    screen: SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ASTROB_REGIONS,
};

/// `005`.
pub static SEGA005: RomSetDesc = RomSetDesc {
    shortname: "005",
    parent: None,
    bios: None,
    description: "005",
    year: "1981",
    manufacturer: "Sega",
    driver_id: super::raster::DRIVER_ID,
    screen: SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SEGA005_REGIONS,
};

/// `spaceod`.
pub static SPACEOD: RomSetDesc = RomSetDesc {
    shortname: "spaceod",
    parent: None,
    bios: None,
    description: "Space Odyssey (version 2)",
    year: "1981",
    manufacturer: "Sega",
    driver_id: super::raster::DRIVER_ID,
    screen: SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPACEOD_REGIONS,
};

/// `monsterb`.
pub static MONSTERB: RomSetDesc = RomSetDesc {
    shortname: "monsterb",
    parent: None,
    bios: None,
    description: "Monster Bash",
    year: "1982",
    manufacturer: "Sega",
    driver_id: super::raster::DRIVER_ID,
    screen: SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MONSTERB_REGIONS,
};

/// `pignewt`.
pub static PIGNEWT: RomSetDesc = RomSetDesc {
    shortname: "pignewt",
    parent: None,
    bios: None,
    description: "Pig Newton (version C)",
    year: "1983",
    manufacturer: "Sega",
    driver_id: super::raster::DRIVER_ID,
    screen: SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PIGNEWT_REGIONS,
};

/// `sindbadm`.
pub static SINDBADM: RomSetDesc = RomSetDesc {
    shortname: "sindbadm",
    parent: None,
    bios: None,
    description: "Sindbad Mystery",
    year: "1983",
    manufacturer: "Sega",
    driver_id: super::raster::DRIVER_ID,
    screen: SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SINDBADM_REGIONS,
};

/// Every set.
pub static SETS: &[&RomSetDesc] = &[&ASTROB, &SEGA005, &SPACEOD, &MONSTERB, &PIGNEWT, &SINDBADM];
