//! The sets of Sega's G80 with the XY boards, from MAME 0.289's `src/mame/sega/segag80v.cpp`
//! (`BSD-3-Clause`).

use cab_rom::{RomRegionDesc, RomSetDesc};

use crate::vector::sets::{region, rom, tall, unread, wide};

static ELIM2_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            rom("969.cpu-u25", 0x800, 0x4112_07F2, 0x0),
            rom("1333.prom-u1", 0x800, 0xFD2A_2916, 0x800),
            rom("1334.prom-u2", 0x800, 0x79EB_5548, 0x1000),
            rom("1335.prom-u3", 0x800, 0x3944_972E, 0x1800),
            rom("1336.prom-u4", 0x800, 0x852F_7B4D, 0x2000),
            rom("1337.prom-u5", 0x800, 0xCF93_2B08, 0x2800),
            rom("1338.prom-u6", 0x800, 0x99A3_F3C9, 0x3000),
            rom("1339.prom-u7", 0x800, 0xD35F_0FA3, 0x3800),
            rom("1340.prom-u8", 0x800, 0x8FD4_DA21, 0x4000),
            rom("1341.prom-u9", 0x800, 0x629C_9A28, 0x4800),
            rom("1342.prom-u10", 0x800, 0x643D_F651, 0x5000),
            rom("1343.prom-u11", 0x800, 0xD29D_70D2, 0x5800),
            rom("1344.prom-u12", 0x800, 0xC5E1_53A3, 0x6000),
            rom("1345.prom-u13", 0x800, 0x4059_7A92, 0x6800),
        ],
    ),
    region(
        "proms",
        0x420,
        &[
            rom("s-c.xyt-u39", 0x400, 0x5648_4D19, 0x0),
            unread("pr-82.cpu-u15", 0x20, 0xC609_B79E, 0x400),
        ],
    ),
];

static ELIM4_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            rom("1390.cpu-u25", 0x800, 0x9701_0C3E, 0x0),
            rom("1347.prom-u1", 0x800, 0x657D_7320, 0x800),
            rom("1348.prom-u2", 0x800, 0xB15F_E578, 0x1000),
            rom("1349.prom-u3", 0x800, 0x0702_B586, 0x1800),
            rom("1350.prom-u4", 0x800, 0x4168_DD3B, 0x2000),
            rom("1351.prom-u5", 0x800, 0xC950_F24C, 0x2800),
            rom("1352.prom-u6", 0x800, 0xDC8C_91CC, 0x3000),
            rom("1353.prom-u7", 0x800, 0x11ED_A631, 0x3800),
            rom("1354.prom-u8", 0x800, 0xB9DD_6E7A, 0x4000),
            rom("1355.prom-u9", 0x800, 0xC92C_7237, 0x4800),
            rom("1356.prom-u10", 0x800, 0x889B_98E3, 0x5000),
            rom("1357.prom-u11", 0x800, 0xD792_48A5, 0x5800),
            rom("1358.prom-u12", 0x800, 0xC5DA_BC77, 0x6000),
            rom("1359.prom-u13", 0x800, 0x24C8_E5D8, 0x6800),
            rom("1360.prom-u14", 0x800, 0x96D4_8238, 0x7000),
        ],
    ),
    region(
        "proms",
        0x420,
        &[
            rom("s-c.xyt-u39", 0x400, 0x5648_4D19, 0x0),
            unread("pr-82.cpu-u15", 0x20, 0xC609_B79E, 0x400),
        ],
    ),
];

