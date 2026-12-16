//! Complete Pre-CPS 16-bit Capcom, CPS-1 bootleg, Kensei, and extended CPS-1 ROM set manifests.
//!
//! Extracted from audited MAME `mame0289` (`tigeroad.cpp`, `lastduel.cpp`, `bionicc.cpp`,
//! `sf.cpp`, `cps1bl_5205.cpp`, `fcrash.cpp`, `cps1.cpp`, and `kenseim.cpp`, BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::rom_unpack::{ChunkMode, RegionLayout, RegionOp, SetRomLayout};

/// Tiger Road / F-1 Dream / Pushman display timing: 256x224 @ 60.0962 Hz (6 MHz / 384 / 260).
const SCREEN_TIGEROAD: ScreenSpec = ScreenSpec {
    width: 256,
    height: 224,
    refresh_hz: 60.096154,
    orientation: Orientation::Horizontal,
};

/// Bionic Commando display timing: 256x224 @ 60.0962 Hz (6 MHz / 384 / 260).
const SCREEN_BIONICC: ScreenSpec = ScreenSpec {
    width: 256,
    height: 224,
    refresh_hz: 60.096154,
    orientation: Orientation::Horizontal,
};

/// Last Duel / Mad Gear / LED Storm display timing: 384x240 Rotate270 @ 57.4444 Hz (8 MHz / 512 / 272).
const SCREEN_LASTDUEL: ScreenSpec = ScreenSpec {
    width: 384,
    height: 240,
    refresh_hz: 57.444853,
    orientation: Orientation::Rotate270,
};

/// Street Fighter 1 display timing: 384x224 @ 60.0 Hz.
const SCREEN_SF: ScreenSpec =
    ScreenSpec { width: 384, height: 224, refresh_hz: 60.0, orientation: Orientation::Horizontal };

/// CPS-1 horizontal display timing: 384x224 @ 59.6374 Hz (8 MHz / 512 / 262).
const SCREEN_CPS1_H: ScreenSpec = ScreenSpec {
    width: 384,
    height: 224,
    refresh_hz: 59.6374,
    orientation: Orientation::Horizontal,
};

/// CPS-1 vertical display timing (270-degree CCW TATE): 384x224 @ 59.6374 Hz.
const SCREEN_CPS1_V: ScreenSpec = ScreenSpec {
    width: 384,
    height: 224,
    refresh_hz: 59.6374,
    orientation: Orientation::Rotate270,
};