static SPACFURY_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            rom("969c.cpu-u25", 0x800, 0x4112_07F2, 0x0),
            rom("960c.prom-u1", 0x800, 0xD071_AB7E, 0x800),
            rom("961c.prom-u2", 0x800, 0xAEBC_7B97, 0x1000),
            rom("962c.prom-u3", 0x800, 0xDBBB_A35E, 0x1800),
            rom("963c.prom-u4", 0x800, 0xD9E9_EADC, 0x2000),
            rom("964c.prom-u5", 0x800, 0x7ED9_47B6, 0x2800),
            rom("965c.prom-u6", 0x800, 0xD244_3A22, 0x3000),
            rom("966c.prom-u7", 0x800, 0x1985_CCFC, 0x3800),
            rom("967c.prom-u8", 0x800, 0x330F_0751, 0x4000),
            rom("968c.prom-u9", 0x800, 0x8366_EADB, 0x4800),
        ],
    ),
    region("speech:cpu", 0x800, &[rom("808c.speech-u7", 0x800, 0xB779_884B, 0x0)]),
    region("speech:proms", 0x20, &[unread("6331.speech-u30", 0x20, 0xADCB_81D0, 0x0)]),
    region(
        "speech:data",
        0x4000,
        &[
            rom("970c.speech-u6", 0x1000, 0x979D_8535, 0x0),
            rom("971c.speech-u5", 0x1000, 0x022D_BD32, 0x1000),
            rom("972c.speech-u4", 0x1000, 0xFAD9_346D, 0x2000),
        ],
    ),
    region(
        "proms",
        0x420,
        &[
            rom("s-c.xyt-u39", 0x400, 0x5648_4D19, 0x0),
            unread("pr-82.cpu-u15", 0x20, 0xC609_B79E, 0x400),
        ],
    ),
];

static ZEKTOR_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            rom("1611.cpu-u25", 0x800, 0x6245_AA23, 0x0),
            rom("1586.prom-u1", 0x800, 0xEFEB_4FB5, 0x800),
            rom("1587.prom-u2", 0x800, 0xDAA6_C25C, 0x1000),
            rom("1588.prom-u3", 0x800, 0x62B6_7DDE, 0x1800),
            rom("1589.prom-u4", 0x800, 0xC2DB_0BA4, 0x2000),
            rom("1590.prom-u5", 0x800, 0x4D94_8414, 0x2800),
            rom("1591.prom-u6", 0x800, 0xB055_6A6C, 0x3000),
            rom("1592.prom-u7", 0x800, 0x750E_CADF, 0x3800),
            rom("1593.prom-u8", 0x800, 0x34F8_850F, 0x4000),
            rom("1594.prom-u9", 0x800, 0x52B2_2AB2, 0x4800),
            rom("1595.prom-u10", 0x800, 0xA704_D142, 0x5000),
            rom("1596.prom-u11", 0x800, 0x6975_E33D, 0x5800),
            rom("1597.prom-u12", 0x800, 0xD48A_B5C2, 0x6000),
            rom("1598.prom-u13", 0x800, 0xAB54_A94C, 0x6800),
            rom("1599.prom-u14", 0x800, 0xC9D4_F3A5, 0x7000),
            rom("1600.prom-u15", 0x800, 0x893B_7DBC, 0x7800),
            rom("1601.prom-u16", 0x800, 0x867B_DF4F, 0x8000),
            rom("1602.prom-u17", 0x800, 0xBD44_7623, 0x8800),
            rom("1603.prom-u18", 0x800, 0x9F8F_10E8, 0x9000),
            rom("1604.prom-u19", 0x800, 0xAD2F_0F6C, 0x9800),
            rom("1605.prom-u20", 0x800, 0xE27D_7144, 0xA000),
            rom("1606.prom-u21", 0x800, 0x7965_F636, 0xA800),
        ],
    ),
    region("speech:cpu", 0x800, &[rom("1607.speech-u7", 0x800, 0xB779_884B, 0x0)]),
    region("speech:proms", 0x20, &[unread("6331.speech-u30", 0x20, 0xADCB_81D0, 0x0)]),
    region(
        "speech:data",
        0x4000,
        &[
            rom("1608.speech-u6", 0x1000, 0x637E_2B13, 0x0),
            rom("1609.speech-u5", 0x1000, 0x675E_E8E5, 0x1000),
            rom("1610.speech-u4", 0x1000, 0x2915_C7BD, 0x2000),
        ],
    ),
    region(
        "proms",
        0x420,
        &[
            rom("s-c.xyt-u39", 0x400, 0x5648_4D19, 0x0),
            unread("pr-82.cpu-u15", 0x20, 0xC609_B79E, 0x400),
        ],
    ),
];

static TACSCAN_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            rom("1711a.cpu-u25", 0x800, 0x0DA1_3158, 0x0),
            rom("1670c.prom-u1", 0x800, 0x98DE_6FD5, 0x800),
            rom("1671a.prom-u2", 0x800, 0xDC40_0074, 0x1000),
            rom("1672a.prom-u3", 0x800, 0x2CAF_6F7E, 0x1800),
            rom("1673a.prom-u4", 0x800, 0x1495_CE3D, 0x2000),
            rom("1674a.prom-u5", 0x800, 0xAB7F_C5D9, 0x2800),
            rom("1675a.prom-u6", 0x800, 0xCF5E_5016, 0x3000),
            rom("1676a.prom-u7", 0x800, 0xB61A_3AB3, 0x3800),
            rom("1677a.prom-u8", 0x800, 0xBC02_73B1, 0x4000),
            rom("1678b.prom-u9", 0x800, 0x7894_DA98, 0x4800),
            rom("1679a.prom-u10", 0x800, 0xDB86_5654, 0x5000),
            rom("1680a.prom-u11", 0x800, 0x2C24_54DE, 0x5800),
            rom("1681a.prom-u12", 0x800, 0x7702_8885, 0x6000),
            rom("1682a.prom-u13", 0x800, 0xBABE_5CF1, 0x6800),
            rom("1683a.prom-u14", 0x800, 0x1B98_B618, 0x7000),
            rom("1684a.prom-u15", 0x800, 0xCB3D_ED3B, 0x7800),
            rom("1685a.prom-u16", 0x800, 0x4301_6A79, 0x8000),
            rom("1686a.prom-u17", 0x800, 0xA439_7772, 0x8800),
            rom("1687a.prom-u18", 0x800, 0x002F_3BC4, 0x9000),
            rom("1688a.prom-u19", 0x800, 0x0326_D87A, 0x9800),
            rom("1709a.prom-u20", 0x800, 0xF35E_D1EC, 0xA000),
            rom("1710a.prom-u21", 0x800, 0x6203_BE22, 0xA800),
        ],
    ),
    region(
        "proms",
        0x420,
        &[
            rom("s-c.xyt-u39", 0x400, 0x5648_4D19, 0x0),
            unread("pr-82.cpu-u15", 0x20, 0xC609_B79E, 0x400),
        ],
    ),
];