static E0: &[RomEntry] = &[
    RomEntry {
        name: "tre_02.6j",
        size: 0x20000,
        crc32: 0xC394ADD0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tre_04.6k",
        size: 0x20000,
        crc32: 0x73BFBF4A,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E1: &[RomEntry] = &[RomEntry {
    name: "tru_05.12k",
    size: 0x8000,
    crc32: 0xF9A7C9BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E2: &[RomEntry] = &[RomEntry {
    name: "tr_01.10d",
    size: 0x8000,
    crc32: 0x74A9F08C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E3: &[RomEntry] = &[
    RomEntry {
        name: "tr-01a.3f",
        size: 0x20000,
        crc32: 0xA8AA2E59,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tr-04a.3h",
        size: 0x20000,
        crc32: 0x8863A63C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tr-02a.3j",
        size: 0x20000,
        crc32: 0x1A2C5F89,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tr-05.3l",
        size: 0x20000,
        crc32: 0x5BF453B3,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tr-03a.2f",
        size: 0x20000,
        crc32: 0x1E0537EA,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tr-06a.2h",
        size: 0x20000,
        crc32: 0xB636C23A,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tr-07a.2j",
        size: 0x20000,
        crc32: 0x5F907D4D,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tr_08.2l",
        size: 0x20000,
        crc32: 0xADEE35E2,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static E4: &[RomEntry] = &[
    RomEntry {
        name: "tr-09a.3b",
        size: 0x20000,
        crc32: 0x3D98AD1E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tr-10a.2b",
        size: 0x20000,
        crc32: 0x8F6F03D7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tr-11a.3d",
        size: 0x20000,
        crc32: 0xCD9152E5,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tr-12a.2d",
        size: 0x20000,
        crc32: 0x7D8A99D0,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E5: &[RomEntry] = &[RomEntry {
    name: "tr_13.7l",
    size: 0x8000,
    crc32: 0xA79BE1EB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E6: &[RomEntry] = &[RomEntry {
    name: "tr.9e",
    size: 0x100,
    crc32: 0xEC80AE36,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E7: &[RomEntry] = &[
    RomEntry {
        name: "tru_02.6j",
        size: 0x20000,
        crc32: 0x8D283A95,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tru_04.6k",
        size: 0x20000,
        crc32: 0x72E2EF20,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E8: &[RomEntry] = &[
    RomEntry {
        name: "tr_02.6j",
        size: 0x20000,
        crc32: 0xB54723B1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tr_04.6k",
        size: 0x20000,
        crc32: 0xAB432479,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E9: &[RomEntry] = &[RomEntry {
    name: "tr_05.12k",
    size: 0x8000,
    crc32: 0x3EBE6E62,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E10: &[RomEntry] = &[RomEntry {
    name: "tr_03.11j",
    size: 0x10000,
    crc32: 0xEA1807EF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E11: &[RomEntry] = &[
    RomEntry {
        name: "cpu.ic18",
        size: 0x10000,
        crc32: 0x14C87E07,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu.ic5",
        size: 0x10000,
        crc32: 0x0904254C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu.ic19",
        size: 0x10000,
        crc32: 0xCEDB1F46,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu.ic6",
        size: 0x10000,
        crc32: 0xE117F0B1,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E12: &[RomEntry] = &[RomEntry {
    name: "cpu.ic12",
    size: 0x8000,
    crc32: 0xF9A7C9BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E13: &[RomEntry] = &[RomEntry {
    name: "cpu.ic60",
    size: 0x8000,
    crc32: 0x74A9F08C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E14: &[RomEntry] = &[
    RomEntry {
        name: "gfx.ic84",
        size: 0x10000,
        crc32: 0x3DB68B96,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic82",
        size: 0x10000,
        crc32: 0xA12FA19D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic115",
        size: 0x10000,
        crc32: 0xC9C396AA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic113",
        size: 0x10000,
        crc32: 0x6BFC90A4,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic132",
        size: 0x10000,
        crc32: 0xDCCF34BB,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic130",
        size: 0x10000,
        crc32: 0xA1CEE4CD,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic171",
        size: 0x10000,
        crc32: 0x7266E3AD,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic169",
        size: 0x10000,
        crc32: 0x5EC867A6,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic83",
        size: 0x10000,
        crc32: 0x95C69541,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic81",
        size: 0x10000,
        crc32: 0xECB67157,
        offset: 0x90000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic114",
        size: 0x10000,
        crc32: 0x53F24910,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic112",
        size: 0x10000,
        crc32: 0x5A309D8B,
        offset: 0xB0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic131",
        size: 0x10000,
        crc32: 0x710FEDA8,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic129",
        size: 0x10000,
        crc32: 0x24B08A7E,
        offset: 0xD0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic170",
        size: 0x10000,
        crc32: 0x3F7539CC,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic168",
        size: 0x10000,
        crc32: 0xE2E053CB,
        offset: 0xF0000,
        flags: RomFlags::NONE,
    },
];
static E15: &[RomEntry] = &[
    RomEntry {
        name: "gfx.ic51",
        size: 0x10000,
        crc32: 0x298C40A7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic52",
        size: 0x10000,
        crc32: 0x39866869,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic4",
        size: 0x10000,
        crc32: 0x4A89C11D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic5",
        size: 0x10000,
        crc32: 0xB0B94294,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic49",
        size: 0x10000,
        crc32: 0x7DB7F0F1,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic50",
        size: 0x10000,
        crc32: 0xF48F94E1,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic2",
        size: 0x10000,
        crc32: 0xA0B4615C,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx.ic3",
        size: 0x10000,
        crc32: 0xF956392E,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E16: &[RomEntry] = &[RomEntry {
    name: "gfx.ic175",
    size: 0x8000,
    crc32: 0xA79BE1EB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E17: &[RomEntry] = &[RomEntry {
    name: "82s129.ic74",
    size: 0x100,
    crc32: 0xEC80AE36,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E18: &[RomEntry] = &[
    RomEntry {
        name: "f1_hi.6j",
        size: 0x20000,
        crc32: 0xC94F9C7D,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "f1_lo.6k",
        size: 0x20000,
        crc32: 0x28BB2B3D,
        offset: 0x20000,
        flags: RomFlags::OPTIONAL,
    },
];
static E19: &[RomEntry] = &[
    RomEntry {
        name: "f1_02.6j",
        size: 0x20000,
        crc32: 0x3C2EC697,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "f1_03.6k",
        size: 0x20000,
        crc32: 0x85EBAD91,
        offset: 0x20000,
        flags: RomFlags::OPTIONAL,
    },
];
static E20: &[RomEntry] = &[RomEntry {
    name: "f1_04.12k",
    size: 0x8000,
    crc32: 0x4B9A7524,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E21: &[RomEntry] = &[RomEntry {
    name: "f1.9j",
    size: 0x1000,
    crc32: 0xC8E6075C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E22: &[RomEntry] = &[RomEntry {
    name: "f1_01.10d",
    size: 0x8000,
    crc32: 0x361CAF00,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E23: &[RomEntry] = &[
    RomEntry {
        name: "f1_12.3f",
        size: 0x10000,
        crc32: 0xBC13E43C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f1_10.1f",
        size: 0x10000,
        crc32: 0xF7617AD9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f1_14.3h",
        size: 0x10000,
        crc32: 0xE33CD438,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f1_11.2f",
        size: 0x10000,
        crc32: 0x4AA49CD7,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f1_09.17f",
        size: 0x10000,
        crc32: 0xCA622155,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f1_13.2h",
        size: 0x10000,
        crc32: 0x2A63961E,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E24: &[RomEntry] = &[
    RomEntry {
        name: "f1_06.3b",
        size: 0x10000,
        crc32: 0x5E54E391,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f1_05.2b",
        size: 0x10000,
        crc32: 0xCDD119FD,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f1_08.3d",
        size: 0x10000,
        crc32: 0x811F2E22,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f1_07.2d",
        size: 0x10000,
        crc32: 0xAA9A1233,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E25: &[RomEntry] = &[RomEntry {
    name: "f1_15.7l",
    size: 0x8000,
    crc32: 0x978758B7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E26: &[RomEntry] = &[
    RomEntry {
        name: "f1d_04.bin",
        size: 0x10000,
        crc32: 0x903FEBAD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f1d_05.bin",
        size: 0x10000,
        crc32: 0x666FA2A7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f1d_02.bin",
        size: 0x10000,
        crc32: 0x98973C4C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f1d_03.bin",
        size: 0x10000,
        crc32: 0x3D21C78A,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E27: &[RomEntry] = &[RomEntry {
    name: "12k_04.bin",
    size: 0x8000,
    crc32: 0x4B9A7524,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E28: &[RomEntry] = &[RomEntry {
    name: "10d_01.bin",
    size: 0x8000,
    crc32: 0x361CAF00,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E29: &[RomEntry] = &[
    RomEntry {
        name: "03f_12.bin",
        size: 0x10000,
        crc32: 0xBC13E43C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "01f_10.bin",
        size: 0x10000,
        crc32: 0xF7617AD9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "03h_14.bin",
        size: 0x10000,
        crc32: 0xE33CD438,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "02f_11.bin",
        size: 0x10000,
        crc32: 0x4AA49CD7,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17f_09.bin",
        size: 0x10000,
        crc32: 0xCA622155,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "02h_13.bin",
        size: 0x10000,
        crc32: 0x2A63961E,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E30: &[RomEntry] = &[
    RomEntry {
        name: "03b_06.bin",
        size: 0x10000,
        crc32: 0x5E54E391,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "02b_05.bin",
        size: 0x10000,
        crc32: 0xCDD119FD,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "03d_08.bin",
        size: 0x10000,
        crc32: 0x811F2E22,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "02d_07.bin",
        size: 0x10000,
        crc32: 0xAA9A1233,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E31: &[RomEntry] = &[RomEntry {
    name: "07l_15.bin",
    size: 0x8000,
    crc32: 0x978758B7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E32: &[RomEntry] = &[RomEntry {
    name: "09e_tr.bin",
    size: 0x100,
    crc32: 0xEC80AE36,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E33: &[RomEntry] = &[
    RomEntry {
        name: "3.bin",
        size: 0x10000,
        crc32: 0xBDFBBBEC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x10000,
        crc32: 0xCC47CFB2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.bin",
        size: 0x10000,
        crc32: 0xA34F63FB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x10000,
        crc32: 0xF98DB083,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E34: &[RomEntry] = &[
    RomEntry {
        name: "12.ic212.16n",
        size: 0x10000,
        crc32: 0x330762BC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.ic197.16l",
        size: 0x10000,
        crc32: 0x62636796,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E35: &[RomEntry] = &[RomEntry {
    name: "13.ic216.4n",
    size: 0x8000,
    crc32: 0xADFE66C1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E36: &[RomEntry] = &[RomEntry {
    name: "pushman68705r3p.ic234",
    size: 0x1000,
    crc32: 0xD7916657,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E37: &[RomEntry] = &[RomEntry {
    name: "1.ic130.20g",
    size: 0x8000,
    crc32: 0x626E5865,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E38: &[RomEntry] = &[
    RomEntry {
        name: "4.ic58.1d",
        size: 0x10000,
        crc32: 0x87AAFA70,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.ic59.3d",
        size: 0x10000,
        crc32: 0x7FD1200C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.ic56.1c",
        size: 0x10000,
        crc32: 0x0A094AB0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.ic57.3c",
        size: 0x10000,
        crc32: 0x73D1F29D,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E39: &[RomEntry] = &[
    RomEntry {
        name: "6.ic131.1h",
        size: 0x10000,
        crc32: 0x48EF3DA6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.ic148.1j",
        size: 0x10000,
        crc32: 0x4B6A3E88,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.ic132.3h",
        size: 0x10000,
        crc32: 0xB70020BD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.ic149.3j",
        size: 0x10000,
        crc32: 0xCC555667,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E40: &[RomEntry] = &[RomEntry {
    name: "10.ic189.7l",
    size: 0x8000,
    crc32: 0xA500132D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E41: &[RomEntry] = &[RomEntry {
    name: "n82s129an.ic82.9e",
    size: 0x100,
    crc32: 0xEC80AE36,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E42: &[RomEntry] = &[
    RomEntry {
        name: "pushmana.212",
        size: 0x10000,
        crc32: 0x871D0858,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pushmana.011",
        size: 0x10000,
        crc32: 0xAE57761E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E43: &[RomEntry] = &[RomEntry {
    name: "pushman.013",
    size: 0x8000,
    crc32: 0xADFE66C1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E44: &[RomEntry] = &[RomEntry {
    name: "pushman68705r3p.ic23",
    size: 0x1000,
    crc32: 0xD7916657,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E45: &[RomEntry] = &[RomEntry {
    name: "pushmana.130",
    size: 0x10000,
    crc32: 0xF83F92E7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E46: &[RomEntry] = &[
    RomEntry {
        name: "pushman.004",
        size: 0x10000,
        crc32: 0x87AAFA70,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pushman.005",
        size: 0x10000,
        crc32: 0x7FD1200C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pushman.002",
        size: 0x10000,
        crc32: 0x0A094AB0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pushman.003",
        size: 0x10000,
        crc32: 0x73D1F29D,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E47: &[RomEntry] = &[
    RomEntry {
        name: "pushman.006",
        size: 0x10000,
        crc32: 0x48EF3DA6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pushman.008",
        size: 0x10000,
        crc32: 0x4B6A3E88,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pushman.007",
        size: 0x10000,
        crc32: 0xB70020BD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pushman.009",
        size: 0x10000,
        crc32: 0xCC555667,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E48: &[RomEntry] = &[RomEntry {
    name: "pushmana.189",
    size: 0x10000,
    crc32: 0x59F25598,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E49: &[RomEntry] = &[RomEntry {
    name: "n82s129an.ic82",
    size: 0x100,
    crc32: 0xEC80AE36,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E50: &[RomEntry] = &[
    RomEntry {
        name: "pman-12.ic212",
        size: 0x10000,
        crc32: 0x4251109D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pman-11.ic197",
        size: 0x10000,
        crc32: 0x1167ED9F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E51: &[RomEntry] = &[RomEntry {
    name: "pman-13.ic216",
    size: 0x8000,
    crc32: 0xBC03827A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E52: &[RomEntry] = &[RomEntry {
    name: "pman-1.ic130",
    size: 0x8000,
    crc32: 0x14497754,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E53: &[RomEntry] = &[
    RomEntry {
        name: "pman-4.ic58",
        size: 0x10000,
        crc32: 0x16E5CE6B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pman-5.ic59",
        size: 0x10000,
        crc32: 0xB82140B8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pman-2.56",
        size: 0x10000,
        crc32: 0x2CB2AC29,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pman-3.57",
        size: 0x10000,
        crc32: 0x8AB957C8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E54: &[RomEntry] = &[
    RomEntry {
        name: "pman-6.ic131",
        size: 0x10000,
        crc32: 0xBD0F9025,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pman-8.ic148",
        size: 0x10000,
        crc32: 0x591BD5C0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pman-7.ic132",
        size: 0x10000,
        crc32: 0x208CB197,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pman-9.ic149",
        size: 0x10000,
        crc32: 0x77EE8577,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E55: &[RomEntry] = &[RomEntry {
    name: "pman-10.ic189",
    size: 0x8000,
    crc32: 0x5F9AE9A1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E56: &[RomEntry] = &[
    RomEntry {
        name: "12.ic212",
        size: 0x10000,
        crc32: 0xF5C77D86,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.ic197",
        size: 0x10000,
        crc32: 0x2E09FF08,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E57: &[RomEntry] = &[RomEntry {
    name: "13.ic216",
    size: 0x8000,
    crc32: 0xADFE66C1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E58: &[RomEntry] = &[RomEntry {
    name: "1.ic130",
    size: 0x8000,
    crc32: 0x14497754,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E59: &[RomEntry] = &[
    RomEntry {
        name: "4.ic58",
        size: 0x10000,
        crc32: 0x69209214,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.ic59",
        size: 0x10000,
        crc32: 0x75FC0AC4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.ic56",
        size: 0x10000,
        crc32: 0x2BB8093F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.ic57",
        size: 0x10000,
        crc32: 0x5F1C4E7A,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E60: &[RomEntry] = &[
    RomEntry {
        name: "6.ic131",
        size: 0x10000,
        crc32: 0xBD0F9025,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.ic148",
        size: 0x10000,
        crc32: 0x591BD5C0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.ic132",
        size: 0x10000,
        crc32: 0x208CB197,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.ic149",
        size: 0x10000,
        crc32: 0x77EE8577,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E61: &[RomEntry] = &[RomEntry {
    name: "10.ic189",
    size: 0x8000,
    crc32: 0x5F9AE9A1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E62: &[RomEntry] = &[
    RomEntry {
        name: "bb12.m17",
        size: 0x10000,
        crc32: 0x4501C245,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bb11.l17",
        size: 0x10000,
        crc32: 0x55E45B60,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E63: &[RomEntry] = &[RomEntry {
    name: "bb13.n4",
    size: 0x8000,
    crc32: 0x1EF78175,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E64: &[RomEntry] = &[RomEntry {
    name: "mc68705r3.bin",
    size: 0x1000,
    crc32: 0x4B37B853,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static E65: &[RomEntry] = &[RomEntry {
    name: "bb1.g20",
    size: 0x8000,
    crc32: 0xB62DBCB8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E66: &[RomEntry] = &[
    RomEntry {
        name: "bb4.d1",
        size: 0x10000,
        crc32: 0xB77DE5F8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bb5.d2",
        size: 0x10000,
        crc32: 0xFFFFCCBF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bb2.b1",
        size: 0x10000,
        crc32: 0xA5B13236,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bb3.b2",
        size: 0x10000,
        crc32: 0xE35B383D,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E67: &[RomEntry] = &[
    RomEntry {
        name: "bb6.h1",
        size: 0x10000,
        crc32: 0x0CADA9CE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bb8.j1",
        size: 0x10000,
        crc32: 0xD55FE7C1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bb7.h2",
        size: 0x10000,
        crc32: 0xA352D53B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bb9.j2",
        size: 0x10000,
        crc32: 0x78D185AC,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E68: &[RomEntry] = &[RomEntry {
    name: "bb10.l6",
    size: 0x8000,
    crc32: 0xD06498F9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E69: &[RomEntry] = &[RomEntry {
    name: "bb_prom.e9",
    size: 0x100,
    crc32: 0xEC80AE36,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E70: &[RomEntry] = &[
    RomEntry {
        name: "12.ic212",
        size: 0x10000,
        crc32: 0x8917AEDD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.ic197",
        size: 0x10000,
        crc32: 0x430FCA1B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E71: &[RomEntry] = &[RomEntry {
    name: "13.ic216",
    size: 0x8000,
    crc32: 0x1EF78175,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E72: &[RomEntry] = &[RomEntry {
    name: "mc68705r3.bin",
    size: 0x1000,
    crc32: 0x4B37B853,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E73: &[RomEntry] = &[RomEntry {
    name: "1.ic130",
    size: 0x8000,
    crc32: 0x67672444,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E74: &[RomEntry] = &[
    RomEntry {
        name: "4.ic58",
        size: 0x10000,
        crc32: 0x144CA816,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.ic59",
        size: 0x10000,
        crc32: 0x486C8385,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.ic56",
        size: 0x10000,
        crc32: 0x1D464915,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.ic57",
        size: 0x10000,
        crc32: 0x595439EC,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E75: &[RomEntry] = &[
    RomEntry {
        name: "6.ic131",
        size: 0x10000,
        crc32: 0x15D4975B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.ic148",
        size: 0x10000,
        crc32: 0xC1A21C75,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.ic132",
        size: 0x10000,
        crc32: 0x2289393A,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.ic149",
        size: 0x10000,
        crc32: 0x1FE3D172,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E76: &[RomEntry] = &[RomEntry {
    name: "10.ic189",
    size: 0x8000,
    crc32: 0x52E4AB27,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E77: &[RomEntry] = &[
    RomEntry {
        name: "ldu_06b.13k",
        size: 0x20000,
        crc32: 0x0E71ACAF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ldu_05b.12k",
        size: 0x20000,
        crc32: 0x47A85BEA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ldu_04b.11k",
        size: 0x10000,
        crc32: 0xAA4BF001,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ldu_03b.9k",
        size: 0x10000,
        crc32: 0xBBAAC8AB,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E78: &[RomEntry] = &[RomEntry {
    name: "ld_02.16h",
    size: 0x10000,
    crc32: 0x91834D0C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E79: &[RomEntry] = &[
    RomEntry {
        name: "ld-09.12a",
        size: 0x20000,
        crc32: 0x6EFADB74,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld-10.17a",
        size: 0x20000,
        crc32: 0xB8D3B2E3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld-11.12b",
        size: 0x20000,
        crc32: 0x49D4DBBD,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld-12.17b",
        size: 0x20000,
        crc32: 0x313E5338,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E80: &[RomEntry] = &[RomEntry {
    name: "ld_01.12f",
    size: 0x8000,
    crc32: 0xAD3C6F87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E81: &[RomEntry] = &[
    RomEntry {
        name: "ld-15.6p",
        size: 0x20000,
        crc32: 0xD977A175,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld-13.6m",
        size: 0x20000,
        crc32: 0xBC25729F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E82: &[RomEntry] = &[RomEntry {
    name: "ld-14.15n",
    size: 0x80000,
    crc32: 0xD0653739,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E83: &[RomEntry] = &[RomEntry {
    name: "ld.3d",
    size: 0x100,
    crc32: 0x729A1DDC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E84: &[RomEntry] = &[
    RomEntry {
        name: "ldu_06.13k",
        size: 0x20000,
        crc32: 0x4228A00B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ldu_05.12k",
        size: 0x20000,
        crc32: 0x7260434F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ldu_04.11k",
        size: 0x10000,
        crc32: 0x429FB964,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ldu_03.9k",
        size: 0x10000,
        crc32: 0x5AA4DF72,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E85: &[RomEntry] = &[
    RomEntry {
        name: "ld_06.13k",
        size: 0x20000,
        crc32: 0x58A9E12B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_05.12k",
        size: 0x20000,
        crc32: 0x14685D78,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_04.11k",
        size: 0x10000,
        crc32: 0xAA4BF001,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_03.9k",
        size: 0x10000,
        crc32: 0xBBAAC8AB,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E86: &[RomEntry] = &[
    RomEntry {
        name: "ld_08.bin",
        size: 0x10000,
        crc32: 0x43811A96,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_07.bin",
        size: 0x10000,
        crc32: 0x63C30946,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_04.bin",
        size: 0x10000,
        crc32: 0x46A4E0F8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_03.bin",
        size: 0x10000,
        crc32: 0x8D5F204A,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ldu-04.rom",
        size: 0x10000,
        crc32: 0x429FB964,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ldu-03.rom",
        size: 0x10000,
        crc32: 0x5AA4DF72,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E87: &[RomEntry] = &[RomEntry {
    name: "ld_02.bin",
    size: 0x10000,
    crc32: 0x91834D0C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E88: &[RomEntry] = &[
    RomEntry {
        name: "ld_11.bin",
        size: 0x10000,
        crc32: 0x1A0D180E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_12.bin",
        size: 0x10000,
        crc32: 0xB2745E26,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_13.bin",
        size: 0x10000,
        crc32: 0xA1A598AC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_14.bin",
        size: 0x10000,
        crc32: 0xEDF515CC,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_09.bin",
        size: 0x10000,
        crc32: 0xF8FD5243,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_10.bin",
        size: 0x10000,
        crc32: 0xB49AD746,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_15.bin",
        size: 0x10000,
        crc32: 0x96B13BBC,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_16.bin",
        size: 0x10000,
        crc32: 0x9D80F7E6,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E89: &[RomEntry] = &[RomEntry {
    name: "ld_01.bin",
    size: 0x8000,
    crc32: 0xAD3C6F87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E90: &[RomEntry] = &[
    RomEntry {
        name: "ld_17.bin",
        size: 0x10000,
        crc32: 0x7188BFDD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_18.bin",
        size: 0x10000,
        crc32: 0xA62AF66A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_19.bin",
        size: 0x10000,
        crc32: 0x4B762E50,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_20.bin",
        size: 0x10000,
        crc32: 0xB140188E,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E91: &[RomEntry] = &[
    RomEntry {
        name: "ld_28.bin",
        size: 0x10000,
        crc32: 0x06778248,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_27.bin",
        size: 0x10000,
        crc32: 0x48C78675,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_26.bin",
        size: 0x10000,
        crc32: 0xB0EDAC81,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_25.bin",
        size: 0x10000,
        crc32: 0xC541AE9A,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_24.bin",
        size: 0x10000,
        crc32: 0x66EAC4DF,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_23.bin",
        size: 0x10000,
        crc32: 0xD817332C,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_22.bin",
        size: 0x10000,
        crc32: 0xF80F8812,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ld_21.bin",
        size: 0x10000,
        crc32: 0xB74F0C0E,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E92: &[RomEntry] = &[
    RomEntry {
        name: "mg_04.8b",
        size: 0x20000,
        crc32: 0xB112257D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mg_03.7b",
        size: 0x20000,
        crc32: 0xB2672465,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mg_02.6b",
        size: 0x20000,
        crc32: 0x9F5EBE16,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mg_01.5b",
        size: 0x20000,
        crc32: 0x1CEA2AF0,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E93: &[RomEntry] = &[RomEntry {
    name: "mg_05.14j",
    size: 0x10000,
    crc32: 0x2FBFC945,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E94: &[RomEntry] = &[
    RomEntry {
        name: "mg_m11.rom0",
        size: 0x10000,
        crc32: 0xEE319A64,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mg_m07.rom2",
        size: 0x10000,
        crc32: 0xE5C0B211,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mg_m12.rom1",
        size: 0x10000,
        crc32: 0x887EF120,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mg_m08.rom3",
        size: 0x10000,
        crc32: 0x59709AA3,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mg_m13.rom0",
        size: 0x10000,
        crc32: 0xEAE07DB4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mg_m09.rom2",
        size: 0x10000,
        crc32: 0x40EE83EB,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mg_m14.rom1",
        size: 0x10000,
        crc32: 0x21E5424C,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mg_m10.rom3",
        size: 0x10000,
        crc32: 0xB64AFB54,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E95: &[RomEntry] = &[RomEntry {
    name: "mg_06.10k",
    size: 0x8000,
    crc32: 0x382EE59B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E96: &[RomEntry] = &[RomEntry {
    name: "ls-12.7l",
    size: 0x40000,
    crc32: 0x6C1B2C6C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E97: &[RomEntry] = &[RomEntry {
    name: "ls-11.2l",
    size: 0x80000,
    crc32: 0x6BF81C64,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E98: &[RomEntry] = &[
    RomEntry {
        name: "ls-06.10e",
        size: 0x20000,
        crc32: 0x88D39A5B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ls-05.12e",
        size: 0x20000,
        crc32: 0xB06E03B5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E99: &[RomEntry] = &[RomEntry {
    name: "29.14k",
    size: 0x100,
    crc32: 0x7F862E1E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E100: &[RomEntry] = &[
    RomEntry {
        name: "mdj_04.8b",
        size: 0x20000,
        crc32: 0x9EBBEBB1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mdj_03.7b",
        size: 0x20000,
        crc32: 0xA5579C2D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mg_02.6b",
        size: 0x20000,
        crc32: 0x9F5EBE16,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mg_01.5b",
        size: 0x20000,
        crc32: 0x1CEA2AF0,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E101: &[RomEntry] = &[
    RomEntry {
        name: "mdu_04.8b",
        size: 0x20000,
        crc32: 0x7F7F8329,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mdu_03.7b",
        size: 0x20000,
        crc32: 0x11FA542F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mde_02.6b",
        size: 0x20000,
        crc32: 0x9F5EBE16,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mde_01.5b",
        size: 0x20000,
        crc32: 0x1CEA2AF0,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E102: &[RomEntry] = &[RomEntry {
    name: "mde_05.14j",
    size: 0x10000,
    crc32: 0x2FBFC945,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E103: &[RomEntry] = &[
    RomEntry {
        name: "11.rom0",
        size: 0x10000,
        crc32: 0xEE319A64,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "07u.rom2",
        size: 0x10000,
        crc32: 0x7152B212,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.rom1",
        size: 0x10000,
        crc32: 0x887EF120,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "08u.rom3",
        size: 0x10000,
        crc32: 0x72E5D525,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.rom0",
        size: 0x10000,
        crc32: 0xEAE07DB4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "09u.rom2",
        size: 0x10000,
        crc32: 0x7B5175CB,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.rom1",
        size: 0x10000,
        crc32: 0x21E5424C,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10u.rom3",
        size: 0x10000,
        crc32: 0x6DB7CA64,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E104: &[RomEntry] = &[RomEntry {
    name: "mdu_06.10k",
    size: 0x8000,
    crc32: 0x54BFDC02,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E105: &[RomEntry] = &[
    RomEntry {
        name: "lse_04.8b",
        size: 0x20000,
        crc32: 0x166C0576,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lse_03.7b",
        size: 0x20000,
        crc32: 0x0C8647B6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ls-02.6b",
        size: 0x20000,
        crc32: 0x05C0285E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ls-01.5b",
        size: 0x20000,
        crc32: 0x8BF934DD,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E106: &[RomEntry] = &[RomEntry {
    name: "ls-07.14j",
    size: 0x10000,
    crc32: 0x98AF7838,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E107: &[RomEntry] = &[
    RomEntry {
        name: "ls-10.13a",
        size: 0x40000,
        crc32: 0xDB2C5883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ls-09.5a",
        size: 0x40000,
        crc32: 0x89949EFB,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E108: &[RomEntry] = &[RomEntry {
    name: "ls-08.10k",
    size: 0x8000,
    crc32: 0x8803CF49,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E109: &[RomEntry] = &[
    RomEntry {
        name: "lsu-04.8b",
        size: 0x20000,
        crc32: 0x56A2F079,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lsu-03.7b",
        size: 0x20000,
        crc32: 0x9B6408C0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ls-02.6b",
        size: 0x20000,
        crc32: 0x05C0285E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ls-01.5b",
        size: 0x20000,
        crc32: 0x8BF934DD,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E110: &[RomEntry] = &[
    RomEntry {
        name: "tse_02.1a",
        size: 0x10000,
        crc32: 0xE4AEEFAA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tse_04.1b",
        size: 0x10000,
        crc32: 0xD0C8EC75,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tse_03.2a",
        size: 0x10000,
        crc32: 0xB2AC0A45,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tse_05.2b",
        size: 0x10000,
        crc32: 0xA79CB406,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E111: &[RomEntry] = &[RomEntry {
    name: "ts_01b.4e",
    size: 0x8000,
    crc32: 0xA9A6CAFA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E112: &[RomEntry] = &[RomEntry {
    name: "ts.2f",
    size: 0x1000,
    crc32: 0x3ED7F0BE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E113: &[RomEntry] = &[RomEntry {
    name: "tsu_08.8l",
    size: 0x8000,
    crc32: 0x9BF0B7A2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E114: &[RomEntry] = &[
    RomEntry {
        name: "tsu_07.5l",
        size: 0x8000,
        crc32: 0x9469EFA4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_06.4l",
        size: 0x8000,
        crc32: 0x40BF0EB4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E115: &[RomEntry] = &[
    RomEntry {
        name: "ts_12.17f",
        size: 0x8000,
        crc32: 0xE4B4619E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_11.15f",
        size: 0x8000,
        crc32: 0xAB30237A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_17.17g",
        size: 0x8000,
        crc32: 0xDEB657E4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_16.15g",
        size: 0x8000,
        crc32: 0xD363B5F9,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_13.18f",
        size: 0x8000,
        crc32: 0xA8F5A004,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_18.18g",
        size: 0x8000,
        crc32: 0x3B36948C,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_23.18j",
        size: 0x8000,
        crc32: 0xBBFBE58A,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_24.18k",
        size: 0x8000,
        crc32: 0xF156E564,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static E116: &[RomEntry] = &[
    RomEntry {
        name: "tse_10.13f",
        size: 0x8000,
        crc32: 0xD28EEACC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_09.11f",
        size: 0x8000,
        crc32: 0x6A049292,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tse_15.13g",
        size: 0x8000,
        crc32: 0x9B5593C0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_14.11g",
        size: 0x8000,
        crc32: 0x46B2AD83,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tse_20.13j",
        size: 0x8000,
        crc32: 0xB03DB778,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_19.11j",
        size: 0x8000,
        crc32: 0xB5C82722,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tse_22.17j",
        size: 0x8000,
        crc32: 0xD4DEDEB3,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_21.15j",
        size: 0x8000,
        crc32: 0x98777006,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static E117: &[RomEntry] = &[RomEntry {
    name: "63s141.18f",
    size: 0x100,
    crc32: 0xB58D0023,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E118: &[RomEntry] = &[
    RomEntry {
        name: "tsu_02b.1a",
        size: 0x10000,
        crc32: 0xCF965A0A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_04b.1b",
        size: 0x10000,
        crc32: 0xC9884BFB,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_03b.2a",
        size: 0x10000,
        crc32: 0x4E157AE2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_05b.2b",
        size: 0x10000,
        crc32: 0xE66CA0F9,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E119: &[RomEntry] = &[
    RomEntry {
        name: "tsu_10.13f",
        size: 0x8000,
        crc32: 0xF1180D02,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_09.11f",
        size: 0x8000,
        crc32: 0x6A049292,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_15.13g",
        size: 0x8000,
        crc32: 0xEA912701,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_14.11g",
        size: 0x8000,
        crc32: 0x46B2AD83,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_20.13j",
        size: 0x8000,
        crc32: 0x17857AD2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_19.11j",
        size: 0x8000,
        crc32: 0xB5C82722,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_22.17j",
        size: 0x8000,
        crc32: 0x5EE1AE6A,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_21.15j",
        size: 0x8000,
        crc32: 0x98777006,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static E120: &[RomEntry] = &[
    RomEntry {
        name: "tsu_02.1a",
        size: 0x10000,
        crc32: 0xF2528F08,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_04.1b",
        size: 0x10000,
        crc32: 0x38B1C7E4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_03.2a",
        size: 0x10000,
        crc32: 0x72C3B76F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_05.2b",
        size: 0x10000,
        crc32: 0x70621F83,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E121: &[RomEntry] = &[
    RomEntry {
        name: "ts_02.1a",
        size: 0x10000,
        crc32: 0xB2FE1DDB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_04.1b",
        size: 0x10000,
        crc32: 0x427A003D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_03.2a",
        size: 0x10000,
        crc32: 0x27F04BB6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_05.2b",
        size: 0x10000,
        crc32: 0xC01547B1,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E122: &[RomEntry] = &[RomEntry {
    name: "ts_01.4e",
    size: 0x8000,
    crc32: 0x8EA07917,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E123: &[RomEntry] = &[RomEntry {
    name: "ts_08.8l",
    size: 0x8000,
    crc32: 0x96AD379E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E124: &[RomEntry] = &[
    RomEntry {
        name: "ts_07.5l",
        size: 0x8000,
        crc32: 0x25CDF8B2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_06.4l",
        size: 0x8000,
        crc32: 0x314FB12D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E125: &[RomEntry] = &[
    RomEntry {
        name: "ts_10.13f",
        size: 0x8000,
        crc32: 0xC3587D05,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_09.11f",
        size: 0x8000,
        crc32: 0x6B63EEF2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_15.13g",
        size: 0x8000,
        crc32: 0xDB8CEBB0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_14.11g",
        size: 0x8000,
        crc32: 0xE2E41ABF,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_20.13j",
        size: 0x8000,
        crc32: 0xBFD1A695,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_19.11j",
        size: 0x8000,
        crc32: 0x928B669E,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_22.17j",
        size: 0x8000,
        crc32: 0x3FE05D9A,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_21.15j",
        size: 0x8000,
        crc32: 0x27A9BB7C,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static E126: &[RomEntry] = &[
    RomEntry {
        name: "ts_02b.1a",
        size: 0x10000,
        crc32: 0x0B84497F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_04b.1b",
        size: 0x10000,
        crc32: 0x9AB6DE8D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_03b.2a",
        size: 0x10000,
        crc32: 0x1B3F8A82,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ts_05b.2b",
        size: 0x10000,
        crc32: 0x962A89D8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E127: &[RomEntry] = &[
    RomEntry {
        name: "02l.bin",
        size: 0x10000,
        crc32: 0xB2FE1DDB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "03l.bin",
        size: 0x10000,
        crc32: 0x427A003D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "02u.bin",
        size: 0x10000,
        crc32: 0x27F04BB6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "03u.bin",
        size: 0x10000,
        crc32: 0xC01547B1,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E128: &[RomEntry] = &[RomEntry {
    name: "01.bin",
    size: 0x8000,
    crc32: 0x8EA07917,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E129: &[RomEntry] = &[RomEntry {
    name: "d8751h.bin",
    size: 0x1000,
    crc32: 0x3ED7F0BE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E130: &[RomEntry] = &[RomEntry {
    name: "06.bin",
    size: 0x4000,
    crc32: 0x4E6B81D9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E131: &[RomEntry] = &[
    RomEntry {
        name: "05.bin",
        size: 0x8000,
        crc32: 0x9BF8DC7F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "04.bin",
        size: 0x8000,
        crc32: 0x1B43BF63,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E132: &[RomEntry] = &[
    RomEntry {
        name: "07.bin",
        size: 0x10000,
        crc32: 0xA0E78996,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x10000,
        crc32: 0x37CB11C2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x10000,
        crc32: 0x4E0354CE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.bin",
        size: 0x10000,
        crc32: 0xAC89E5CC,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E133: &[RomEntry] = &[
    RomEntry {
        name: "tsu_02.1a",
        size: 0x10000,
        crc32: 0xC03D3424,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_04.1b",
        size: 0x10000,
        crc32: 0x9F13EB9D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3",
        size: 0x10000,
        crc32: 0xA909EC2C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tsu_05.1d",
        size: 0x10000,
        crc32: 0x4E6B75CE,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E134: &[RomEntry] = &[
    RomEntry {
        name: "sfd-19.2a",
        size: 0x10000,
        crc32: 0xFAAF6255,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfd-22.2c",
        size: 0x10000,
        crc32: 0xE1FE3519,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfd-20.3a",
        size: 0x10000,
        crc32: 0x44B915BD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfd-23.3c",
        size: 0x10000,
        crc32: 0x79C43FF8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfd-21.4a",
        size: 0x10000,
        crc32: 0xE8DB799B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfd-24.4c",
        size: 0x10000,
        crc32: 0x466A3440,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E135: &[RomEntry] = &[RomEntry {
    name: "sf-02.7k",
    size: 0x8000,
    crc32: 0x4A9AC534,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E136: &[RomEntry] = &[
    RomEntry {
        name: "sfu-00.1h",
        size: 0x20000,
        crc32: 0xA7CCE903,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-01.1k",
        size: 0x20000,
        crc32: 0x86E0F0D5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E137: &[RomEntry] = &[
    RomEntry {
        name: "sf-39.2k",
        size: 0x20000,
        crc32: 0xCEE3D292,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-38.1k",
        size: 0x20000,
        crc32: 0x2EA99676,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-41.4k",
        size: 0x20000,
        crc32: 0xE0280495,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-40.3k",
        size: 0x20000,
        crc32: 0xC70B30DE,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E138: &[RomEntry] = &[
    RomEntry {
        name: "sf-25.1d",
        size: 0x20000,
        crc32: 0x7F23042E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-28.1e",
        size: 0x20000,
        crc32: 0x92F8B91C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-30.1g",
        size: 0x20000,
        crc32: 0xB1399856,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-34.1h",
        size: 0x20000,
        crc32: 0x96B6AE2E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-26.2d",
        size: 0x20000,
        crc32: 0x54EDE9F5,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-29.2e",
        size: 0x20000,
        crc32: 0xF0649A67,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-31.2g",
        size: 0x20000,
        crc32: 0x8F4DD71A,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-35.2h",
        size: 0x20000,
        crc32: 0x70C00FB4,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static E139: &[RomEntry] = &[
    RomEntry {
        name: "sf-15.1m",
        size: 0x20000,
        crc32: 0xFC0113DB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-16.2m",
        size: 0x20000,
        crc32: 0x82E4A6D3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-11.1k",
        size: 0x20000,
        crc32: 0xE112DF1B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-12.2k",
        size: 0x20000,
        crc32: 0x42D52299,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-07.1h",
        size: 0x20000,
        crc32: 0x49F340D9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-08.2h",
        size: 0x20000,
        crc32: 0x95ECE9B1,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-03.1f",
        size: 0x20000,
        crc32: 0x5CA05781,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-17.3m",
        size: 0x20000,
        crc32: 0x69FAC48E,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-18.4m",
        size: 0x20000,
        crc32: 0x71CFD18D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-13.3k",
        size: 0x20000,
        crc32: 0xFA2EB24B,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-14.4k",
        size: 0x20000,
        crc32: 0xAD955C95,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-09.3h",
        size: 0x20000,
        crc32: 0x41B73A31,
        offset: 0x160000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-10.4h",
        size: 0x20000,
        crc32: 0x91C41C50,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-05.3f",
        size: 0x20000,
        crc32: 0x538C7CBE,
        offset: 0x1A0000,
        flags: RomFlags::NONE,
    },
];
static E140: &[RomEntry] = &[RomEntry {
    name: "sf-27.4d",
    size: 0x4000,
    crc32: 0x2B09B36D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E141: &[RomEntry] = &[
    RomEntry {
        name: "sf-37.4h",
        size: 0x10000,
        crc32: 0x23D09D3D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-36.3h",
        size: 0x10000,
        crc32: 0xEA16DF6C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-32.3g",
        size: 0x10000,
        crc32: 0x72DF2BD9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-33.4g",
        size: 0x10000,
        crc32: 0x3E99D3D5,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E142: &[RomEntry] = &[
    RomEntry {
        name: "mb7114h.12k",
        size: 0x100,
        crc32: 0x75AF3553,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mb7114h.11h",
        size: 0x100,
        crc32: 0xC0E56586,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mb7114h.12j",
        size: 0x100,
        crc32: 0x4C734B64,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmi-7603.13h",
        size: 0x20,
        crc32: 0x06BCDA53,
        offset: 0x300,
        flags: RomFlags::NONE,
    },
];
static E143: &[RomEntry] = &[
    RomEntry {
        name: "sfs19u.1a",
        size: 0x10000,
        crc32: 0xC8E41C49,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfs22u.1b",
        size: 0x10000,
        crc32: 0x667E9309,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfs20u.2a",
        size: 0x10000,
        crc32: 0x303065BF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfs23u.2b",
        size: 0x10000,
        crc32: 0xDE6927A3,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfs21u.3a",
        size: 0x10000,
        crc32: 0x004A418B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfs24u.3b",
        size: 0x10000,
        crc32: 0x2B4545FF,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E144: &[RomEntry] = &[RomEntry {
    name: "sf_s.id8751h-8.14f",
    size: 0x1000,
    crc32: 0x6588891F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E145: &[RomEntry] = &[
    RomEntry {
        name: "sfb05.bin",
        size: 0x100,
        crc32: 0x864199AD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfb00.bin",
        size: 0x100,
        crc32: 0xBD3F8C5D,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mb7114h.12j",
        size: 0x100,
        crc32: 0x4C734B64,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmi-7603.13h",
        size: 0x20,
        crc32: 0x06BCDA53,
        offset: 0x300,
        flags: RomFlags::NONE,
    },
];
static E146: &[RomEntry] = &[
    RomEntry {
        name: "sf-19.2a",
        size: 0x10000,
        crc32: 0x116027D7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-22.2c",
        size: 0x10000,
        crc32: 0xD3CBD09E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-20.3a",
        size: 0x10000,
        crc32: 0xFE07E83F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-23.3c",
        size: 0x10000,
        crc32: 0x1E435D33,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-21.4a",
        size: 0x10000,
        crc32: 0xE086BC4C,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-24.4c",
        size: 0x10000,
        crc32: 0x13A6696B,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E147: &[RomEntry] = &[
    RomEntry {
        name: "sf-00.1h",
        size: 0x20000,
        crc32: 0x4B733845,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-01.1k",
        size: 0x20000,
        crc32: 0x86E0F0D5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E148: &[RomEntry] = &[
    RomEntry {
        name: "sf_n_19a.2a.27c512",
        size: 0x10000,
        crc32: 0x8346C3CA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf_n_22a.2c.27c512",
        size: 0x10000,
        crc32: 0x3A4BFAA8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf_n_20a.3a.27c512",
        size: 0x10000,
        crc32: 0x7E00B1DD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf_n_23a.3c.27c512",
        size: 0x10000,
        crc32: 0x1CF3C108,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf_n_21a.4a.27c512",
        size: 0x10000,
        crc32: 0x2547192B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf_n_24a.4c.27c512",
        size: 0x10000,
        crc32: 0x79680F4E,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E149: &[RomEntry] = &[RomEntry {
    name: "sf-02.bin",
    size: 0x8000,
    crc32: 0x4A9AC534,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E150: &[RomEntry] = &[
    RomEntry {
        name: "sf-00.bin",
        size: 0x20000,
        crc32: 0x4B733845,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-01.bin",
        size: 0x20000,
        crc32: 0x86E0F0D5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E151: &[RomEntry] = &[RomEntry {
    name: "sf_27.4d.27256",
    size: 0x8000,
    crc32: 0x59416E03,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E152: &[RomEntry] = &[
    RomEntry {
        name: "sfb05.12k",
        size: 0x100,
        crc32: 0x864199AD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfb00.13h",
        size: 0x100,
        crc32: 0xBD3F8C5D,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfb04.12j",
        size: 0x100,
        crc32: 0x4C734B64,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmi-7603.13h",
        size: 0x20,
        crc32: 0x06BCDA53,
        offset: 0x300,
        flags: RomFlags::NONE,
    },
];
static E153: &[RomEntry] = &[
    RomEntry {
        name: "sfe-19.2a",
        size: 0x10000,
        crc32: 0x8346C3CA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfe-22.2c",
        size: 0x10000,
        crc32: 0x3A4BFAA8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfe-20.3a",
        size: 0x10000,
        crc32: 0xB40E67EE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfe-23.3c",
        size: 0x10000,
        crc32: 0x477C3D5B,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfe-21.4a",
        size: 0x10000,
        crc32: 0x2547192B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfe-24.4c",
        size: 0x10000,
        crc32: 0x79680F4E,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E154: &[RomEntry] = &[
    RomEntry {
        name: "sfu-00.1h",
        size: 0x20000,
        crc32: 0xA7CCE903,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sf-01.2k",
        size: 0x20000,
        crc32: 0x86E0F0D5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E155: &[RomEntry] = &[
    RomEntry {
        name: "sfb05.mb7114h.12k",
        size: 0x100,
        crc32: 0x75AF3553,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfb10.mb7114h.11h",
        size: 0x100,
        crc32: 0xC0E56586,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfb04.mb7114h.12j",
        size: 0x100,
        crc32: 0x4C734B64,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfb00.mb7051.13h",
        size: 0x20,
        crc32: 0x06BCDA53,
        offset: 0x300,
        flags: RomFlags::NONE,
    },
];
static E156: &[RomEntry] = &[
    RomEntry {
        name: "prg8.2a",
        size: 0x20000,
        crc32: 0xD48D06A3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prg0.2c",
        size: 0x20000,
        crc32: 0xE8606C1A,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E157: &[RomEntry] = &[RomEntry {
    name: "sound.9j",
    size: 0x8000,
    crc32: 0x43CD32AE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E158: &[RomEntry] = &[RomEntry {
    name: "voice.1g",
    size: 0x10000,
    crc32: 0x3F23C180,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E159: &[RomEntry] = &[
    RomEntry {
        name: "bkchr.2k",
        size: 0x20000,
        crc32: 0xE4D47ACA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bkchr.1k",
        size: 0x20000,
        crc32: 0x5A1CBC1B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bkchr.4k",
        size: 0x20000,
        crc32: 0xC351BD48,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bkchr.3k",
        size: 0x20000,
        crc32: 0x6BB2B050,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E160: &[RomEntry] = &[
    RomEntry {
        name: "mchr.1d",
        size: 0x20000,
        crc32: 0xAB06A60B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mchr.1e",
        size: 0x20000,
        crc32: 0xD221387D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mchr.1g",
        size: 0x20000,
        crc32: 0x1E4C1712,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mchr.1h",
        size: 0x20000,
        crc32: 0xA381F529,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mchr.2d",
        size: 0x20000,
        crc32: 0xE52303C4,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mchr.2e",
        size: 0x20000,
        crc32: 0x23B9A6A1,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mchr.2g",
        size: 0x20000,
        crc32: 0x1283AC09,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mchr.2h",
        size: 0x20000,
        crc32: 0xCC6BF05C,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static E161: &[RomEntry] = &[
    RomEntry {
        name: "b1m.bin",
        size: 0x10000,
        crc32: 0x64758232,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b2m.bin",
        size: 0x10000,
        crc32: 0xD958F5AD,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b1k.bin",
        size: 0x10000,
        crc32: 0xE766F5FE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b2k.bin",
        size: 0x10000,
        crc32: 0xE71572D3,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b1h.bin",
        size: 0x10000,
        crc32: 0x8494F38C,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b2h.bin",
        size: 0x10000,
        crc32: 0x1FC5F049,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3m.bin",
        size: 0x10000,
        crc32: 0xD136802E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b4m.bin",
        size: 0x10000,
        crc32: 0xB4FA85D3,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3k.bin",
        size: 0x10000,
        crc32: 0x40E11CC8,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b4k.bin",
        size: 0x10000,
        crc32: 0x5CA9716E,
        offset: 0x90000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3h.bin",
        size: 0x10000,
        crc32: 0x8C3D9173,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b4h.bin",
        size: 0x10000,
        crc32: 0xA2DF66F8,
        offset: 0xB0000,
        flags: RomFlags::NONE,
    },
];
static E162: &[RomEntry] = &[RomEntry {
    name: "vram.4d",
    size: 0x4000,
    crc32: 0xBFADFB32,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E163: &[RomEntry] = &[
    RomEntry {
        name: "bks1j10.5h",
        size: 0x10000,
        crc32: 0x4934AACD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bks1j18.3h",
        size: 0x10000,
        crc32: 0x551FFC88,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ms1j10.3g",
        size: 0x10000,
        crc32: 0xF92958B8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ms1j18.5g",
        size: 0x10000,
        crc32: 0x89E35DC1,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E164: &[RomEntry] = &[
    RomEntry {
        name: "sfs19e.2a",
        size: 0x10000,
        crc32: 0x56EABD3A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfs22e.2c",
        size: 0x10000,
        crc32: 0x34541285,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfs20e.3a",
        size: 0x10000,
        crc32: 0xEA8D3A70,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfs23e.3c",
        size: 0x10000,
        crc32: 0x21E7D1C7,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfs21e.4a",
        size: 0x10000,
        crc32: 0xE0D3F410,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfs24e.4c",
        size: 0x10000,
        crc32: 0xBCD20105,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E165: &[RomEntry] = &[RomEntry {
    name: "sf.14e",
    size: 0x1000,
    crc32: 0x6588891F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E166: &[RomEntry] = &[
    RomEntry {
        name: "5.bin",
        size: 0x80000,
        crc32: 0xC3A6ED28,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x80000,
        crc32: 0x28729335,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x40000,
        crc32: 0x1B526D73,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.bin",
        size: 0x40000,
        crc32: 0x73C99709,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
];
static E167: &[RomEntry] = &[
    RomEntry {
        name: "bnh-01.bin",
        size: 0x80000,
        crc32: 0xFFBC3BDD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bnh-02.bin",
        size: 0x80000,
        crc32: 0x40E58D52,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bnh-03.bin",
        size: 0x80000,
        crc32: 0x58F92CAD,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bnh-04.bin",
        size: 0x80000,
        crc32: 0x284EEA8A,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bnh-05.bin",
        size: 0x80000,
        crc32: 0xD02719B7,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bnh-06.bin",
        size: 0x80000,
        crc32: 0xD9D43B55,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bnh-07.bin",
        size: 0x80000,
        crc32: 0x03B7900D,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bnh-08.bin",
        size: 0x80000,
        crc32: 0x327B8DA8,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
];
static E168: &[RomEntry] = &[RomEntry {
    name: "1.bin",
    size: 0x40000,
    crc32: 0xAED2F4BD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E169: &[RomEntry] = &[
    RomEntry {
        name: "3.ic173",
        size: 0x40000,
        crc32: 0xC9C6E720,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.ic172",
        size: 0x40000,
        crc32: 0x7FD91118,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.ic175",
        size: 0x40000,
        crc32: 0x1EB91343,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.ic176",
        size: 0x40000,
        crc32: 0xAF352703,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E170: &[RomEntry] = &[
    RomEntry {
        name: "kr_gfx1.rom",
        size: 0x80000,
        crc32: 0x9E36C1A4,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "kr_gfx3.rom",
        size: 0x80000,
        crc32: 0xC5832CAE,
        offset: 0x80000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "kr_gfx2.rom",
        size: 0x80000,
        crc32: 0xF095BE2D,
        offset: 0x100000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "kr_gfx4.rom",
        size: 0x80000,
        crc32: 0x179DFD96,
        offset: 0x180000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "kr_gfx5.rom",
        size: 0x80000,
        crc32: 0x1F4298D2,
        offset: 0x200000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "kr_gfx7.rom",
        size: 0x80000,
        crc32: 0x37FA8751,
        offset: 0x280000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "kr_gfx6.rom",
        size: 0x80000,
        crc32: 0x0200BC3D,
        offset: 0x300000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "kr_gfx8.rom",
        size: 0x80000,
        crc32: 0x0BB2B4E7,
        offset: 0x380000,
        flags: RomFlags::BAD_DUMP,
    },
];
static E171: &[RomEntry] = &[RomEntry {
    name: "1.ic26",
    size: 0x40000,
    crc32: 0xBD6F9CC1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E172: &[RomEntry] = &[
    RomEntry {
        name: "5.bin",
        size: 0x80000,
        crc32: 0xB818272C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x80000,
        crc32: 0xB0B9A4C2,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E173: &[RomEntry] = &[
    RomEntry {
        name: "svr-01.bin",
        size: 0x80000,
        crc32: 0xB08DC61F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "svr-02.bin",
        size: 0x80000,
        crc32: 0xCCA262AA,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "svr-03.bin",
        size: 0x80000,
        crc32: 0x1FE7056C,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "svr-04.bin",
        size: 0x80000,
        crc32: 0xB29CE7CF,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "svr-05.bin",
        size: 0x80000,
        crc32: 0x1C774671,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "svr-06.bin",
        size: 0x80000,
        crc32: 0x05463AA3,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "svr-07.bin",
        size: 0x80000,
        crc32: 0x87944AAA,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "svr-08.bin",
        size: 0x80000,
        crc32: 0xAA9D82FB,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
];
static E174: &[RomEntry] = &[RomEntry {
    name: "pf1-2-sg076.bin",
    size: 0x100000,
    crc32: 0x1D15BC7A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E175: &[RomEntry] = &[
    RomEntry {
        name: "pf4-sg072.bin",
        size: 0x100000,
        crc32: 0x16289710,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf7-sg103.bin",
        size: 0x100000,
        crc32: 0xFB78022E,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf5-sg095.bin",
        size: 0x100000,
        crc32: 0x0A6BE48B,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf8-sg101.bin",
        size: 0x100000,
        crc32: 0x6258C7CF,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf6-sg068.bin",
        size: 0x100000,
        crc32: 0x9B5B09D7,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf9-sh001.bin",
        size: 0x100000,
        crc32: 0x9F25090E,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
];
static E176: &[RomEntry] = &[RomEntry {
    name: "3snd.ic28",
    size: 0x20000,
    crc32: 0xD5BEE9CC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E177: &[RomEntry] = &[
    RomEntry {
        name: "2.bin",
        size: 0x80000,
        crc32: 0x42809E5A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.bin",
        size: 0x80000,
        crc32: 0xE58DB26C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E178: &[RomEntry] = &[
    RomEntry {
        name: "5.bin",
        size: 0x80000,
        crc32: 0x47FAB9ED,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x80000,
        crc32: 0xB8C39D56,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x80000,
        crc32: 0x6E8C98D8,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.bin",
        size: 0x80000,
        crc32: 0x672D4F85,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x80000,
        crc32: 0x69D7B06B,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x80000,
        crc32: 0xDED88F5F,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x80000,
        crc32: 0x8C2FCA3C,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x80000,
        crc32: 0x26F09D38,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x80000,
        crc32: 0xB6215991,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.bin",
        size: 0x80000,
        crc32: 0xB6A71ED7,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x80000,
        crc32: 0x971903FA,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x80000,
        crc32: 0x00983914,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
];
static E179: &[RomEntry] = &[RomEntry {
    name: "3.bin",
    size: 0x20000,
    crc32: 0x17D5BA8A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E180: &[RomEntry] = &[
    RomEntry {
        name: "3.ic171",
        size: 0x80000,
        crc32: 0xA2355D90,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.ic171",
        size: 0x80000,
        crc32: 0xC6F86E84,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.ic171",
        size: 0x20000,
        crc32: 0x74844192,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.ic171",
        size: 0x20000,
        crc32: 0xBD98FF15,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
];
static E181: &[RomEntry] = &[
    RomEntry {
        name: "pf4-sg072.ic90",
        size: 0x100000,
        crc32: 0x446575C7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf7-sg103.ic88",
        size: 0x100000,
        crc32: 0xFB78022E,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf5-sg063.ic91",
        size: 0x100000,
        crc32: 0x0A6BE48B,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf8-sg101.ic93",
        size: 0x100000,
        crc32: 0x6258C7CF,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf6-sg070.ic86",
        size: 0x100000,
        crc32: 0x9B5B09D7,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf9-sh001.ic84",
        size: 0x100000,
        crc32: 0x9F25090E,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
];
static E182: &[RomEntry] = &[RomEntry {
    name: "3.ic28",
    size: 0x20000,
    crc32: 0xD5BEE9CC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E183: &[RomEntry] = &[
    RomEntry {
        name: "3.ic172",
        size: 0x80000,
        crc32: 0x11B5FE98,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.ic171",
        size: 0x80000,
        crc32: 0x6D948623,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.ic176",
        size: 0x20000,
        crc32: 0x1073B7B6,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.ic175",
        size: 0x20000,
        crc32: 0x924C6CE2,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
];
static E184: &[RomEntry] = &[
    RomEntry {
        name: "7.ic90",
        size: 0x80000,
        crc32: 0x896EAF48,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.ic88",
        size: 0x80000,
        crc32: 0xEF3F5BE8,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.ic89",
        size: 0x80000,
        crc32: 0x305DD72A,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.ic87",
        size: 0x80000,
        crc32: 0xE57F6DB9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.ic91",
        size: 0x80000,
        crc32: 0x054CD5C4,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.ic93",
        size: 0x80000,
        crc32: 0x818CA33D,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.ic92",
        size: 0x80000,
        crc32: 0x87E069E8,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.ic94",
        size: 0x80000,
        crc32: 0x5DFB44D1,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.ic86",
        size: 0x80000,
        crc32: 0x34BBB3FA,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.ic84",
        size: 0x80000,
        crc32: 0xCEA6D1D6,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.ic85",
        size: 0x80000,
        crc32: 0x7D9F1A67,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.ic83",
        size: 0x80000,
        crc32: 0x91A9A05D,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
];
static E185: &[RomEntry] = &[RomEntry {
    name: "5.ic26",
    size: 0x20000,
    crc32: 0x17D5BA8A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E186: &[RomEntry] = &[
    RomEntry {
        name: "3.ic172",
        size: 0x80000,
        crc32: 0x30848E16,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.ic171",
        size: 0x80000,
        crc32: 0x6D948623,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.ic176",
        size: 0x20000,
        crc32: 0x1073B7B6,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.ic175",
        size: 0x20000,
        crc32: 0x924C6CE2,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
];
static E187: &[RomEntry] = &[
    RomEntry {
        name: "3.ic172",
        size: 0x80000,
        crc32: 0x11B5FE98,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.ic171",
        size: 0x80000,
        crc32: 0x43E85F2C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.ic176",
        size: 0x20000,
        crc32: 0x1073B7B6,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.ic175",
        size: 0x20000,
        crc32: 0x924C6CE2,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
];
static E188: &[RomEntry] = &[
    RomEntry {
        name: "10.ic90",
        size: 0x80000,
        crc32: 0x896EAF48,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.ic88",
        size: 0x80000,
        crc32: 0xEF3F5BE8,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.ic89",
        size: 0x80000,
        crc32: 0x305DD72A,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.ic87",
        size: 0x80000,
        crc32: 0xE57F6DB9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.ic91",
        size: 0x80000,
        crc32: 0x054CD5C4,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.ic93",
        size: 0x80000,
        crc32: 0x818CA33D,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.ic92",
        size: 0x80000,
        crc32: 0x87E069E8,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.ic94",
        size: 0x80000,
        crc32: 0x5DFB44D1,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.ic86",
        size: 0x80000,
        crc32: 0x34BBB3FA,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.ic84",
        size: 0x80000,
        crc32: 0xCEA6D1D6,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.ic85",
        size: 0x80000,
        crc32: 0x7D9F1A67,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.ic83",
        size: 0x80000,
        crc32: 0x91A9A05D,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
];
static E189: &[RomEntry] = &[RomEntry {
    name: "1.ic26",
    size: 0x20000,
    crc32: 0x17D5BA8A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E190: &[RomEntry] = &[
    RomEntry {
        name: "pf4-sh058.ic90",
        size: 0x100000,
        crc32: 0x446575C7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf7-sh072.ic88",
        size: 0x100000,
        crc32: 0xFB78022E,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf5-sh036.ic91",
        size: 0x100000,
        crc32: 0x0A6BE48B,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf8-sh074.ic93",
        size: 0x100000,
        crc32: 0x6258C7CF,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf6-sh071.ic86",
        size: 0x100000,
        crc32: 0x9B5B09D7,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf9-sh065.ic84",
        size: 0x100000,
        crc32: 0x9F25090E,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
];
static E191: &[RomEntry] = &[
    RomEntry {
        name: "3.ic172",
        size: 0x80000,
        crc32: 0x5301B41F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.ic171",
        size: 0x80000,
        crc32: 0xC1C803F6,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.ic176",
        size: 0x20000,
        crc32: 0x1073B7B6,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.ic175",
        size: 0x20000,
        crc32: 0x924C6CE2,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
];
static E192: &[RomEntry] = &[
    RomEntry {
        name: "3.mdta",
        size: 0x80000,
        crc32: 0x9F544EF4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.mdta",
        size: 0x80000,
        crc32: 0xD76D6621,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.mdta",
        size: 0x20000,
        crc32: 0x74844192,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.mdta",
        size: 0x20000,
        crc32: 0xBD98FF15,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
];
static E193: &[RomEntry] = &[
    RomEntry {
        name: "pf4 sh058.ic89",
        size: 0x100000,
        crc32: 0x16289710,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf7 sh072.ic92",
        size: 0x100000,
        crc32: 0xFB78022E,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf5 sh036.ic90",
        size: 0x100000,
        crc32: 0x0A6BE48B,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf8 sh074.ic93",
        size: 0x100000,
        crc32: 0x6258C7CF,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf6 sh070.ic88",
        size: 0x100000,
        crc32: 0x9B5B09D7,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf9 sh001.ic91",
        size: 0x100000,
        crc32: 0x9F25090E,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
];
static E194: &[RomEntry] = &[RomEntry {
    name: "1.ic28",
    size: 0x20000,
    crc32: 0xD5BEE9CC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E195: &[RomEntry] = &[
    RomEntry {
        name: "3.ic172",
        size: 0x80000,
        crc32: 0x0BDB9DA2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.ic171",
        size: 0x80000,
        crc32: 0xD88ABBCE,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.ic176",
        size: 0x20000,
        crc32: 0x74844192,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.ic175",
        size: 0x20000,
        crc32: 0xBD98FF15,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
];
static E196: &[RomEntry] = &[RomEntry {
    name: "5.ic28",
    size: 0x20000,
    crc32: 0xD5BEE9CC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E197: &[RomEntry] = &[
    RomEntry {
        name: "caw2.bin",
        size: 0x80000,
        crc32: 0x8125D3F0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "caw1.bin",
        size: 0x80000,
        crc32: 0xB19B10CE,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E198: &[RomEntry] = &[
    RomEntry {
        name: "caw7.bin",
        size: 0x80000,
        crc32: 0xA045C689,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "caw6.bin",
        size: 0x80000,
        crc32: 0x61192F7C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "caw5.bin",
        size: 0x80000,
        crc32: 0x30DD78DB,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "caw4.bin",
        size: 0x80000,
        crc32: 0x4937FC41,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E199: &[RomEntry] = &[RomEntry {
    name: "caw3.bin",
    size: 0x20000,
    crc32: 0xFFE16CDC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E200: &[RomEntry] = &[
    RomEntry { name: "8.8", size: 0x20000, crc32: 0xF655708C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "4.4",
        size: 0x20000,
        crc32: 0xA02FB5AA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.7",
        size: 0x20000,
        crc32: 0x8C6C7430,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.3",
        size: 0x20000,
        crc32: 0xF585BF2C,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.6",
        size: 0x20000,
        crc32: 0x5FDA906E,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.2",
        size: 0x20000,
        crc32: 0x736C1835,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.5",
        size: 0x20000,
        crc32: 0x76458083,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.1",
        size: 0x20000,
        crc32: 0xD3523F34,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static E201: &[RomEntry] = &[
    RomEntry {
        name: "17.17",
        size: 0x20000,
        crc32: 0x0B538062,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "19.19",
        size: 0x20000,
        crc32: 0x3AD62311,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "21.21",
        size: 0x20000,
        crc32: 0x1B872A98,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "23.23",
        size: 0x20000,
        crc32: 0xAD49EECD,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.9",
        size: 0x20000,
        crc32: 0x8CD4DF5B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.11",
        size: 0x20000,
        crc32: 0xBF14418A,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.13",
        size: 0x20000,
        crc32: 0xCEF1AAB8,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.15",
        size: 0x20000,
        crc32: 0x397725DC,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "18.18",
        size: 0x20000,
        crc32: 0x9B14F7ED,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "20.20",
        size: 0x20000,
        crc32: 0x59BCC1BB,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.22",
        size: 0x20000,
        crc32: 0x23DC647A,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "24.24",
        size: 0x20000,
        crc32: 0xEDA9FA6B,
        offset: 0x160000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.10",
        size: 0x20000,
        crc32: 0x17174249,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.12",
        size: 0x20000,
        crc32: 0x490440B2,
        offset: 0x1A0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.14",
        size: 0x20000,
        crc32: 0x344A8270,
        offset: 0x1C0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.16",
        size: 0x20000,
        crc32: 0xB991AD91,
        offset: 0x1E0000,
        flags: RomFlags::NONE,
    },
];
static E202: &[RomEntry] = &[RomEntry {
    name: "5.a",
    size: 0x20000,
    crc32: 0xFFE16CDC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E203: &[RomEntry] = &[
    RomEntry {
        name: "9.bin",
        size: 0x20000,
        crc32: 0xC6854C91,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x20000,
        crc32: 0x77F7C2B3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x20000,
        crc32: 0x1895B3DF,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x20000,
        crc32: 0xBBD411EE,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x20000,
        crc32: 0x5B23EBF2,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x20000,
        crc32: 0xABA2AEBE,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x20000,
        crc32: 0xD4BF37F6,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.bin",
        size: 0x20000,
        crc32: 0x07AC8F43,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static E204: &[RomEntry] = &[RomEntry {
    name: "1.bin",
    size: 0x20000,
    crc32: 0x5B276C14,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E205: &[RomEntry] = &[
    RomEntry {
        name: "18.bin",
        size: 0x20000,
        crc32: 0xF1EEE6D9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "20.bin",
        size: 0x20000,
        crc32: 0x675F4537,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.bin",
        size: 0x20000,
        crc32: 0xDB8A32AC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "24.bin",
        size: 0x20000,
        crc32: 0xF4113E57,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x20000,
        crc32: 0xD478853E,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x20000,
        crc32: 0x25055642,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.bin",
        size: 0x20000,
        crc32: 0xB77D0328,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.bin",
        size: 0x20000,
        crc32: 0xEA111A79,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "19.bin",
        size: 0x20000,
        crc32: 0xB3AA1F48,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "21.bin",
        size: 0x20000,
        crc32: 0x04D175C9,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "23.bin",
        size: 0x20000,
        crc32: 0xE592BA4F,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "25.bin",
        size: 0x20000,
        crc32: 0xB89A740F,
        offset: 0x160000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x20000,
        crc32: 0xD4457A60,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x20000,
        crc32: 0x3B26A37D,
        offset: 0x1A0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x20000,
        crc32: 0x6D837E09,
        offset: 0x1C0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.bin",
        size: 0x20000,
        crc32: 0xC59A4D6C,
        offset: 0x1E0000,
        flags: RomFlags::NONE,
    },
];
static E206: &[RomEntry] = &[
    RomEntry {
        name: "fg-e.bin",
        size: 0x80000,
        crc32: 0xF8CCF27E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-f.bin",
        size: 0x80000,
        crc32: 0xD96C76B2,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E207: &[RomEntry] = &[RomEntry {
    name: "ff1.bin",
    size: 0x20000,
    crc32: 0x5B276C14,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E208: &[RomEntry] = &[
    RomEntry {
        name: "fg-d.bin",
        size: 0x80000,
        crc32: 0x4303F863,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-c.bin",
        size: 0x80000,
        crc32: 0xD1DFCD2D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-b.bin",
        size: 0x80000,
        crc32: 0x22F2C097,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-a.bin",
        size: 0x80000,
        crc32: 0x16A89B2C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E209: &[RomEntry] = &[
    RomEntry {
        name: "18.bin",
        size: 0x20000,
        crc32: 0xF1EEE6D9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "20.bin",
        size: 0x20000,
        crc32: 0x675F4537,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.bin",
        size: 0x20000,
        crc32: 0xDB8A32AC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "24.bin",
        size: 0x20000,
        crc32: 0xF4113E57,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x20000,
        crc32: 0xD478853E,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x20000,
        crc32: 0x25055642,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.bin",
        size: 0x20000,
        crc32: 0xB77D0328,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.bin",
        size: 0x20000,
        crc32: 0xEA111A79,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-19.bin",
        size: 0x20000,
        crc32: 0x7BC03747,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-21.bin",
        size: 0x20000,
        crc32: 0x0C248E2B,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-23.bin",
        size: 0x20000,
        crc32: 0x53949D0E,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-25.bin",
        size: 0x20000,
        crc32: 0x8D34A67D,
        offset: 0x160000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x20000,
        crc32: 0xD4457A60,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x20000,
        crc32: 0x3B26A37D,
        offset: 0x1A0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x20000,
        crc32: 0x6D837E09,
        offset: 0x1C0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.bin",
        size: 0x20000,
        crc32: 0xC59A4D6C,
        offset: 0x1E0000,
        flags: RomFlags::NONE,
    },
];
static E210: &[RomEntry] = &[
    RomEntry {
        name: "3.ic172",
        size: 0x80000,
        crc32: 0x036DD74C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.ic171",
        size: 0x80000,
        crc32: 0x3E4B7295,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E211: &[RomEntry] = &[RomEntry {
    name: "1.ic28",
    size: 0x10000,
    crc32: 0x01CAE60C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E212: &[RomEntry] = &[
    RomEntry {
        name: "cp.ic90",
        size: 0x80000,
        crc32: 0xE3B8589E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dp.ic89",
        size: 0x80000,
        crc32: 0x3EEC9580,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ap.ic88",
        size: 0x80000,
        crc32: 0xFDF5F163,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp.ic87",
        size: 0x80000,
        crc32: 0x4E1C52B7,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ci.ic91",
        size: 0x80000,
        crc32: 0x22228BC5,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di.ic92",
        size: 0x80000,
        crc32: 0xAB031763,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ai.ic93",
        size: 0x80000,
        crc32: 0xCFFBF4BE,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bi.ic94",
        size: 0x80000,
        crc32: 0x4A1B43FE,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
];
static E213: &[RomEntry] = &[RomEntry {
    name: "2.ic19",
    size: 0x40000,
    crc32: 0xA2DB1575,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E214: &[RomEntry] = &[
    RomEntry {
        name: "1-prg-27c4001.bin",
        size: 0x80000,
        crc32: 0x8938A029,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2-prg-27c4001.bin",
        size: 0x80000,
        crc32: 0x7D5B8A97,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E215: &[RomEntry] = &[
    RomEntry {
        name: "g4.bin",
        size: 0x80000,
        crc32: 0x11493E55,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g3.bin",
        size: 0x80000,
        crc32: 0xFEDA0F8B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g2.bin",
        size: 0x80000,
        crc32: 0x745F0EBA,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g1.bin",
        size: 0x80000,
        crc32: 0x8069026F,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E216: &[RomEntry] = &[RomEntry {
    name: "4-snd-z80-27c512.bin",
    size: 0x10000,
    crc32: 0x4D4255B7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E217: &[RomEntry] = &[RomEntry {
    name: "3-snd-27c208.bin",
    size: 0x40000,
    crc32: 0xA0C3DE92,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E218: &[RomEntry] = &[
    RomEntry {
        name: "sgyxz_prg1.bin",
        size: 0x80000,
        crc32: 0xD8511929,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sgyxz_prg2.bin",
        size: 0x80000,
        crc32: 0x95429C83,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E219: &[RomEntry] = &[
    RomEntry {
        name: "sgyxz_gfx1.bin",
        size: 0x200000,
        crc32: 0xA60BE9F6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sgyxz_gfx2.bin",
        size: 0x200000,
        crc32: 0x6AD9D048,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static E220: &[RomEntry] = &[RomEntry {
    name: "sgyxz_snd2.bin",
    size: 0x10000,
    crc32: 0x210C376F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E221: &[RomEntry] = &[RomEntry {
    name: "sgyxz_snd1.bin",
    size: 0x40000,
    crc32: 0xC15AC0F2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E222: &[RomEntry] = &[
    RomEntry {
        name: "5.prg.040",
        size: 0x80000,
        crc32: 0x4D9D2327,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.prg.040",
        size: 0x80000,
        crc32: 0xEF25FE49,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.prg.010",
        size: 0x20000,
        crc32: 0x93EEB161,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.prg.010",
        size: 0x20000,
        crc32: 0xA0751944,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
];
static E223: &[RomEntry] = &[
    RomEntry {
        name: "gfx13.040",
        size: 0x80000,
        crc32: 0x8E8DB215,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx14.040",
        size: 0x80000,
        crc32: 0xF34A7F9D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx15.040",
        size: 0x80000,
        crc32: 0xA5E4F449,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx16.040",
        size: 0x80000,
        crc32: 0x49A3DFC7,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx9.040",
        size: 0x80000,
        crc32: 0xF8F33A0E,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx10.040",
        size: 0x80000,
        crc32: 0x6A060C6C,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx11.040",
        size: 0x80000,
        crc32: 0x13324965,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx12.040",
        size: 0x80000,
        crc32: 0xC29F7B70,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
];
static E224: &[RomEntry] = &[RomEntry {
    name: "sound.512",
    size: 0x10000,
    crc32: 0x210C376F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E225: &[RomEntry] = &[RomEntry {
    name: "sound.020",
    size: 0x40000,
    crc32: 0x672DCB46,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E226: &[RomEntry] = &[
    RomEntry {
        name: "3-f2ab.040",
        size: 0x80000,
        crc32: 0x61FD0A01,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1-9207.040",
        size: 0x80000,
        crc32: 0x7F59E24C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4-d4d2.010",
        size: 0x20000,
        crc32: 0xFE5EEE87,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2-6c41.010",
        size: 0x20000,
        crc32: 0x739379BE,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
];
static E227: &[RomEntry] = &[
    RomEntry {
        name: "5-caf3.040",
        size: 0x80000,
        crc32: 0xC8DCAA95,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6-034f.040",
        size: 0x80000,
        crc32: 0x1AB0000C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7-b0fa.040",
        size: 0x80000,
        crc32: 0x8425FF6B,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8-a6b7.040",
        size: 0x80000,
        crc32: 0x24CE197B,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9-8a2c.040",
        size: 0x80000,
        crc32: 0x9D20EF9B,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10-7d24.040",
        size: 0x80000,
        crc32: 0x90C93DD2,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11-4171.040",
        size: 0x80000,
        crc32: 0x219FD7E2,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12-f56b.040",
        size: 0x80000,
        crc32: 0xEFC17C9A,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
];
static E228: &[RomEntry] = &[RomEntry {
    name: "3js_09.rom",
    size: 0x10000,
    crc32: 0x21CE044C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E229: &[RomEntry] = &[
    RomEntry {
        name: "3js_18.rom",
        size: 0x20000,
        crc32: 0xAC6E307D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3js_19.rom",
        size: 0x20000,
        crc32: 0x068741DB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E230: &[RomEntry] = &[
    RomEntry { name: "2", size: 0x80000, crc32: 0x2F010023, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "1",
        size: 0x80000,
        crc32: 0x0861DFF3,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4",
        size: 0x10000,
        crc32: 0xAA51E43B,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3",
        size: 0x10000,
        crc32: 0xF7E4F2F0,
        offset: 0x110000,
        flags: RomFlags::NONE,
    },
];
static E231: &[RomEntry] = &[
    RomEntry { name: "14", size: 0x40000, crc32: 0x7CA73780, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "13",
        size: 0x40000,
        crc32: 0x9FB11869,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12",
        size: 0x40000,
        crc32: 0xAFEBA416,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11",
        size: 0x40000,
        crc32: 0x9EEF3507,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10",
        size: 0x40000,
        crc32: 0xEEEC6183,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9",
        size: 0x40000,
        crc32: 0x0E94F718,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8",
        size: 0x40000,
        crc32: 0xC4DDC5B4,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7",
        size: 0x40000,
        crc32: 0x8941CA12,
        offset: 0x1C0000,
        flags: RomFlags::NONE,
    },
];
static E232: &[RomEntry] =
    &[RomEntry { name: "6", size: 0x10000, crc32: 0x7A99446E, offset: 0x0, flags: RomFlags::NONE }];
static E233: &[RomEntry] =
    &[RomEntry { name: "5", size: 0x40000, crc32: 0x1547E595, offset: 0x0, flags: RomFlags::NONE }];
static E234: &[RomEntry] = &[
    RomEntry {
        name: "ce91e-b",
        size: 0x40000,
        crc32: 0x0862386E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ce91e-a",
        size: 0x40000,
        crc32: 0x0C83844D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E235: &[RomEntry] = &[
    RomEntry {
        name: "stt-a",
        size: 0x100000,
        crc32: 0x10A7036D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stt-d",
        size: 0x100000,
        crc32: 0x3580B124,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stt-b",
        size: 0x100000,
        crc32: 0x7A09224E,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stt-e",
        size: 0x100000,
        crc32: 0x382A612C,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stt-c",
        size: 0x100000,
        crc32: 0x11701B8F,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "stt-f",
        size: 0x100000,
        crc32: 0x101A0B72,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.stt",
        size: 0x20000,
        crc32: 0xA505621E,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.stt",
        size: 0x20000,
        crc32: 0xDE6271FB,
        offset: 0x620000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.stt",
        size: 0x20000,
        crc32: 0x23775344,
        offset: 0x640000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.stt",
        size: 0x20000,
        crc32: 0x81C9550F,
        offset: 0x660000,
        flags: RomFlags::NONE,
    },
];
static E236: &[RomEntry] = &[RomEntry {
    name: "3.stt",
    size: 0x10000,
    crc32: 0xA4823A1B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E237: &[RomEntry] = &[RomEntry {
    name: "4.stt",
    size: 0x10000,
    crc32: 0x13EA1C44,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E238: &[RomEntry] = &[
    RomEntry {
        name: "2.stt",
        size: 0x20000,
        crc32: 0x7F162009,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.stt",
        size: 0x20000,
        crc32: 0xBEADE53F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E239: &[RomEntry] = &[
    RomEntry {
        name: "5.amf",
        size: 0x80000,
        crc32: 0x03991FBA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.amf",
        size: 0x80000,
        crc32: 0x39F15A1E,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E240: &[RomEntry] = &[
    RomEntry {
        name: "y.c.e.c m.k.r-001",
        size: 0x100000,
        crc32: 0xA258DE13,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "y.c.e.c m.k.r-003",
        size: 0x100000,
        crc32: 0xC781BF87,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "y.c.e.c m.k.r-002",
        size: 0x100000,
        crc32: 0x5726CAB8,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "y.c.e.c d.w.c-011",
        size: 0x100000,
        crc32: 0xBC90C12F,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "y.c.e.c d.w.c-012",
        size: 0x100000,
        crc32: 0x187667CC,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "y.c.e.c d.w.c-013",
        size: 0x100000,
        crc32: 0x5B585071,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.amf",
        size: 0x20000,
        crc32: 0x3A85A275,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.amf",
        size: 0x20000,
        crc32: 0x9156472F,
        offset: 0x620000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.amf",
        size: 0x20000,
        crc32: 0xECDB083B,
        offset: 0x640000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.amf",
        size: 0x20000,
        crc32: 0x8FEA8384,
        offset: 0x660000,
        flags: RomFlags::NONE,
    },
];
static E241: &[RomEntry] = &[RomEntry {
    name: "3.amf",
    size: 0x10000,
    crc32: 0xA4823A1B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E242: &[RomEntry] = &[RomEntry {
    name: "7.amf",
    size: 0x10000,
    crc32: 0x13EA1C44,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E243: &[RomEntry] = &[
    RomEntry {
        name: "2.amf",
        size: 0x20000,
        crc32: 0x7F162009,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.amf",
        size: 0x20000,
        crc32: 0xBEADE53F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E244: &[RomEntry] = &[
    RomEntry {
        name: "tk2=ch=_23.8f",
        size: 0x80000,
        crc32: 0x4E0B8DEE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tk2=ch=_22.7f",
        size: 0x80000,
        crc32: 0xD0937A8D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E245: &[RomEntry] = &[
    RomEntry {
        name: "tk2-1m.3a",
        size: 0x80000,
        crc32: 0x0D9CB9BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tk2-3m.5a",
        size: 0x80000,
        crc32: 0x45227027,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tk2-2m.4a",
        size: 0x80000,
        crc32: 0xC5CA2460,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tk2-4m.6a",
        size: 0x80000,
        crc32: 0xE349551C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tk2=ch=_05.7a",
        size: 0x80000,
        crc32: 0xE4A44D53,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tk2=ch=_06.8a",
        size: 0x80000,
        crc32: 0x58066BA8,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tk2=ch=_07.9a",
        size: 0x80000,
        crc32: 0xCC9006C9,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tk2=ch=_08.10a",
        size: 0x80000,
        crc32: 0xD4A19A02,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
];
static E246: &[RomEntry] = &[RomEntry {
    name: "tk2_qa.5k",
    size: 0x20000,
    crc32: 0xC9183A0D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E247: &[RomEntry] = &[
    RomEntry {
        name: "tk2-q1.1k",
        size: 0x80000,
        crc32: 0x611268CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tk2-q2.2k",
        size: 0x80000,
        crc32: 0x20F55CA9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tk2-q3.3k",
        size: 0x80000,
        crc32: 0xBFCF6F52,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tk2-q4.4k",
        size: 0x80000,
        crc32: 0x36642E88,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E248: &[RomEntry] = &[
    RomEntry {
        name: "sfach23",
        size: 0x80000,
        crc32: 0x02A1A853,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfza22",
        size: 0x80000,
        crc32: 0x8D9B2480,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfzch21",
        size: 0x80000,
        crc32: 0x5435225D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfza20",
        size: 0x80000,
        crc32: 0x806E8F38,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E249: &[RomEntry] = &[
    RomEntry {
        name: "sfz01",
        size: 0x80000,
        crc32: 0x0DD53E62,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz02",
        size: 0x80000,
        crc32: 0x94C31E3F,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz03",
        size: 0x80000,
        crc32: 0x9584AC85,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz04",
        size: 0x80000,
        crc32: 0xB983624C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz05",
        size: 0x80000,
        crc32: 0x2B47B645,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz06",
        size: 0x80000,
        crc32: 0x74FD9FB1,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz07",
        size: 0x80000,
        crc32: 0xBB2C734D,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz08",
        size: 0x80000,
        crc32: 0x454F7868,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz10",
        size: 0x80000,
        crc32: 0x2A7D675E,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz11",
        size: 0x80000,
        crc32: 0xE35546C8,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz12",
        size: 0x80000,
        crc32: 0xF122693A,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz13",
        size: 0x80000,
        crc32: 0x7CF942C8,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz14",
        size: 0x80000,
        crc32: 0x09038C81,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz15",
        size: 0x80000,
        crc32: 0x1AA17391,
        offset: 0x680000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz16",
        size: 0x80000,
        crc32: 0x19A5ABD6,
        offset: 0x700000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz17",
        size: 0x80000,
        crc32: 0x248B3B73,
        offset: 0x780000,
        flags: RomFlags::NONE,
    },
];
static E250: &[RomEntry] = &[RomEntry {
    name: "sfz09",
    size: 0x10000,
    crc32: 0xC772628B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E251: &[RomEntry] = &[
    RomEntry {
        name: "sfz18",
        size: 0x20000,
        crc32: 0x61022B2D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz19",
        size: 0x20000,
        crc32: 0x3B5886D5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E252: &[RomEntry] = &[
    RomEntry {
        name: "sfzch23",
        size: 0x80000,
        crc32: 0x1140743F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfza22",
        size: 0x80000,
        crc32: 0x8D9B2480,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfzch21",
        size: 0x80000,
        crc32: 0x5435225D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfza20",
        size: 0x80000,
        crc32: 0x806E8F38,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E253: &[RomEntry] = &[
    RomEntry {
        name: "sfz_01.3a",
        size: 0x80000,
        crc32: 0x0DD53E62,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_02.4a",
        size: 0x80000,
        crc32: 0x94C31E3F,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_03.5a",
        size: 0x80000,
        crc32: 0x9584AC85,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_04.6a",
        size: 0x80000,
        crc32: 0xB983624C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_05.7a",
        size: 0x80000,
        crc32: 0x2B47B645,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_06.8a",
        size: 0x80000,
        crc32: 0x74FD9FB1,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_07.9a",
        size: 0x80000,
        crc32: 0xBB2C734D,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_08.10a",
        size: 0x80000,
        crc32: 0x454F7868,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_10.3c",
        size: 0x80000,
        crc32: 0x2A7D675E,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_11.4c",
        size: 0x80000,
        crc32: 0xE35546C8,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_12.5c",
        size: 0x80000,
        crc32: 0xF122693A,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_13.6c",
        size: 0x80000,
        crc32: 0x7CF942C8,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_14.7c",
        size: 0x80000,
        crc32: 0x09038C81,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_15.8c",
        size: 0x80000,
        crc32: 0x1AA17391,
        offset: 0x680000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_16.9c",
        size: 0x80000,
        crc32: 0x19A5ABD6,
        offset: 0x700000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_17.10c",
        size: 0x80000,
        crc32: 0x248B3B73,
        offset: 0x780000,
        flags: RomFlags::NONE,
    },
];
static E254: &[RomEntry] = &[RomEntry {
    name: "sfz_09.12a",
    size: 0x10000,
    crc32: 0xC772628B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E255: &[RomEntry] = &[
    RomEntry {
        name: "sfz_18.11c",
        size: 0x20000,
        crc32: 0x61022B2D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfz_19.12c",
        size: 0x20000,
        crc32: 0x3B5886D5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E256: &[RomEntry] = &[
    RomEntry {
        name: "sfzbch23",
        size: 0x80000,
        crc32: 0x53699F68,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfza22",
        size: 0x80000,
        crc32: 0x8D9B2480,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfzch21",
        size: 0x80000,
        crc32: 0x5435225D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sfza20",
        size: 0x80000,
        crc32: 0x806E8F38,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E257: &[RomEntry] = &[
    RomEntry {
        name: "knm_23.8f",
        size: 0x80000,
        crc32: 0xF8368900,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_21.6f",
        size: 0x80000,
        crc32: 0xA8025E91,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E258: &[RomEntry] = &[
    RomEntry {
        name: "knm_01.3a",
        size: 0x80000,
        crc32: 0x923F0C0C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_02.4a",
        size: 0x80000,
        crc32: 0xFA694F67,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_03.5a",
        size: 0x80000,
        crc32: 0xAF7AF02C,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_04.6a",
        size: 0x80000,
        crc32: 0x607A9AF4,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_05.7a",
        size: 0x80000,
        crc32: 0xD877EEE9,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_06.8a",
        size: 0x80000,
        crc32: 0x8821A281,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_07.9a",
        size: 0x80000,
        crc32: 0x00306D09,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_08.10a",
        size: 0x80000,
        crc32: 0x4A329D16,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_10.3c",
        size: 0x80000,
        crc32: 0xCA93A942,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_11.4c",
        size: 0x80000,
        crc32: 0xA91F3091,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_12.5c",
        size: 0x80000,
        crc32: 0x5DA8303A,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_13.6c",
        size: 0x80000,
        crc32: 0x889BB671,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
];
static E259: &[RomEntry] = &[RomEntry {
    name: "knm_09.12a",
    size: 0x20000,
    crc32: 0x15394DD7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E260: &[RomEntry] = &[
    RomEntry {
        name: "knm_18.11c",
        size: 0x20000,
        crc32: 0x9E3E4773,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knm_19.12c",
        size: 0x20000,
        crc32: 0xD6C4047F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E261: &[RomEntry] = &[RomEntry {
    name: "kensei_mogura_ver1.0.u2",
    size: 0x8000,
    crc32: 0x725CFCFC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static O0: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
];
static O1: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear }];
static O2: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x60000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0xA0000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xE0000, len: 0x20000, mode: ChunkMode::Linear },
];
static O3: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x3, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x2, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte32 },
];
static O4: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x100, mode: ChunkMode::Linear }];
static O5: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear }];
static O6: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
];
static O7: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x30000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x50000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x60000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0x70000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x90000, dst_off: 0x90000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0xA0000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xB0000, dst_off: 0xB0000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xD0000, dst_off: 0xD0000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xE0000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xF0000, dst_off: 0xF0000, len: 0x10000, mode: ChunkMode::Linear },
];
static O8: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x2, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x3, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40002, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0x40003, len: 0x10000, mode: ChunkMode::Byte32 },
];
static O9: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x1000, mode: ChunkMode::Linear }];
static O10: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x30000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x50000, len: 0x10000, mode: ChunkMode::Linear },
];
static O11: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x3, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x2, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte32 },
];
static O12: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
];
static O13: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x2, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x3, len: 0x10000, mode: ChunkMode::Byte32 },
];
static O14: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x30000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x10000, len: 0x10000, mode: ChunkMode::Linear },
];
static O15: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte16 },
];
static O16: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x2, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x3, len: 0x20000, mode: ChunkMode::Byte32 },
];
static O17: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
];
static O18: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Linear }];
static O19: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte16 },
];
static O20: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x2, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x40002, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x3, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0x40003, len: 0x10000, mode: ChunkMode::Byte32 },
];
static O21: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
];
static O22: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x60001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0x60000, len: 0x10000, mode: ChunkMode::Byte16 },
];
static O23: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
];
static O24: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x2, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x40002, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x3, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x40003, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte32 },
];
static O25: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Linear }];
static O26: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Word16Swap }];
static O27: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x20000, mode: ChunkMode::Linear },
];
static O28: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte16 },
];
static O29: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x8000, mode: ChunkMode::Linear },
];
static O30: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x18000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x28000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x30000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x38000, dst_off: 0x38000, len: 0x8000, mode: ChunkMode::Linear },
];
static O31: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x3, len: 0x8000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x20003, len: 0x8000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x2, len: 0x8000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x20002, len: 0x8000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x20001, len: 0x8000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x38000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Byte32 },
];
static O32: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x4000, mode: ChunkMode::Linear }];
static O33: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x60000, len: 0x20000, mode: ChunkMode::Linear },
];
static O34: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x60000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0xA0000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xE0000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x120000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x140000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x160000, dst_off: 0x160000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x180000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x1A0000, dst_off: 0x1A0000, len: 0x20000, mode: ChunkMode::Linear },
];
static O35: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x30000, len: 0x10000, mode: ChunkMode::Linear },
];
static O36: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x100, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x100, dst_off: 0x100, len: 0x100, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x200, dst_off: 0x200, len: 0x100, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x300, dst_off: 0x300, len: 0x20, mode: ChunkMode::Linear },
];
static O37: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x4000, dst_off: 0x0, len: 0x4000, mode: ChunkMode::Linear },
];
static O38: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x30000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x50000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0xE0000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0xF0000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x100000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x90000, dst_off: 0x110000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x120000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xB0000, dst_off: 0x130000, len: 0x10000, mode: ChunkMode::Linear },
];
static O39: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x0, len: 0x4000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x124000, dst_off: 0x18000, len: 0x4000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x160000, dst_off: 0x1, len: 0x4000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x164000, dst_off: 0x18001, len: 0x4000, mode: ChunkMode::Byte16 },
];
static O40: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x4, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x5, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x2, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x6, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x3, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x1C0000, dst_off: 0x7, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x200000, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x240000, dst_off: 0x200004, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x200001, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x2C0000, dst_off: 0x200005, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x200002, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x340000, dst_off: 0x200006, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x200003, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x3C0000, dst_off: 0x200007, len: 0x40000, mode: ChunkMode::Byte64 },
];
static O41: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x10000, len: 0x40000, mode: ChunkMode::Linear },
];
static O42: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80001, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x80000, len: 0x40000, mode: ChunkMode::Byte16 },
];
static O43: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x2, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x4, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x6, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x200002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x200004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x200006, len: 0x80000, mode: ChunkMode::Word64 },
];
static O44: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte16 },
];
static O45: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x100000, mode: ChunkMode::Word16Swap }];
static O46: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x100000, mode: ChunkMode::Word32 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x2, len: 0x100000, mode: ChunkMode::Word32 },
    RegionOp::Chunk {
        src_off: 0x200000,
        dst_off: 0x200000,
        len: 0x100000,
        mode: ChunkMode::Word32,
    },
    RegionOp::Chunk {
        src_off: 0x300000,
        dst_off: 0x200002,
        len: 0x100000,
        mode: ChunkMode::Word32,
    },
    RegionOp::Chunk {
        src_off: 0x400000,
        dst_off: 0x400000,
        len: 0x100000,
        mode: ChunkMode::Word32,
    },
    RegionOp::Chunk {
        src_off: 0x500000,
        dst_off: 0x400002,
        len: 0x100000,
        mode: ChunkMode::Word32,
    },
];
static O47: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x10000, len: 0x20000, mode: ChunkMode::Linear },
];
static O48: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x2, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x4, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x6, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x200002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x200004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x200006, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x400000, dst_off: 0x400000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x480000, dst_off: 0x400002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x500000, dst_off: 0x400004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x580000, dst_off: 0x400006, len: 0x80000, mode: ChunkMode::Word64 },
];
static O49: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte16 },
];
static O50: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x2, len: 0x80000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x3, len: 0x80000, mode: ChunkMode::Byte32 },
];
static O51: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xC0001, len: 0x20000, mode: ChunkMode::Byte16 },
];
static O52: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x2, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x3, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x80002, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0x80003, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x100002, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x160000, dst_off: 0x100003, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x180000, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x1A0000, dst_off: 0x180001, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x1C0000, dst_off: 0x180002, len: 0x20000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x1E0000, dst_off: 0x180003, len: 0x20000, mode: ChunkMode::Byte32 },
];
static O53: &[RegionOp] =
    &[RegionOp::Copy { src_region: "gfx", src_off: 0x0, dst_off: 0x0, len: 0x8000 }];
static O54: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
];
static O55: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x2, len: 0x80000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x3, len: 0x80000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x4, len: 0x80000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x5, len: 0x80000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x6, len: 0x80000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x7, len: 0x80000, mode: ChunkMode::Byte64 },
];
static O56: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte16 },
];
static O57: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x4, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x5, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x6, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x2, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x7, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x1C0000, dst_off: 0x3, len: 0x40000, mode: ChunkMode::Byte64 },
];
static O58: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0xC0001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xC0000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Fill { dst_off: 0x708DA, len: 0x4, val: 0xFF },
    RegionOp::Fill { dst_off: 0xF11EA, len: 0x1, val: 0x60 },
    RegionOp::Fill { dst_off: 0x7, len: 0x1, val: 0xA2 },
    RegionOp::Fill { dst_off: 0x2448, len: 0x1, val: 0x07 },
];
static O59: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x4, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x200004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x2, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x6, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x200002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x200006, len: 0x80000, mode: ChunkMode::Word64 },
];
static O60: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x8000, len: 0x10000, mode: ChunkMode::Linear },
];
static O61: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x2, len: 0x80000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x3, len: 0x80000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x200001, len: 0x80000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x200002, len: 0x80000, mode: ChunkMode::Byte32 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x200003, len: 0x80000, mode: ChunkMode::Byte32 },
];
static O62: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x110000, dst_off: 0x100001, len: 0x10000, mode: ChunkMode::Byte16 },
];
static O63: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x2, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x3, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x4, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x5, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x6, len: 0x40000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x1C0000, dst_off: 0x7, len: 0x40000, mode: ChunkMode::Byte64 },
];
static O64: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x80000, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x80001, len: 0x40000, mode: ChunkMode::Byte16 },
];
static O65: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x2, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x4, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x6, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x200002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x200004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x200006, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x400000, dst_off: 0x400000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x480000, dst_off: 0x400002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x500000, dst_off: 0x400004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x580000, dst_off: 0x400006, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x600000, dst_off: 0x400000, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x610000, dst_off: 0x400004, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x620000, dst_off: 0x400002, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x630000, dst_off: 0x400006, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x640000, dst_off: 0x400001, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x650000, dst_off: 0x400005, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x660000, dst_off: 0x400003, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x670000, dst_off: 0x400007, len: 0x10000, mode: ChunkMode::Byte64 },
];
static O66: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x4, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x2, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x6, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x200004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x200002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x200006, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x400000, dst_off: 0x400000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x480000, dst_off: 0x400004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x500000, dst_off: 0x400002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x580000, dst_off: 0x400006, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x600000, dst_off: 0x400000, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x610000, dst_off: 0x400004, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x620000, dst_off: 0x400002, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x630000, dst_off: 0x400006, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x640000, dst_off: 0x400001, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x650000, dst_off: 0x400005, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x660000, dst_off: 0x400003, len: 0x10000, mode: ChunkMode::Byte64 },
    RegionOp::Chunk { src_off: 0x670000, dst_off: 0x400007, len: 0x10000, mode: ChunkMode::Byte64 },
];
static O67: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Word16Swap },
    RegionOp::Chunk {
        src_off: 0x80000,
        dst_off: 0x80000,
        len: 0x80000,
        mode: ChunkMode::Word16Swap,
    },
];
static O68: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x18000, mode: ChunkMode::Linear },
];
static O69: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x80000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100000, len: 0x80000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x180000, len: 0x80000, mode: ChunkMode::Linear },
];
static O70: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Word16Swap },
    RegionOp::Chunk {
        src_off: 0x80000,
        dst_off: 0x80000,
        len: 0x80000,
        mode: ChunkMode::Word16Swap,
    },
    RegionOp::Chunk {
        src_off: 0x100000,
        dst_off: 0x100000,
        len: 0x80000,
        mode: ChunkMode::Word16Swap,
    },
    RegionOp::Chunk {
        src_off: 0x180000,
        dst_off: 0x180000,
        len: 0x80000,
        mode: ChunkMode::Word16Swap,
    },
];
static O71: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x2, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x4, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x6, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x200002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x200004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x200006, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x400000, dst_off: 0x400000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x480000, dst_off: 0x400002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x500000, dst_off: 0x400004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x580000, dst_off: 0x400006, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x600000, dst_off: 0x600000, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x680000, dst_off: 0x600002, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x700000, dst_off: 0x600004, len: 0x80000, mode: ChunkMode::Word64 },
    RegionOp::Chunk { src_off: 0x780000, dst_off: 0x600006, len: 0x80000, mode: ChunkMode::Word64 },
];
static O72: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Word16Swap },
    RegionOp::Chunk {
        src_off: 0x80000,
        dst_off: 0x100000,
        len: 0x80000,
        mode: ChunkMode::Word16Swap,
    },
];

static R0: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E0 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E1 },
    RomRegionDesc { name: "text", total_size: 0x8000, fill_byte: 0x00, entries: E2 },
    RomRegionDesc { name: "tiles", total_size: 0x100000, fill_byte: 0x00, entries: E3 },
    RomRegionDesc { name: "spritegen", total_size: 0x80000, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "bgmap", total_size: 0x8000, fill_byte: 0x00, entries: E5 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E6 },
];
static S0: RomSetDesc = RomSetDesc {
    shortname: "tigeroad",
    parent: None,
    bios: None,
    description: "Tiger Road (US)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R0,
};
static R1: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E7 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E1 },
    RomRegionDesc { name: "text", total_size: 0x8000, fill_byte: 0x00, entries: E2 },
    RomRegionDesc { name: "tiles", total_size: 0x100000, fill_byte: 0x00, entries: E3 },
    RomRegionDesc { name: "spritegen", total_size: 0x80000, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "bgmap", total_size: 0x8000, fill_byte: 0x00, entries: E5 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E6 },
];
static S1: RomSetDesc = RomSetDesc {
    shortname: "tigeroadu",
    parent: Some("tigeroad"),
    bios: None,
    description: "Tiger Road (US, Romstar license)",
    year: "1987",
    manufacturer: "Capcom (Romstar license)",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R1,
};
static R2: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E8 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E9 },
    RomRegionDesc { name: "sample", total_size: 0x10000, fill_byte: 0x00, entries: E10 },
    RomRegionDesc { name: "text", total_size: 0x8000, fill_byte: 0x00, entries: E2 },
    RomRegionDesc { name: "tiles", total_size: 0x100000, fill_byte: 0x00, entries: E3 },
    RomRegionDesc { name: "spritegen", total_size: 0x80000, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "bgmap", total_size: 0x8000, fill_byte: 0x00, entries: E5 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E6 },
];
static S2: RomSetDesc = RomSetDesc {
    shortname: "toramich",
    parent: Some("tigeroad"),
    bios: None,
    description: "Tora e no Michi (Japan)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R2,
};
static R3: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E11 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E12 },
    RomRegionDesc { name: "text", total_size: 0x8000, fill_byte: 0x00, entries: E13 },
    RomRegionDesc { name: "tiles", total_size: 0x100000, fill_byte: 0x00, entries: E14 },
    RomRegionDesc { name: "spritegen", total_size: 0x80000, fill_byte: 0x00, entries: E15 },
    RomRegionDesc { name: "bgmap", total_size: 0x8000, fill_byte: 0x00, entries: E16 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E17 },
];
static S3: RomSetDesc = RomSetDesc {
    shortname: "tigeroadb",
    parent: Some("tigeroad"),
    bios: None,
    description: "Tiger Road (US bootleg, set 1)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R3,
};
static R4: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E18 },
    RomRegionDesc { name: "maincpu_alt", total_size: 0x40000, fill_byte: 0x00, entries: E19 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E20 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E21 },
    RomRegionDesc { name: "text", total_size: 0x8000, fill_byte: 0x00, entries: E22 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E23 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E24 },
    RomRegionDesc { name: "bgmap", total_size: 0x8000, fill_byte: 0x00, entries: E25 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E6 },
];
static S4: RomSetDesc = RomSetDesc {
    shortname: "f1dream",
    parent: None,
    bios: None,
    description: "F-1 Dream (set 1)",
    year: "1988",
    manufacturer: "Capcom (Romstar license)",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R4,
};
static R5: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E26 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E27 },
    RomRegionDesc { name: "text", total_size: 0x8000, fill_byte: 0x00, entries: E28 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E29 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E30 },
    RomRegionDesc { name: "bgmap", total_size: 0x8000, fill_byte: 0x00, entries: E31 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E32 },
];
static S5: RomSetDesc = RomSetDesc {
    shortname: "f1dreamb",
    parent: Some("f1dream"),
    bios: None,
    description: "F-1 Dream (bootleg, set 1)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R5,
};
static R6: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E33 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E27 },
    RomRegionDesc { name: "text", total_size: 0x8000, fill_byte: 0x00, entries: E28 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E29 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E30 },
    RomRegionDesc { name: "bgmap", total_size: 0x8000, fill_byte: 0x00, entries: E31 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E32 },
];
static S6: RomSetDesc = RomSetDesc {
    shortname: "f1dreamba",
    parent: Some("f1dream"),
    bios: None,
    description: "F-1 Dream (bootleg, set 2)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R6,
};
static R7: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E34 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E35 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E36 },
    RomRegionDesc { name: "text", total_size: 0x8000, fill_byte: 0x00, entries: E37 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E38 },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: E39 },
    RomRegionDesc { name: "bgmap", total_size: 0x8000, fill_byte: 0x00, entries: E40 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E41 },
];
static S7: RomSetDesc = RomSetDesc {
    shortname: "pushman",
    parent: None,
    bios: None,
    description: "Pushman (Korea, set 1)",
    year: "1990",
    manufacturer: "Comad",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R7,
};
static R8: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E42 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E43 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E44 },
    RomRegionDesc { name: "text", total_size: 0x10000, fill_byte: 0x00, entries: E45 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E46 },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: E47 },
    RomRegionDesc { name: "bgmap", total_size: 0x10000, fill_byte: 0x00, entries: E48 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E49 },
];
static S8: RomSetDesc = RomSetDesc {
    shortname: "pushmana",
    parent: Some("pushman"),
    bios: None,
    description: "Pushman (Korea, set 2)",
    year: "1990",
    manufacturer: "Comad",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R8,
};
static R9: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E50 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E51 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E44 },
    RomRegionDesc { name: "text", total_size: 0x8000, fill_byte: 0x00, entries: E52 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E53 },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: E54 },
    RomRegionDesc { name: "bgmap", total_size: 0x8000, fill_byte: 0x00, entries: E55 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E49 },
];
static S9: RomSetDesc = RomSetDesc {
    shortname: "pushmans",
    parent: Some("pushman"),
    bios: None,
    description: "Pushman (American Sammy license)",
    year: "1990",
    manufacturer: "Comad (American Sammy license)",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R9,
};
static R10: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E56 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E57 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E44 },
    RomRegionDesc { name: "text", total_size: 0x8000, fill_byte: 0x00, entries: E58 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E59 },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: E60 },
    RomRegionDesc { name: "bgmap", total_size: 0x8000, fill_byte: 0x00, entries: E61 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E49 },
];
static S10: RomSetDesc = RomSetDesc {
    shortname: "pushmant",
    parent: Some("pushman"),
    bios: None,
    description: "Pushman (Top Tronic license)",
    year: "1990",
    manufacturer: "Comad (Top Tronic license)",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R10,
};
static R11: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E62 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E63 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E64 },
    RomRegionDesc { name: "text", total_size: 0x8000, fill_byte: 0x00, entries: E65 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E66 },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: E67 },
    RomRegionDesc { name: "bgmap", total_size: 0x8000, fill_byte: 0x00, entries: E68 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E69 },
];
static S11: RomSetDesc = RomSetDesc {
    shortname: "bballs",
    parent: None,
    bios: None,
    description: "Bouncing Balls",
    year: "1991",
    manufacturer: "Comad",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R11,
};
static R12: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E70 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E71 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E72 },
    RomRegionDesc { name: "text", total_size: 0x8000, fill_byte: 0x00, entries: E73 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E74 },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: E75 },
    RomRegionDesc { name: "bgmap", total_size: 0x8000, fill_byte: 0x00, entries: E76 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E69 },
];
static S12: RomSetDesc = RomSetDesc {
    shortname: "bballsa",
    parent: Some("bballs"),
    bios: None,
    description: "Bouncing Balls (Adult)",
    year: "1991",
    manufacturer: "Comad",
    driver_id: "tigeroad",
    screen: SCREEN_TIGEROAD,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R12,
};
static R13: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E77 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E78 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E79 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: E80 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E81 },
    RomRegionDesc { name: "gfx4", total_size: 0x80000, fill_byte: 0x00, entries: E82 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E83 },
];
static S13: RomSetDesc = RomSetDesc {
    shortname: "lastduel",
    parent: None,
    bios: None,
    description: "Last Duel (US New Ver.)",
    year: "1988",
    manufacturer: "Capcom",
    driver_id: "lastduel",
    screen: SCREEN_LASTDUEL,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R13,
};
static R14: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E84 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E78 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E79 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: E80 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E81 },
    RomRegionDesc { name: "gfx4", total_size: 0x80000, fill_byte: 0x00, entries: E82 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E83 },
];
static S14: RomSetDesc = RomSetDesc {
    shortname: "lastduelo",
    parent: Some("lastduel"),
    bios: None,
    description: "Last Duel (US Old Ver.)",
    year: "1988",
    manufacturer: "Capcom",
    driver_id: "lastduel",
    screen: SCREEN_LASTDUEL,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R14,
};
static R15: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E85 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E78 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E79 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: E80 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E81 },
    RomRegionDesc { name: "gfx4", total_size: 0x80000, fill_byte: 0x00, entries: E82 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E83 },
];
static S15: RomSetDesc = RomSetDesc {
    shortname: "lastduelj",
    parent: Some("lastduel"),
    bios: None,
    description: "Last Duel (Japan)",
    year: "1988",
    manufacturer: "Capcom",
    driver_id: "lastduel",
    screen: SCREEN_LASTDUEL,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R15,
};
static R16: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E86 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E87 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E88 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: E89 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E90 },
    RomRegionDesc { name: "gfx4", total_size: 0x80000, fill_byte: 0x00, entries: E91 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E83 },
];
static S16: RomSetDesc = RomSetDesc {
    shortname: "lastduelb",
    parent: Some("lastduel"),
    bios: None,
    description: "Last Duel (bootleg)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "lastduel",
    screen: SCREEN_LASTDUEL,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R16,
};
static R17: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E92 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E93 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E94 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: E95 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E96 },
    RomRegionDesc { name: "gfx4", total_size: 0x80000, fill_byte: 0x00, entries: E97 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E98 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E99 },
];
static S17: RomSetDesc = RomSetDesc {
    shortname: "madgear",
    parent: None,
    bios: None,
    description: "Mad Gear (US)",
    year: "1989",
    manufacturer: "Capcom",
    driver_id: "lastduel",
    screen: SCREEN_LASTDUEL,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R17,
};
static R18: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E100 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E93 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E94 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: E95 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E96 },
    RomRegionDesc { name: "gfx4", total_size: 0x80000, fill_byte: 0x00, entries: E97 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E98 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E99 },
];
static S18: RomSetDesc = RomSetDesc {
    shortname: "madgearj",
    parent: Some("madgear"),
    bios: None,
    description: "Mad Gear (Japan)",
    year: "1989",
    manufacturer: "Capcom",
    driver_id: "lastduel",
    screen: SCREEN_LASTDUEL,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R18,
};
static R19: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E101 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E102 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E103 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: E104 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E96 },
    RomRegionDesc { name: "gfx4", total_size: 0x80000, fill_byte: 0x00, entries: E97 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E98 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E99 },
];
static S19: RomSetDesc = RomSetDesc {
    shortname: "ledstorm",
    parent: Some("madgear"),
    bios: None,
    description: "Led Storm (US)",
    year: "1988",
    manufacturer: "Capcom",
    driver_id: "lastduel",
    screen: SCREEN_LASTDUEL,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R19,
};
static R20: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E105 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E106 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E107 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: E108 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E96 },
    RomRegionDesc { name: "gfx4", total_size: 0x80000, fill_byte: 0x00, entries: E97 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E98 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E99 },
];
static S20: RomSetDesc = RomSetDesc {
    shortname: "leds2011",
    parent: None,
    bios: None,
    description: "Led Storm Rally 2011 (World)",
    year: "1988",
    manufacturer: "Capcom",
    driver_id: "lastduel",
    screen: SCREEN_LASTDUEL,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R20,
};
static R21: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E109 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E106 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E107 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: E108 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E96 },
    RomRegionDesc { name: "gfx4", total_size: 0x80000, fill_byte: 0x00, entries: E97 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E98 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E99 },
];
static S21: RomSetDesc = RomSetDesc {
    shortname: "leds2011u",
    parent: Some("leds2011"),
    bios: None,
    description: "Led Storm Rally 2011 (US)",
    year: "1988",
    manufacturer: "Capcom",
    driver_id: "lastduel",
    screen: SCREEN_LASTDUEL,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R21,
};
static R22: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E110 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E111 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E112 },
    RomRegionDesc { name: "gfx1", total_size: 0x8000, fill_byte: 0x00, entries: E113 },
    RomRegionDesc { name: "gfx2", total_size: 0x10000, fill_byte: 0x00, entries: E114 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E115 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E116 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E117 },
];
static S22: RomSetDesc = RomSetDesc {
    shortname: "bionicc",
    parent: None,
    bios: None,
    description: "Bionic Commando (Euro)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "bionicc",
    screen: SCREEN_BIONICC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R22,
};
static R23: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E118 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E111 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E112 },
    RomRegionDesc { name: "gfx1", total_size: 0x8000, fill_byte: 0x00, entries: E113 },
    RomRegionDesc { name: "gfx2", total_size: 0x10000, fill_byte: 0x00, entries: E114 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E115 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E119 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E117 },
];
static S23: RomSetDesc = RomSetDesc {
    shortname: "bionicc1",
    parent: Some("bionicc"),
    bios: None,
    description: "Bionic Commando (US set 1)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "bionicc",
    screen: SCREEN_BIONICC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R23,
};
static R24: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E120 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E111 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E112 },
    RomRegionDesc { name: "gfx1", total_size: 0x8000, fill_byte: 0x00, entries: E113 },
    RomRegionDesc { name: "gfx2", total_size: 0x10000, fill_byte: 0x00, entries: E114 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E115 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E119 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E117 },
];
static S24: RomSetDesc = RomSetDesc {
    shortname: "bionicc2",
    parent: Some("bionicc"),
    bios: None,
    description: "Bionic Commando (US set 2)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "bionicc",
    screen: SCREEN_BIONICC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R24,
};
static R25: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E121 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E122 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E112 },
    RomRegionDesc { name: "gfx1", total_size: 0x8000, fill_byte: 0x00, entries: E123 },
    RomRegionDesc { name: "gfx2", total_size: 0x10000, fill_byte: 0x00, entries: E124 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E115 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E125 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E117 },
];
static S25: RomSetDesc = RomSetDesc {
    shortname: "topsecrt",
    parent: Some("bionicc"),
    bios: None,
    description: "Top Secret (Japan, old revision)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "bionicc",
    screen: SCREEN_BIONICC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R25,
};
static R26: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E126 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E111 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E112 },
    RomRegionDesc { name: "gfx1", total_size: 0x8000, fill_byte: 0x00, entries: E123 },
    RomRegionDesc { name: "gfx2", total_size: 0x10000, fill_byte: 0x00, entries: E124 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E115 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E125 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E117 },
];
static S26: RomSetDesc = RomSetDesc {
    shortname: "topsecrt2",
    parent: Some("bionicc"),
    bios: None,
    description: "Top Secret (Japan, revision B)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "bionicc",
    screen: SCREEN_BIONICC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R26,
};
static R27: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E127 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E128 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E129 },
    RomRegionDesc { name: "gfx1", total_size: 0x4000, fill_byte: 0x00, entries: E130 },
    RomRegionDesc { name: "gfx2", total_size: 0x10000, fill_byte: 0x00, entries: E131 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E115 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E132 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E117 },
];
static S27: RomSetDesc = RomSetDesc {
    shortname: "bioniccbl",
    parent: Some("bionicc"),
    bios: None,
    description: "Bionic Commandos (bootleg, set 1)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "bionicc",
    screen: SCREEN_BIONICC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R27,
};
static R28: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E133 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E122 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E129 },
    RomRegionDesc { name: "gfx1", total_size: 0x8000, fill_byte: 0x00, entries: E123 },
    RomRegionDesc { name: "gfx2", total_size: 0x10000, fill_byte: 0x00, entries: E124 },
    RomRegionDesc { name: "gfx3", total_size: 0x40000, fill_byte: 0x00, entries: E115 },
    RomRegionDesc { name: "spritegen", total_size: 0x40000, fill_byte: 0x00, entries: E116 },
    RomRegionDesc { name: "proms", total_size: 0x100, fill_byte: 0x00, entries: E117 },
];
static S28: RomSetDesc = RomSetDesc {
    shortname: "bioniccbl2",
    parent: Some("bionicc"),
    bios: None,
    description: "Bionic Commandos (bootleg, set 2)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "bionicc",
    screen: SCREEN_BIONICC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R28,
};
static R29: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E134 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E135 },
    RomRegionDesc { name: "audio2", total_size: 0x40000, fill_byte: 0x00, entries: E136 },
    RomRegionDesc { name: "gfx1", total_size: 0x80000, fill_byte: 0x00, entries: E137 },
    RomRegionDesc { name: "gfx2", total_size: 0x100000, fill_byte: 0x00, entries: E138 },
    RomRegionDesc { name: "gfx3", total_size: 0x1C0000, fill_byte: 0x00, entries: E139 },
    RomRegionDesc { name: "gfx4", total_size: 0x4000, fill_byte: 0x00, entries: E140 },
    RomRegionDesc { name: "tilerom", total_size: 0x40000, fill_byte: 0x00, entries: E141 },
    RomRegionDesc { name: "proms", total_size: 0x320, fill_byte: 0x00, entries: E142 },
];
static S29: RomSetDesc = RomSetDesc {
    shortname: "sf",
    parent: None,
    bios: None,
    description: "Street Fighter (US, set 1)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "sf",
    screen: SCREEN_SF,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R29,
};
static R30: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E143 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E135 },
    RomRegionDesc { name: "protcpu", total_size: 0x1000, fill_byte: 0x00, entries: E144 },
    RomRegionDesc { name: "audio2", total_size: 0x40000, fill_byte: 0x00, entries: E136 },
    RomRegionDesc { name: "gfx1", total_size: 0x80000, fill_byte: 0x00, entries: E137 },
    RomRegionDesc { name: "gfx2", total_size: 0x100000, fill_byte: 0x00, entries: E138 },
    RomRegionDesc { name: "gfx3", total_size: 0x1C0000, fill_byte: 0x00, entries: E139 },
    RomRegionDesc { name: "gfx4", total_size: 0x4000, fill_byte: 0x00, entries: E140 },
    RomRegionDesc { name: "tilerom", total_size: 0x40000, fill_byte: 0x00, entries: E141 },
    RomRegionDesc { name: "proms", total_size: 0x320, fill_byte: 0x00, entries: E145 },
];
static S30: RomSetDesc = RomSetDesc {
    shortname: "sfua",
    parent: Some("sf"),
    bios: None,
    description: "Street Fighter (US, set 2) (protected)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "sf",
    screen: SCREEN_SF,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R30,
};
static R31: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E146 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E135 },
    RomRegionDesc { name: "protcpu", total_size: 0x1000, fill_byte: 0x00, entries: E144 },
    RomRegionDesc { name: "audio2", total_size: 0x40000, fill_byte: 0x00, entries: E147 },
    RomRegionDesc { name: "gfx1", total_size: 0x80000, fill_byte: 0x00, entries: E137 },
    RomRegionDesc { name: "gfx2", total_size: 0x100000, fill_byte: 0x00, entries: E138 },
    RomRegionDesc { name: "gfx3", total_size: 0x1C0000, fill_byte: 0x00, entries: E139 },
    RomRegionDesc { name: "gfx4", total_size: 0x4000, fill_byte: 0x00, entries: E140 },
    RomRegionDesc { name: "tilerom", total_size: 0x40000, fill_byte: 0x00, entries: E141 },
    RomRegionDesc { name: "proms", total_size: 0x320, fill_byte: 0x00, entries: E145 },
];
static S31: RomSetDesc = RomSetDesc {
    shortname: "sfj",
    parent: Some("sf"),
    bios: None,
    description: "Street Fighter (Japan) (protected)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "sf",
    screen: SCREEN_SF,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R31,
};
static R32: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E148 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E149 },
    RomRegionDesc { name: "audio2", total_size: 0x40000, fill_byte: 0x00, entries: E150 },
    RomRegionDesc { name: "gfx1", total_size: 0x80000, fill_byte: 0x00, entries: E137 },
    RomRegionDesc { name: "gfx2", total_size: 0x100000, fill_byte: 0x00, entries: E138 },
    RomRegionDesc { name: "gfx3", total_size: 0x1C0000, fill_byte: 0x00, entries: E139 },
    RomRegionDesc { name: "gfx4", total_size: 0x8000, fill_byte: 0x00, entries: E151 },
    RomRegionDesc { name: "tilerom", total_size: 0x40000, fill_byte: 0x00, entries: E141 },
    RomRegionDesc { name: "proms", total_size: 0x320, fill_byte: 0x00, entries: E152 },
];
static S32: RomSetDesc = RomSetDesc {
    shortname: "sfjan",
    parent: Some("sf"),
    bios: None,
    description: "Street Fighter (Japan, pneumatic buttons)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "sf",
    screen: SCREEN_SF,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R32,
};
static R33: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E153 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E135 },
    RomRegionDesc { name: "audio2", total_size: 0x40000, fill_byte: 0x00, entries: E154 },
    RomRegionDesc { name: "gfx1", total_size: 0x80000, fill_byte: 0x00, entries: E137 },
    RomRegionDesc { name: "gfx2", total_size: 0x100000, fill_byte: 0x00, entries: E138 },
    RomRegionDesc { name: "gfx3", total_size: 0x1C0000, fill_byte: 0x00, entries: E139 },
    RomRegionDesc { name: "gfx4", total_size: 0x4000, fill_byte: 0x00, entries: E140 },
    RomRegionDesc { name: "tilerom", total_size: 0x40000, fill_byte: 0x00, entries: E141 },
    RomRegionDesc { name: "proms", total_size: 0x320, fill_byte: 0x00, entries: E155 },
];
static S33: RomSetDesc = RomSetDesc {
    shortname: "sfan",
    parent: Some("sf"),
    bios: None,
    description: "Street Fighter (World, pneumatic buttons)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "sf",
    screen: SCREEN_SF,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R33,
};
static R34: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E156 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E157 },
    RomRegionDesc { name: "audio2", total_size: 0x10000, fill_byte: 0x00, entries: E158 },
    RomRegionDesc { name: "gfx1", total_size: 0x80000, fill_byte: 0x00, entries: E159 },
    RomRegionDesc { name: "gfx2", total_size: 0x100000, fill_byte: 0x00, entries: E160 },
    RomRegionDesc { name: "gfx3", total_size: 0xC0000, fill_byte: 0x00, entries: E161 },
    RomRegionDesc { name: "gfx4", total_size: 0x4000, fill_byte: 0x00, entries: E162 },
    RomRegionDesc { name: "tilerom", total_size: 0x40000, fill_byte: 0x00, entries: E163 },
    RomRegionDesc { name: "proms", total_size: 0x320, fill_byte: 0x00, entries: E145 },
];
static S34: RomSetDesc = RomSetDesc {
    shortname: "sfp",
    parent: Some("sf"),
    bios: None,
    description: "Street Fighter (prototype)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "sf",
    screen: SCREEN_SF,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R34,
};
static R35: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E164 },
    RomRegionDesc { name: "audiocpu", total_size: 0x8000, fill_byte: 0x00, entries: E135 },
    RomRegionDesc { name: "protcpu", total_size: 0x1000, fill_byte: 0x00, entries: E165 },
    RomRegionDesc { name: "audio2", total_size: 0x40000, fill_byte: 0x00, entries: E154 },
    RomRegionDesc { name: "gfx1", total_size: 0x80000, fill_byte: 0x00, entries: E137 },
    RomRegionDesc { name: "gfx2", total_size: 0x100000, fill_byte: 0x00, entries: E138 },
    RomRegionDesc { name: "gfx3", total_size: 0x1C0000, fill_byte: 0x00, entries: E139 },
    RomRegionDesc { name: "gfx4", total_size: 0x4000, fill_byte: 0x00, entries: E140 },
    RomRegionDesc { name: "tilerom", total_size: 0x40000, fill_byte: 0x00, entries: E141 },
    RomRegionDesc { name: "proms", total_size: 0x320, fill_byte: 0x00, entries: E155 },
];
static S35: RomSetDesc = RomSetDesc {
    shortname: "sfw",
    parent: Some("sf"),
    bios: None,
    description: "Street Fighter (World) (protected)",
    year: "1987",
    manufacturer: "Capcom",
    driver_id: "sf",
    screen: SCREEN_SF,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R35,
};
static R36: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x180000, fill_byte: 0x00, entries: E166 },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0x00, entries: E167 },
    RomRegionDesc { name: "audiocpu", total_size: 0x40000, fill_byte: 0x00, entries: E168 },
];
static S36: RomSetDesc = RomSetDesc {
    shortname: "captcommb2",
    parent: Some("captcomm"),
    bios: None,
    description: "Captain Commando (bootleg with 2xMSM5205)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R36,
};
static R37: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E169 },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0x00, entries: E170 },
    RomRegionDesc { name: "audiocpu", total_size: 0x40000, fill_byte: 0x00, entries: E171 },
];
static S37: RomSetDesc = RomSetDesc {
    shortname: "knightsb",
    parent: Some("knights"),
    bios: None,
    description: "Knights of the Round (bootleg with 2xMSM5205, set 1)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R37,
};
static R38: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E172 },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0x00, entries: E173 },
    RomRegionDesc { name: "audiocpu", total_size: 0x40000, fill_byte: 0x00, entries: E171 },
];
static S38: RomSetDesc = RomSetDesc {
    shortname: "knightsb3",
    parent: Some("knights"),
    bios: None,
    description: "Knights of the Round (bootleg with 2xMSM5205, set 2)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R38,
};
static R39: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E174 },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0x00, entries: E175 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E176 },
];
static S39: RomSetDesc = RomSetDesc {
    shortname: "sf2b",
    parent: Some("sf2"),
    bios: None,
    description: "Street Fighter II: The World Warrior (bootleg, set 1)",
    year: "1992",
    manufacturer: "bootleg (Playmark)",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R39,
};
static R40: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E177 },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0x00, entries: E178 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E179 },
];
static S40: RomSetDesc = RomSetDesc {
    shortname: "sf2b2",
    parent: Some("sf2"),
    bios: None,
    description: "Street Fighter II: The World Warrior (bootleg, set 2)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R40,
};
static R41: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x140000, fill_byte: 0x00, entries: E180 },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0x00, entries: E181 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E182 },
];
static S41: RomSetDesc = RomSetDesc {
    shortname: "sf2ceb",
    parent: Some("sf2ce"),
    bios: None,
    description: "Street Fighter II': Champion Edition (Playmark bootleg, set 1)",
    year: "1992",
    manufacturer: "bootleg (Playmark)",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R41,
};
static R42: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x140000, fill_byte: 0x00, entries: E183 },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0x00, entries: E184 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E185 },
];
static S42: RomSetDesc = RomSetDesc {
    shortname: "sf2ceb2",
    parent: Some("sf2ce"),
    bios: None,
    description: "Street Fighter II': Champion Edition (bootleg, set 1)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R42,
};
static R43: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x140000, fill_byte: 0x00, entries: E186 },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0x00, entries: E184 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E185 },
];
static S43: RomSetDesc = RomSetDesc {
    shortname: "sf2ceb3",
    parent: Some("sf2ce"),
    bios: None,
    description: "Street Fighter II': Champion Edition (bootleg, set 2)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R43,
};
static R44: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x140000, fill_byte: 0x00, entries: E187 },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0x00, entries: E188 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E189 },
];
static S44: RomSetDesc = RomSetDesc {
    shortname: "sf2ceb4",
    parent: Some("sf2ce"),
    bios: None,
    description: "Street Fighter II': Champion Edition (Playmark bootleg, set 2)",
    year: "1992",
    manufacturer: "bootleg (Playmark)",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R44,
};
static R45: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x140000, fill_byte: 0x00, entries: E180 },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0x00, entries: E190 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E185 },
];
static S45: RomSetDesc = RomSetDesc {
    shortname: "sf2ceb5",
    parent: Some("sf2ce"),
    bios: None,
    description: "Street Fighter II': Champion Edition (Playmark bootleg, set 3)",
    year: "1992",
    manufacturer: "bootleg (Playmark)",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R45,
};
static R46: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x140000, fill_byte: 0x00, entries: E191 },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0x00, entries: E184 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E185 },
];
static S46: RomSetDesc = RomSetDesc {
    shortname: "sf2mdt",
    parent: Some("sf2ce"),
    bios: None,
    description: "Street Fighter II': Magic Delta Turbo (bootleg, set 1)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R46,
};
static R47: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x140000, fill_byte: 0x00, entries: E192 },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0x00, entries: E193 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E194 },
];
static S47: RomSetDesc = RomSetDesc {
    shortname: "sf2mdta",
    parent: Some("sf2ce"),
    bios: None,
    description: "Street Fighter II': Magic Delta Turbo (bootleg, set 2)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R47,
};
static R48: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x140000, fill_byte: 0x00, entries: E195 },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0x00, entries: E184 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E196 },
];
static S48: RomSetDesc = RomSetDesc {
    shortname: "sf2mdtb",
    parent: Some("sf2ce"),
    bios: None,
    description: "Street Fighter II': Magic Delta Turbo (bootleg, set 3)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "cps1bl_5205",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R48,
};
static R49: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E197 },
    RomRegionDesc { name: "gfx", total_size: 0x200000, fill_byte: 0x00, entries: E198 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E199 },
];
static S49: RomSetDesc = RomSetDesc {
    shortname: "cawingbl",
    parent: Some("cawing"),
    bios: None,
    description: "Carrier Air Wing (bootleg with 2xYM2203 + 2xMSM5205, set 1)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "fcrash",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R49,
};
static R50: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E200 },
    RomRegionDesc { name: "gfx", total_size: 0x200000, fill_byte: 0x00, entries: E201 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E202 },
];
static S50: RomSetDesc = RomSetDesc {
    shortname: "cawingb2",
    parent: Some("cawing"),
    bios: None,
    description: "Carrier Air Wing (bootleg with 2xYM2203 + 2xMSM5205, set 2)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "fcrash",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R50,
};
static R51: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E203 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E204 },
    RomRegionDesc { name: "gfx", total_size: 0x200000, fill_byte: 0x00, entries: E205 },
];
static S51: RomSetDesc = RomSetDesc {
    shortname: "fcrash",
    parent: Some("ffight"),
    bios: None,
    description: "Final Crash (bootleg of Final Fight)",
    year: "1990",
    manufacturer: "bootleg (Playmark)",
    driver_id: "fcrash",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R51,
};
static R52: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E206 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E207 },
    RomRegionDesc { name: "gfx", total_size: 0x200000, fill_byte: 0x00, entries: E208 },
];
static S52: RomSetDesc = RomSetDesc {
    shortname: "ffightbl",
    parent: Some("ffight"),
    bios: None,
    description: "Final Fight (bootleg)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "fcrash",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R52,
};
static R53: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E203 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E204 },
    RomRegionDesc { name: "gfx", total_size: 0x200000, fill_byte: 0x00, entries: E209 },
];
static S53: RomSetDesc = RomSetDesc {
    shortname: "ffightbla",
    parent: Some("ffight"),
    bios: None,
    description: "Final Fight (bootleg on Final Crash PCB)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "fcrash",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R53,
};
static R54: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E210 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E211 },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0x00, entries: E212 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E213 },
];
static S54: RomSetDesc = RomSetDesc {
    shortname: "kodb",
    parent: Some("kod"),
    bios: None,
    description: "The King of Dragons (bootleg)",
    year: "1991",
    manufacturer: "bootleg (Playmark)",
    driver_id: "fcrash",
    screen: SCREEN_CPS1_H,
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R54,
};
static R55: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E214 },
    RomRegionDesc { name: "gfx", total_size: 0x200000, fill_byte: 0x00, entries: E215 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E216 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E217 },
];
static S55: RomSetDesc = RomSetDesc {
    shortname: "mtwinsb",
    parent: Some("mtwins"),
    bios: None,
    description: "Twins (bootleg of Mega Twins)",
    year: "1993",
    manufacturer: "David Inc. (bootleg)",
    driver_id: "fcrash",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R55,
};
static R56: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E218 },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0x00, entries: E219 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E220 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E221 },
];
static S56: RomSetDesc = RomSetDesc {
    shortname: "sgyxz",
    parent: Some("wof"),
    bios: None,
    description: "Warriors of Fate ('sgyxz' bootleg)",
    year: "1999",
    manufacturer: "bootleg (All-In Electronic)",
    driver_id: "fcrash",
    screen: SCREEN_CPS1_H,
    players: 3,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R56,
};
static R57: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x140000, fill_byte: 0x00, entries: E222 },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0x00, entries: E223 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E224 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E225 },
];
static S57: RomSetDesc = RomSetDesc {
    shortname: "wofabl",
    parent: Some("wof"),
    bios: None,
    description: "Sangokushi II (bootleg)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "fcrash",
    screen: SCREEN_CPS1_H,
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R57,
};
static R58: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x140000, fill_byte: 0x00, entries: E226 },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0x00, entries: E227 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E228 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E229 },
];
static S58: RomSetDesc = RomSetDesc {
    shortname: "wofr1bl",
    parent: Some("wof"),
    bios: None,
    description: "Warriors of Fate (bootleg)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "fcrash",
    screen: SCREEN_CPS1_H,
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R58,
};
static R59: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x120000, fill_byte: 0x00, entries: E230 },
    RomRegionDesc { name: "gfx", total_size: 0x200000, fill_byte: 0x00, entries: E231 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E232 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E233 },
];
static S59: RomSetDesc = RomSetDesc {
    shortname: "varthb",
    parent: Some("varth"),
    bios: None,
    description: "Varth: Operation Thunderstorm (bootleg, set 1)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "fcrash",
    screen: SCREEN_CPS1_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R59,
};
static R60: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E234 },
    RomRegionDesc { name: "gfx", total_size: 0x680000, fill_byte: 0x00, entries: E235 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E236 },
    RomRegionDesc { name: "user1", total_size: 0x10000, fill_byte: 0x00, entries: E237 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E238 },
];
static S60: RomSetDesc = RomSetDesc {
    shortname: "sf2stt",
    parent: Some("sf2"),
    bios: None,
    description: "Street Fighter II: The World Warrior (TAB Austria, bootleg, set 2)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "cps1_extra",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R60,
};
static R61: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E239 },
    RomRegionDesc { name: "gfx", total_size: 0x680000, fill_byte: 0x00, entries: E240 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E241 },
    RomRegionDesc { name: "user1", total_size: 0x10000, fill_byte: 0x00, entries: E242 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E243 },
];
static S61: RomSetDesc = RomSetDesc {
    shortname: "sf2amf",
    parent: Some("sf2ce"),
    bios: None,
    description: "Street Fighter II': Champion Edition (Alpha Magic-F, bootleg)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "cps1_extra",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R61,
};
static R62: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E244 },
    RomRegionDesc { name: "gfx", total_size: 0x400000, fill_byte: 0x00, entries: E245 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E246 },
    RomRegionDesc { name: "qsound", total_size: 0x200000, fill_byte: 0x00, entries: E247 },
];
static S62: RomSetDesc = RomSetDesc {
    shortname: "wofch",
    parent: None,
    bios: None,
    description: "Tenchi wo Kurau II: Sekiheki no Tatakai (CPS Changer, Japan 921031)",
    year: "1994",
    manufacturer: "Capcom",
    driver_id: "cps1_extra",
    screen: SCREEN_CPS1_H,
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: R62,
};
static R63: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E248 },
    RomRegionDesc { name: "gfx", total_size: 0x800000, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E250 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E251 },
];
static S63: RomSetDesc = RomSetDesc {
    shortname: "sfach",
    parent: Some("sfzch"),
    bios: None,
    description: "Street Fighter Alpha: Warriors' Dreams (CPS Changer, Publicity USA 950727)",
    year: "1995",
    manufacturer: "Capcom",
    driver_id: "cps1_extra",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R63,
};
static R64: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E252 },
    RomRegionDesc { name: "gfx", total_size: 0x800000, fill_byte: 0x00, entries: E253 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E254 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E255 },
];
static S64: RomSetDesc = RomSetDesc {
    shortname: "sfzch",
    parent: None,
    bios: None,
    description: "Street Fighter Zero (CPS Changer, Japan 951020)",
    year: "1995",
    manufacturer: "Capcom",
    driver_id: "cps1_extra",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R64,
};
static R65: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E256 },
    RomRegionDesc { name: "gfx", total_size: 0x800000, fill_byte: 0x00, entries: E253 },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0x00, entries: E254 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E255 },
];
static S65: RomSetDesc = RomSetDesc {
    shortname: "sfzbch",
    parent: Some("sfzch"),
    bios: None,
    description: "Street Fighter Zero (CPS Changer, Brazil 950727)",
    year: "1995",
    manufacturer: "Capcom",
    driver_id: "cps1_extra",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R65,
};
static R66: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E257 },
    RomRegionDesc { name: "gfx", total_size: 0x600000, fill_byte: 0x00, entries: E258 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E259 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E260 },
    RomRegionDesc { name: "gamecpu", total_size: 0x8000, fill_byte: 0x00, entries: E261 },
];
static S66: RomSetDesc = RomSetDesc {
    shortname: "kenseim",
    parent: None,
    bios: None,
    description: "Ken Sei Mogura: Street Fighter II (Japan 940418, Ver 1.00)",
    year: "1994",
    manufacturer: "Capcom / Togo / Sigma",
    driver_id: "kenseim",
    screen: SCREEN_CPS1_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: R66,
};

/// All 67 Pre-CPS 16-bit Capcom, CPS-1 bootleg, Kensei, and extended CPS-1 ROM sets.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &S0, &S1, &S2, &S3, &S4, &S5, &S6, &S7, &S8, &S9, &S10, &S11, &S12, &S13, &S14, &S15, &S16,
    &S17, &S18, &S19, &S20, &S21, &S22, &S23, &S24, &S25, &S26, &S27, &S28, &S29, &S30, &S31, &S32,
    &S33, &S34, &S35, &S36, &S37, &S38, &S39, &S40, &S41, &S42, &S43, &S44, &S45, &S46, &S47, &S48,
    &S49, &S50, &S51, &S52, &S53, &S54, &S55, &S56, &S57, &S58, &S59, &S60, &S61, &S62, &S63, &S64,
    &S65, &S66,
];

static L0: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "text", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0x100000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "spritegen", logical_size: 0x80000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L1: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "text", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0x100000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "spritegen", logical_size: 0x80000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L2: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sample", logical_size: 0x10000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "text", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0x100000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "spritegen", logical_size: 0x80000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L3: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "text", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0x100000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "spritegen", logical_size: 0x80000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L4: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "maincpu_alt", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "text", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L5: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "text", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L6: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "text", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L7: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "text", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "tiles", logical_size: 0x40000, fill_byte: 0x00, ops: O14 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L8: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "text", logical_size: 0x10000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "tiles", logical_size: 0x40000, fill_byte: 0x00, ops: O14 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L9: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "text", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "tiles", logical_size: 0x40000, fill_byte: 0x00, ops: O14 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L10: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "text", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "tiles", logical_size: 0x40000, fill_byte: 0x00, ops: O14 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L11: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "text", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "tiles", logical_size: 0x40000, fill_byte: 0x00, ops: O14 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L12: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "text", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "tiles", logical_size: 0x40000, fill_byte: 0x00, ops: O14 },
    RegionLayout { name: "bgmap", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L13: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O15 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "gfx4", logical_size: 0x80000, fill_byte: 0x00, ops: O18 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L14: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O15 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "gfx4", logical_size: 0x80000, fill_byte: 0x00, ops: O18 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L15: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O15 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "gfx4", logical_size: 0x80000, fill_byte: 0x00, ops: O18 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L16: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O19 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O20 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O21 },
    RegionLayout { name: "gfx4", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L17: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O24 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O25 },
    RegionLayout { name: "gfx4", logical_size: 0x80000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L18: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O24 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O25 },
    RegionLayout { name: "gfx4", logical_size: 0x80000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L19: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O24 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O25 },
    RegionLayout { name: "gfx4", logical_size: 0x80000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L20: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O28 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O25 },
    RegionLayout { name: "gfx4", logical_size: 0x80000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L21: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O28 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O25 },
    RegionLayout { name: "gfx4", logical_size: 0x80000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L22: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "gfx1", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx2", logical_size: 0x10000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O30 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L23: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "gfx1", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx2", logical_size: 0x10000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O30 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L24: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "gfx1", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx2", logical_size: 0x10000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O30 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L25: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "gfx1", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx2", logical_size: 0x10000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O30 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L26: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "gfx1", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx2", logical_size: 0x10000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O30 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L27: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "gfx1", logical_size: 0x8000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "gfx2", logical_size: 0x10000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O30 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L28: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "gfx1", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "gfx2", logical_size: 0x10000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "gfx3", logical_size: 0x40000, fill_byte: 0x00, ops: O30 },
    RegionLayout { name: "spritegen", logical_size: 0x40000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "proms", logical_size: 0x100, fill_byte: 0x00, ops: O4 },
];
static L29: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O19 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "audio2", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "gfx1", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "gfx2", logical_size: 0x100000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "gfx3", logical_size: 0x1C0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "gfx4", logical_size: 0x4000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "tilerom", logical_size: 0x40000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "proms", logical_size: 0x320, fill_byte: 0x00, ops: O36 },
];
static L30: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O19 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "protcpu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "audio2", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "gfx1", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "gfx2", logical_size: 0x100000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "gfx3", logical_size: 0x1C0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "gfx4", logical_size: 0x4000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "tilerom", logical_size: 0x40000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "proms", logical_size: 0x320, fill_byte: 0x00, ops: O36 },
];
static L31: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O19 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "protcpu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "audio2", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "gfx1", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "gfx2", logical_size: 0x100000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "gfx3", logical_size: 0x1C0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "gfx4", logical_size: 0x4000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "tilerom", logical_size: 0x40000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "proms", logical_size: 0x320, fill_byte: 0x00, ops: O36 },
];
static L32: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O19 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "audio2", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "gfx1", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "gfx2", logical_size: 0x100000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "gfx3", logical_size: 0x1C0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "gfx4", logical_size: 0x4000, fill_byte: 0x00, ops: O37 },
    RegionLayout { name: "tilerom", logical_size: 0x40000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "proms", logical_size: 0x320, fill_byte: 0x00, ops: O36 },
];
static L33: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O19 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "audio2", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "gfx1", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "gfx2", logical_size: 0x100000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "gfx3", logical_size: 0x1C0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "gfx4", logical_size: 0x4000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "tilerom", logical_size: 0x40000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "proms", logical_size: 0x320, fill_byte: 0x00, ops: O36 },
];
static L34: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "audio2", logical_size: 0x10000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "gfx1", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "gfx2", logical_size: 0x100000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "gfx3", logical_size: 0x1C0000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "gfx4", logical_size: 0x4000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "tilerom", logical_size: 0x40000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "proms", logical_size: 0x320, fill_byte: 0x00, ops: O36 },
];
static L35: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O19 },
    RegionLayout { name: "audiocpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "protcpu", logical_size: 0x1000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "audio2", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "gfx1", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "gfx2", logical_size: 0x100000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "gfx3", logical_size: 0x1C0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "gfx4", logical_size: 0x4000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "tilerom", logical_size: 0x40000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "proms", logical_size: 0x320, fill_byte: 0x00, ops: O36 },
];
static L36: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O39 },
    RegionLayout { name: "gfx", logical_size: 0x400000, fill_byte: 0x00, ops: O40 },
    RegionLayout { name: "audiocpu", logical_size: 0x50000, fill_byte: 0x00, ops: O41 },
];
static L37: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O42 },
    RegionLayout { name: "gfx", logical_size: 0x400000, fill_byte: 0x00, ops: O43 },
    RegionLayout { name: "audiocpu", logical_size: 0x50000, fill_byte: 0x00, ops: O41 },
];
static L38: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "gfx", logical_size: 0x400000, fill_byte: 0x00, ops: O40 },
    RegionLayout { name: "audiocpu", logical_size: 0x50000, fill_byte: 0x00, ops: O41 },
];
static L39: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
];
static L40: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O48 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
];
static L41: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
];
static L42: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O48 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
];
static L43: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O48 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
];
static L44: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O48 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
];
static L45: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
];
static L46: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O48 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
];
static L47: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
];
static L48: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O48 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
];
static L49: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "gfx", logical_size: 0x200000, fill_byte: 0x00, ops: O50 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
];
static L50: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O51 },
    RegionLayout { name: "gfx", logical_size: 0x200000, fill_byte: 0x00, ops: O52 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
];
static L51: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O51 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
    RegionLayout { name: "gfx", logical_size: 0x200000, fill_byte: 0x00, ops: O52 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O53 },
];
static L52: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
    RegionLayout { name: "gfx", logical_size: 0x200000, fill_byte: 0x00, ops: O50 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O53 },
];
static L53: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O51 },
    RegionLayout { name: "audiocpu", logical_size: 0x30000, fill_byte: 0x00, ops: O47 },
    RegionLayout { name: "gfx", logical_size: 0x200000, fill_byte: 0x00, ops: O52 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O53 },
];
static L54: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O54 },
    RegionLayout { name: "gfx", logical_size: 0x400000, fill_byte: 0x00, ops: O55 },
    RegionLayout { name: "gfx2", logical_size: 0x8000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O25 },
];
static L55: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O56 },
    RegionLayout { name: "gfx", logical_size: 0x200000, fill_byte: 0x00, ops: O57 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O54 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O25 },
];
static L56: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O58 },
    RegionLayout { name: "gfx", logical_size: 0x400000, fill_byte: 0x00, ops: O59 },
    RegionLayout { name: "audiocpu", logical_size: 0x20000, fill_byte: 0x00, ops: O60 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O25 },
];
static L57: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "gfx", logical_size: 0x400000, fill_byte: 0x00, ops: O61 },
    RegionLayout { name: "audiocpu", logical_size: 0x20000, fill_byte: 0x00, ops: O60 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O25 },
];
static L58: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "gfx", logical_size: 0x400000, fill_byte: 0x00, ops: O40 },
    RegionLayout { name: "audiocpu", logical_size: 0x20000, fill_byte: 0x00, ops: O60 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
];
static L59: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O62 },
    RegionLayout { name: "gfx", logical_size: 0x200000, fill_byte: 0x00, ops: O63 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O54 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O25 },
];
static L60: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O64 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O65 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O54 },
    RegionLayout { name: "user1", logical_size: 0x20000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
];
static L61: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O66 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O54 },
    RegionLayout { name: "user1", logical_size: 0x20000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
];
static L62: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O67 },
    RegionLayout { name: "gfx", logical_size: 0x400000, fill_byte: 0x00, ops: O43 },
    RegionLayout { name: "audiocpu", logical_size: 0x28000, fill_byte: 0x00, ops: O68 },
    RegionLayout { name: "qsound", logical_size: 0x200000, fill_byte: 0x00, ops: O69 },
];
static L63: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O70 },
    RegionLayout { name: "gfx", logical_size: 0x800000, fill_byte: 0x00, ops: O71 },
    RegionLayout { name: "stars", logical_size: 0x8000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O54 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
];
static L64: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O70 },
    RegionLayout { name: "gfx", logical_size: 0x800000, fill_byte: 0x00, ops: O71 },
    RegionLayout { name: "stars", logical_size: 0x8000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O54 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
];
static L65: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O70 },
    RegionLayout { name: "gfx", logical_size: 0x800000, fill_byte: 0x00, ops: O71 },
    RegionLayout { name: "stars", logical_size: 0x8000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "audiocpu", logical_size: 0x18000, fill_byte: 0x00, ops: O54 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
];
static L66: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x400000, fill_byte: 0x00, ops: O72 },
    RegionLayout { name: "gfx", logical_size: 0x600000, fill_byte: 0x00, ops: O48 },
    RegionLayout { name: "audiocpu", logical_size: 0x28000, fill_byte: 0x00, ops: O68 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "gamecpu", logical_size: 0x8000, fill_byte: 0x00, ops: O1 },
];

/// Per-set MAME-exact logical ROM region unpacking recipes.
pub static ROM_LAYOUTS: &[SetRomLayout] = &[
    SetRomLayout { shortname: "tigeroad", regions: L0 },
    SetRomLayout { shortname: "tigeroadu", regions: L1 },
    SetRomLayout { shortname: "toramich", regions: L2 },
    SetRomLayout { shortname: "tigeroadb", regions: L3 },
    SetRomLayout { shortname: "f1dream", regions: L4 },
    SetRomLayout { shortname: "f1dreamb", regions: L5 },
    SetRomLayout { shortname: "f1dreamba", regions: L6 },
    SetRomLayout { shortname: "pushman", regions: L7 },
    SetRomLayout { shortname: "pushmana", regions: L8 },
    SetRomLayout { shortname: "pushmans", regions: L9 },
    SetRomLayout { shortname: "pushmant", regions: L10 },
    SetRomLayout { shortname: "bballs", regions: L11 },
    SetRomLayout { shortname: "bballsa", regions: L12 },
    SetRomLayout { shortname: "lastduel", regions: L13 },
    SetRomLayout { shortname: "lastduelo", regions: L14 },
    SetRomLayout { shortname: "lastduelj", regions: L15 },
    SetRomLayout { shortname: "lastduelb", regions: L16 },
    SetRomLayout { shortname: "madgear", regions: L17 },
    SetRomLayout { shortname: "madgearj", regions: L18 },
    SetRomLayout { shortname: "ledstorm", regions: L19 },
    SetRomLayout { shortname: "leds2011", regions: L20 },
    SetRomLayout { shortname: "leds2011u", regions: L21 },
    SetRomLayout { shortname: "bionicc", regions: L22 },
    SetRomLayout { shortname: "bionicc1", regions: L23 },
    SetRomLayout { shortname: "bionicc2", regions: L24 },
    SetRomLayout { shortname: "topsecrt", regions: L25 },
    SetRomLayout { shortname: "topsecrt2", regions: L26 },
    SetRomLayout { shortname: "bioniccbl", regions: L27 },
    SetRomLayout { shortname: "bioniccbl2", regions: L28 },
    SetRomLayout { shortname: "sf", regions: L29 },
    SetRomLayout { shortname: "sfua", regions: L30 },
    SetRomLayout { shortname: "sfj", regions: L31 },
    SetRomLayout { shortname: "sfjan", regions: L32 },
    SetRomLayout { shortname: "sfan", regions: L33 },
    SetRomLayout { shortname: "sfp", regions: L34 },
    SetRomLayout { shortname: "sfw", regions: L35 },
    SetRomLayout { shortname: "captcommb2", regions: L36 },
    SetRomLayout { shortname: "knightsb", regions: L37 },
    SetRomLayout { shortname: "knightsb3", regions: L38 },
    SetRomLayout { shortname: "sf2b", regions: L39 },
    SetRomLayout { shortname: "sf2b2", regions: L40 },
    SetRomLayout { shortname: "sf2ceb", regions: L41 },
    SetRomLayout { shortname: "sf2ceb2", regions: L42 },
    SetRomLayout { shortname: "sf2ceb3", regions: L43 },
    SetRomLayout { shortname: "sf2ceb4", regions: L44 },
    SetRomLayout { shortname: "sf2ceb5", regions: L45 },
    SetRomLayout { shortname: "sf2mdt", regions: L46 },
    SetRomLayout { shortname: "sf2mdta", regions: L47 },
    SetRomLayout { shortname: "sf2mdtb", regions: L48 },
    SetRomLayout { shortname: "cawingbl", regions: L49 },
    SetRomLayout { shortname: "cawingb2", regions: L50 },
    SetRomLayout { shortname: "fcrash", regions: L51 },
    SetRomLayout { shortname: "ffightbl", regions: L52 },
    SetRomLayout { shortname: "ffightbla", regions: L53 },
    SetRomLayout { shortname: "kodb", regions: L54 },
    SetRomLayout { shortname: "mtwinsb", regions: L55 },
    SetRomLayout { shortname: "sgyxz", regions: L56 },
    SetRomLayout { shortname: "wofabl", regions: L57 },
    SetRomLayout { shortname: "wofr1bl", regions: L58 },
    SetRomLayout { shortname: "varthb", regions: L59 },
    SetRomLayout { shortname: "sf2stt", regions: L60 },
    SetRomLayout { shortname: "sf2amf", regions: L61 },
    SetRomLayout { shortname: "wofch", regions: L62 },
    SetRomLayout { shortname: "sfach", regions: L63 },
    SetRomLayout { shortname: "sfzch", regions: L64 },
    SetRomLayout { shortname: "sfzbch", regions: L65 },
    SetRomLayout { shortname: "kenseim", regions: L66 },
];

/// Looks up the logical ROM unpacking recipe for `shortname`.
#[must_use]
pub fn find_rom_layout(shortname: &str) -> Option<&'static SetRomLayout> {
    ROM_LAYOUTS.iter().find(|l| l.shortname == shortname)
}