static STARTREK_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xC000,
        &[
            rom("1873.cpu-u25", 0x800, 0xBE46_F5D9, 0x0),
            rom("1848.prom-u1", 0x800, 0x65E3_BAF3, 0x800),
            rom("1849.prom-u2", 0x800, 0x8169_FD3D, 0x1000),
            rom("1850.prom-u3", 0x800, 0x78FD_68DC, 0x1800),
            rom("1851.prom-u4", 0x800, 0x3F55_AB86, 0x2000),
            rom("1852.prom-u5", 0x800, 0x2542_ECFB, 0x2800),
            rom("1853.prom-u6", 0x800, 0x75C2_526A, 0x3000),
            rom("1854.prom-u7", 0x800, 0x096D_75D0, 0x3800),
            rom("1855.prom-u8", 0x800, 0xBC7B_9A12, 0x4000),
            rom("1856.prom-u9", 0x800, 0xED9F_E2FB, 0x4800),
            rom("1857.prom-u10", 0x800, 0x2869_9D45, 0x5000),
            rom("1858.prom-u11", 0x800, 0x3A75_93CB, 0x5800),
            rom("1859.prom-u12", 0x800, 0x5B11_886B, 0x6000),
            rom("1860.prom-u13", 0x800, 0x62EB_96E6, 0x6800),
            rom("1861.prom-u14", 0x800, 0x9985_2D1D, 0x7000),
            rom("1862.prom-u15", 0x800, 0x76CE_27B2, 0x7800),
            rom("1863.prom-u16", 0x800, 0xDD92_D187, 0x8000),
            rom("1864.prom-u17", 0x800, 0xE37D_3A1E, 0x8800),
            rom("1865.prom-u18", 0x800, 0xB2EC_8125, 0x9000),
            rom("1866.prom-u19", 0x800, 0x6F18_8354, 0x9800),
            rom("1867.prom-u20", 0x800, 0xB0A3_EAE8, 0xA000),
            rom("1868.prom-u21", 0x800, 0x8B4E_2E07, 0xA800),
            rom("1869.prom-u22", 0x800, 0xE566_3070, 0xB000),
            rom("1870.prom-u23", 0x800, 0x4340_616D, 0xB800),
        ],
    ),
    region("speech:cpu", 0x800, &[rom("1607.speech-u7", 0x800, 0xB779_884B, 0x0)]),
    region("speech:proms", 0x20, &[unread("6331.speech-u30", 0x20, 0xADCB_81D0, 0x0)]),
    region(
        "speech:data",
        0x4000,
        &[
            rom("1871.speech-u6", 0x1000, 0x0371_3920, 0x0),
            rom("1872.speech-u5", 0x1000, 0xEBB5_C3A9, 0x1000),
        ],
    ),
    region(
        "proms",
        0x420,
        &[
            rom("s-c.xyt-u39", 0x400, 0x5648_4D19, 0x0),
            unread("pr-82.cpu-u15", 0x20, 0xC609_B79E, 0x400),
        ],
    ),
];

/// `elim2`.
pub static ELIM2: RomSetDesc = RomSetDesc {
    shortname: "elim2",
    parent: None,
    bios: None,
    description: "Eliminator (2 Players, set 1)",
    year: "1981",
    manufacturer: "Gremlin",
    driver_id: super::DRIVER_ID,
    screen: wide(40.0),
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ELIM2_REGIONS,
};

/// `elim4`.
pub static ELIM4: RomSetDesc = RomSetDesc {
    shortname: "elim4",
    parent: Some("elim2"),
    bios: None,
    description: "Eliminator (4 Players)",
    year: "1981",
    manufacturer: "Gremlin",
    driver_id: super::DRIVER_ID,
    screen: wide(40.0),
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ELIM4_REGIONS,
};

/// `spacfury`.
pub static SPACFURY: RomSetDesc = RomSetDesc {
    shortname: "spacfury",
    parent: None,
    bios: None,
    description: "Space Fury (revision C)",
    year: "1981",
    manufacturer: "Sega",
    driver_id: super::DRIVER_ID,
    screen: wide(40.0),
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPACFURY_REGIONS,
};

/// `zektor`.
pub static ZEKTOR: RomSetDesc = RomSetDesc {
    shortname: "zektor",
    parent: None,
    bios: None,
    description: "Zektor (revision B)",
    year: "1982",
    manufacturer: "Sega",
    driver_id: super::DRIVER_ID,
    screen: wide(40.0),
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: ZEKTOR_REGIONS,
};

/// `tacscan`.
pub static TACSCAN: RomSetDesc = RomSetDesc {
    shortname: "tacscan",
    parent: None,
    bios: None,
    description: "Tac/Scan",
    year: "1982",
    manufacturer: "Sega",
    driver_id: super::DRIVER_ID,
    screen: tall(40.0),
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: TACSCAN_REGIONS,
};

/// `startrek`.
pub static STARTREK: RomSetDesc = RomSetDesc {
    shortname: "startrek",
    parent: None,
    bios: None,
    description: "Star Trek",
    year: "1982",
    manufacturer: "Sega",
    driver_id: super::DRIVER_ID,
    screen: wide(40.0),
    players: 2,
    buttons: 4,
    uses_pointer: true,
    uses_analog: true,
    regions: STARTREK_REGIONS,
};

/// Every set.
pub static SETS: &[&RomSetDesc] = &[&ELIM2, &ELIM4, &SPACFURY, &ZEKTOR, &TACSCAN, &STARTREK];
