//! Static ROM set descriptors for all Nichibutsu 8-bit Z80 arcade boards (`mame0289`).
//!
//! Covers 7 driver families, 14 parent sets, and 12 clone sets (26 total sets):
//! - `seicross`: `friskyt` (`friskyta`, `friskytb`), `radrad` (`radradj`), `seicross` (`seicrossa`, `sectrzon`, `sectrzona`, `sectrzont`)
//! - `cop01`: `cop01` (`cop01a`), `mightguy`
//! - `tubep`: `tubep` (`tubepb`), `rjammer`
//! - `gomoku`: `gomoku`
//! - `wiping`: `wiping` (`rugrats`)
//! - `clshroad`: `firebatl`, `clshroad` (`clshroads`, `clshroadd`)
//! - `dacholer`: `dacholer`, `kickboy`, `itaten`
#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver ID for Seicross / Frisky Tom / Radical Radial.
pub const SEICROSS_DRIVER_ID: &str = "seicross";
/// Driver ID for Cop 01 / Mighty Guy.
pub const COP01_DRIVER_ID: &str = "cop01";
/// Driver ID for Tube Panic / Roller Jammer.
pub const TUBEP_DRIVER_ID: &str = "tubep";
/// Driver ID for Gomoku Narabe Renju.
pub const GOMOKU_DRIVER_ID: &str = "gomoku";
/// Driver ID for Wiping / Rug Rats.
pub const WIPING_DRIVER_ID: &str = "wiping";
/// Driver ID for Clash-Road / Fire Battle.
pub const CLSHROAD_DRIVER_ID: &str = "clshroad";
/// Driver ID for Dacholer / Kick Boy / Itazura Tenshi.
pub const DACHOLER_DRIVER_ID: &str = "dacholer";

const HZ_18432_GALAXIAN: f64 = 18_432_000.0 / 3.0 / (384.0 * 264.0); // 60.6060606... Hz
const HZ_TUBEP: f64 = 19_968_000.0 / 4.0 / (320.0 * 264.0); // 59.090909... Hz

const SCREEN_SEICROSS_H: ScreenSpec = ScreenSpec {
    width: 256,
    height: 224,
    refresh_hz: HZ_18432_GALAXIAN,
    orientation: Orientation::Horizontal,
};

const SCREEN_SEICROSS_V: ScreenSpec = ScreenSpec {
    width: 256,
    height: 224,
    refresh_hz: HZ_18432_GALAXIAN,
    orientation: Orientation::Rotate90,
};

const SCREEN_256X224_60_H: ScreenSpec =
    ScreenSpec { width: 256, height: 224, refresh_hz: 60.0, orientation: Orientation::Horizontal };

const SCREEN_256X224_60_V90: ScreenSpec =
    ScreenSpec { width: 256, height: 224, refresh_hz: 60.0, orientation: Orientation::Rotate90 };

const SCREEN_256X224_60_V270: ScreenSpec =
    ScreenSpec { width: 256, height: 224, refresh_hz: 60.0, orientation: Orientation::Rotate270 };

const SCREEN_TUBEP: ScreenSpec = ScreenSpec {
    width: 256,
    height: 224,
    refresh_hz: HZ_TUBEP,
    orientation: Orientation::Horizontal,
};

const SCREEN_288X224_V90: ScreenSpec = ScreenSpec {
    width: 288,
    height: 224,
    refresh_hz: HZ_18432_GALAXIAN,
    orientation: Orientation::Rotate90,
};

const SCREEN_288X224_H: ScreenSpec = ScreenSpec {
    width: 288,
    height: 224,
    refresh_hz: HZ_18432_GALAXIAN,
    orientation: Orientation::Horizontal,
};

const fn rom(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

const fn rom_flags(
    name: &'static str,
    offset: usize,
    size: usize,
    crc32: u32,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

const fn reg(name: &'static str, total_size: usize, entries: &'static [RomEntry]) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte: 0, entries }
}

// ============================================================================
// 1. Seicross / Frisky Tom / Radical Radial (`seicross.cpp`)
// ============================================================================

static FRISKYT_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x7800,
        &[
            rom("ftom.01", 0x0000, 0x1000, 0xBCE5D486),
            rom("ftom.02", 0x1000, 0x1000, 0x63157D6E),
            rom("ftom.03", 0x2000, 0x1000, 0xC8D9EF2C),
            rom("ftom.04", 0x3000, 0x1000, 0x23A01AAC),
            rom("ftom.05", 0x4000, 0x1000, 0xBFAF702A),
            rom("ftom.06", 0x5000, 0x1000, 0xBCE70B9C),
            rom("ftom.07", 0x6000, 0x1000, 0xB2EF303A),
            rom("ft8_8.rom", 0x7000, 0x0800, 0x10461A24),
        ],
    ),
    reg(
        "gfx",
        0x4000,
        &[
            rom("ftom.11", 0x0000, 0x1000, 0x1EC6FF65),
            rom("ftom.12", 0x1000, 0x1000, 0x3B8F40B5),
            rom("ftom.09", 0x2000, 0x1000, 0x60642F25),
            rom("ftom.10", 0x3000, 0x1000, 0x07B9DCFC),
        ],
    ),
    reg(
        "proms",
        0x0040,
        &[rom("ft.9c", 0x0000, 0x0020, 0x0032167E), rom("ft.9b", 0x0020, 0x0020, 0x6B364E69)],
    ),
];

static FRISKYTA_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x7800,
        &[
            rom("ft.01", 0x0000, 0x1000, 0x0EA46E19),
            rom("ft.02", 0x1000, 0x1000, 0x4F7B8662),
            rom("ft.03", 0x2000, 0x1000, 0x1EB1B77C),
            rom("ft.04", 0x3000, 0x1000, 0xB5C5400D),
            rom("ft.05", 0x4000, 0x1000, 0xB465BE8A),
            rom("ft.06", 0x5000, 0x1000, 0x90141317),
            rom("ft.07", 0x6000, 0x1000, 0x0BA02B2E),
            rom("ft8_8.rom", 0x7000, 0x0800, 0x10461A24),
        ],
    ),
    reg(
        "gfx",
        0x4000,
        &[
            rom("ft.11", 0x0000, 0x1000, 0x956D924A),
            rom("ft.12", 0x1000, 0x1000, 0xC028D3B8),
            rom("ftom.09", 0x2000, 0x1000, 0x60642F25),
            rom("ftom.10", 0x3000, 0x1000, 0x07B9DCFC),
        ],
    ),
    reg(
        "proms",
        0x0040,
        &[rom("ft.9c", 0x0000, 0x0020, 0x0032167E), rom("ft.9b", 0x0020, 0x0020, 0x6B364E69)],
    ),
];

static FRISKYTB_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x7800,
        &[
            rom("1.3a", 0x0000, 0x1000, 0x554BDB0F),
            rom("2.3b", 0x1000, 0x1000, 0x0658633A),
            rom("3.3d", 0x2000, 0x1000, 0xC8DE15FF),
            rom("4.3e", 0x3000, 0x1000, 0x970E5D2B),
            rom("5.3f", 0x4000, 0x1000, 0x45C8BD32),
            rom("6.3h", 0x5000, 0x1000, 0x2C1B7ECC),
            rom("7.3i", 0x6000, 0x1000, 0xAA36A6B8),
            rom("8.3j", 0x7000, 0x0800, 0x10461A24),
        ],
    ),
    reg(
        "gfx",
        0x4000,
        &[
            rom("11.7l", 0x0000, 0x1000, 0xCAA93315),
            rom("12.7n", 0x1000, 0x1000, 0xC028D3B8),
            rom("9.7h", 0x2000, 0x1000, 0x60642F25),
            rom("10.7j", 0x3000, 0x1000, 0x07B9DCFC),
        ],
    ),
    reg(
        "proms",
        0x0040,
        &[rom("ft.9c", 0x0000, 0x0020, 0x0032167E), rom("ft.9b", 0x0020, 0x0020, 0x6B364E69)],
    ),
];

static RADRAD_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x7800,
        &[
            rom("1.3a", 0x0000, 0x1000, 0xB1E958CA),
            rom("2.3b", 0x1000, 0x1000, 0x30BA76B3),
            rom("3.3c", 0x2000, 0x1000, 0x1C9F397B),
            rom("4.3d", 0x3000, 0x1000, 0x453966A3),
            rom("5.3e", 0x4000, 0x1000, 0xC337C4BD),
            rom("6.3f", 0x5000, 0x1000, 0x06E15B59),
            rom("7.3g", 0x6000, 0x1000, 0x02B1F9C9),
            rom("8.3h", 0x7000, 0x0800, 0x911C90E8),
        ],
    ),
    reg(
        "gfx",
        0x4000,
        &[
            rom("11.l7", 0x0000, 0x1000, 0x4ACE7AFB),
            rom("12.n7", 0x1000, 0x1000, 0xB19B8473),
            rom("9.j7", 0x2000, 0x1000, 0x229939A3),
            rom("10.j7", 0x3000, 0x1000, 0x79237913),
        ],
    ),
    reg(
        "proms",
        0x0040,
        &[rom("clr.9c", 0x0000, 0x0020, 0xC9D88422), rom("clr.9b", 0x0020, 0x0020, 0xEE81AF16)],
    ),
    reg("plds", 0x0100, &[rom_flags("pal16h2.2b", 0x0000, 0x0044, 0xA356803A, RomFlags::OPTIONAL)]),
];

static RADRADJ_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x8000,
        &[
            rom("1.3a", 0x0000, 0x1000, 0xB1E958CA),
            rom("2.3b", 0x1000, 0x1000, 0x30BA76B3),
            rom("3.3d", 0x2000, 0x1000, 0x1C9F397B),
            rom("4.3d", 0x3000, 0x1000, 0x453966A3),
            rom("5.3f", 0x4000, 0x1000, 0xC337C4BD),
            rom("6.3h", 0x5000, 0x1000, 0x06E15B59),
            rom("7.3i", 0x6000, 0x1000, 0x02B1F9C9),
            // 2732 with identical 0x800 halves (`ROM_LOAD` + `ROM_CONTINUE` at 0x7000).
            rom("8.3j", 0x7000, 0x1000, 0xBC9C7FAE),
        ],
    ),
    reg(
        "gfx",
        0x4000,
        &[
            rom("11.7k", 0x0000, 0x1000, 0xC75B96DA),
            rom("12.7m", 0x1000, 0x1000, 0x83F35C05),
            rom("9.7h", 0x2000, 0x1000, 0xF2DA3954),
            rom("10.7j", 0x3000, 0x1000, 0x79237913),
        ],
    ),
    reg(
        "proms",
        0x0040,
        &[
            rom_flags("clr.9c", 0x0000, 0x0020, 0xC9D88422, RomFlags::BAD_DUMP),
            rom_flags("clr.9b", 0x0020, 0x0020, 0xEE81AF16, RomFlags::BAD_DUMP),
        ],
    ),
    reg(
        "plds",
        0x0100,
        &[rom_flags(
            "pal16h2.2b",
            0x0000,
            0x0044,
            0xA356803A,
            RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
        )],
    ),
];

static SEICROSS_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x7800,
        &[
            rom("smc1", 0x0000, 0x1000, 0xF6C3AECA),
            rom("smc2", 0x1000, 0x1000, 0x0EC6C218),
            rom("smc3", 0x2000, 0x1000, 0xCEB3C8F4),
            rom("smc4", 0x3000, 0x1000, 0x3112AF59),
            rom("smc5", 0x4000, 0x1000, 0xB494A993),
            rom("smc6", 0x5000, 0x1000, 0x09D5B9DA),
            rom("smc7", 0x6000, 0x1000, 0x13052B03),
            rom("smc8", 0x7000, 0x0800, 0x2093461D),
        ],
    ),
    reg(
        "gfx",
        0x4000,
        &[
            rom("sz11.7k", 0x0000, 0x1000, 0xFBD9B91D),
            rom("smcd", 0x1000, 0x1000, 0xC3C953C4),
            rom("sz9.7j", 0x2000, 0x1000, 0x4819F0CD),
            rom("sz10.7h", 0x3000, 0x1000, 0x4C268778),
        ],
    ),
    reg(
        "proms",
        0x0040,
        &[rom("sz73.10c", 0x0000, 0x0020, 0x4D218A3C), rom("sz74.10b", 0x0020, 0x0020, 0xC550531C)],
    ),
    reg("plds", 0x0100, &[rom_flags("pal16h2.3b", 0x0000, 0x0044, 0xE1A6A86D, RomFlags::OPTIONAL)]),
];

static SEICROSSA_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x8000,
        &[
            rom("sr-1.3a", 0x0000, 0x1000, 0xF0A45CB4),
            rom("sr-2.3b", 0x1000, 0x1000, 0xFEA68DDB),
            rom("sr-3.3d", 0x2000, 0x1000, 0xBAAD4294),
            rom("sr-4.3e", 0x3000, 0x1000, 0x75F2CA75),
            rom("sr-5.3f", 0x4000, 0x1000, 0xDC14F2C8),
            rom("sr-6.3g", 0x5000, 0x1000, 0x397A38C5),
            rom("sr-7.3i", 0x6000, 0x1000, 0x220A0919),
            rom("sr-8.3j", 0x7000, 0x1000, 0x2A95AD44),
        ],
    ),
    reg(
        "gfx",
        0x4000,
        &[
            rom("sr-11.7l", 0x0000, 0x1000, 0xFBD9B91D),
            rom("sr-12.7n", 0x1000, 0x1000, 0xC3C953C4),
            rom("sr-9.7h", 0x2000, 0x1000, 0x4819F0CD),
            rom("sr-10.7j", 0x3000, 0x1000, 0x4C268778),
        ],
    ),
    reg(
        "proms",
        0x0040,
        &[rom("sr-3.9c", 0x0000, 0x0020, 0x4D218A3C), rom("sr-4.9b", 0x0020, 0x0020, 0x969BEB4C)],
    ),
    reg(
        "plds",
        0x0100,
        &[rom_flags(
            "pal16h2.3b",
            0x0000,
            0x0044,
            0xE1A6A86D,
            RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
        )],
    ),
];

static SECTRZON_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x7800,
        &[
            rom("sz1.3a", 0x0000, 0x1000, 0xF6C3AECA),
            rom("sz2.3c", 0x1000, 0x1000, 0xF167F10E),
            rom("sz3.3d", 0x2000, 0x1000, 0xCEB3C8F4),
            rom("sz4.3e", 0x3000, 0x1000, 0x3112AF59),
            rom("sz5.3fg", 0x4000, 0x1000, 0xB494A993),
            rom("sz6.3h", 0x5000, 0x1000, 0x09D5B9DA),
            rom("sz7.3i", 0x6000, 0x1000, 0x13052B03),
            rom("sz8.3j", 0x7000, 0x0800, 0x019F9651),
        ],
    ),
    reg(
        "gfx",
        0x4000,
        &[
            rom("sz11.7k", 0x0000, 0x1000, 0xFBD9B91D),
            rom("sz12.7m", 0x1000, 0x1000, 0x2BDEF9AD),
            rom("sz9.7j", 0x2000, 0x1000, 0x4819F0CD),
            rom("sz10.7h", 0x3000, 0x1000, 0x4C268778),
        ],
    ),
    reg(
        "proms",
        0x0040,
        &[
            rom_flags("sz73.10c", 0x0000, 0x0020, 0x4D218A3C, RomFlags::BAD_DUMP),
            rom_flags("sz74.10b", 0x0020, 0x0020, 0xC550531C, RomFlags::BAD_DUMP),
        ],
    ),
    reg(
        "plds",
        0x0100,
        &[rom_flags(
            "pal16h2.3b",
            0x0000,
            0x0044,
            0xE1A6A86D,
            RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
        )],
    ),
];

static SECTRZONA_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x7800,
        &[
            rom("sz1.3a", 0x0000, 0x1000, 0xF0A45CB4),
            rom("sz2.3c", 0x1000, 0x1000, 0xFEA68DDB),
            rom("sz3.3d", 0x2000, 0x1000, 0xBAAD4294),
            rom("sz4.3e", 0x3000, 0x1000, 0x75F2CA75),
            rom("sz5.3fg", 0x4000, 0x1000, 0xDC14F2C8),
            rom("sz6.3h", 0x5000, 0x1000, 0x397A38C5),
            rom("sz7.3i", 0x6000, 0x1000, 0x7B34DC1C),
            rom("sz8.3j", 0x7000, 0x0800, 0x9933526A),
        ],
    ),
    reg(
        "gfx",
        0x4000,
        &[
            rom("sz11.7k", 0x0000, 0x1000, 0xFBD9B91D),
            rom("sz12.7m", 0x1000, 0x1000, 0x2BDEF9AD),
            rom("sz9.7j", 0x2000, 0x1000, 0x4819F0CD),
            rom("sz10.7h", 0x3000, 0x1000, 0x4C268778),
        ],
    ),
    reg(
        "proms",
        0x0040,
        &[rom("sz73.10c", 0x0000, 0x0020, 0x4D218A3C), rom("sz74.10b", 0x0020, 0x0020, 0xC550531C)],
    ),
    reg("plds", 0x0100, &[rom_flags("pal16h2.3b", 0x0000, 0x0044, 0xE1A6A86D, RomFlags::OPTIONAL)]),
];

static SECTRZONT_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x8000,
        &[
            rom("czt_1.bin", 0x0000, 0x1000, 0xF0A45CB4),
            rom("czt_2.bin", 0x1000, 0x1000, 0xFEA68DDB),
            rom("czt_3.bin", 0x2000, 0x1000, 0xBAAD4294),
            rom("czt_4.bin", 0x3000, 0x1000, 0x75F2CA75),
            rom("czt_5.bin", 0x4000, 0x1000, 0xDC14F2C8),
            rom("czt_6.bin", 0x5000, 0x1000, 0x397A38C5),
            rom("czt_7.bin", 0x6000, 0x1000, 0x7B34DC1C),
            rom("czt_8.bin", 0x7000, 0x1000, 0x673A20E7),
        ],
    ),
    reg(
        "gfx",
        0x4000,
        &[
            rom("czt_11.bin", 0x0000, 0x1000, 0xFBD9B91D),
            rom("czt_12.bin", 0x1000, 0x1000, 0x2BDEF9AD),
            rom("czt_9.bin", 0x2000, 0x1000, 0x4819F0CD),
            rom("czt_10.bin", 0x3000, 0x1000, 0x4C268778),
        ],
    ),
    reg(
        "proms",
        0x0040,
        &[
            rom("czt_2_82s123.bin", 0x0000, 0x0020, 0x4D218A3C),
            rom("czt_1_82s123.bin", 0x0020, 0x0020, 0xC550531C),
        ],
    ),
    reg(
        "plds",
        0x0100,
        &[rom_flags("czt_pal16h2cn.bin", 0x0000, 0x0044, 0x7EDEC1ED, RomFlags::OPTIONAL)],
    ),
];

// ============================================================================
// 2. Cop 01 / Mighty Guy (`cop01.cpp`)
// ============================================================================

static COP01_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x10000,
        &[
            rom("cop01.2b", 0x0000, 0x4000, 0x5C2734AB),
            rom("cop02.4b", 0x4000, 0x4000, 0x9C7336EF),
            rom("cop03.5b", 0x8000, 0x4000, 0x2566C8BF),
        ],
    ),
    reg(
        "audiocpu",
        0x10000,
        &[
            rom("cop15.17b", 0x0000, 0x4000, 0x6A5F08FA),
            rom("cop16.18b", 0x4000, 0x4000, 0x56BF6946),
        ],
    ),
    reg("chars", 0x2000, &[rom("cop14.15g", 0x0000, 0x2000, 0x066D1C55)]),
    reg(
        "tiles",
        0x8000,
        &[
            rom("cop04.15c", 0x0000, 0x4000, 0x622D32E6),
            rom("cop05.16c", 0x4000, 0x4000, 0xC6AC5A35),
        ],
    ),
    reg(
        "sprites",
        0x10000,
        &[
            rom("cop06.3g", 0x0000, 0x2000, 0xF1C1F4A5),
            rom("cop07.5g", 0x2000, 0x2000, 0x11DB7B72),
            rom("cop08.6g", 0x4000, 0x2000, 0xA63DDDA6),
            rom("cop09.8g", 0x6000, 0x2000, 0x855A2EC3),
            rom("cop10.3e", 0x8000, 0x2000, 0x444CB19D),
            rom("cop11.5e", 0xA000, 0x2000, 0x9078BC04),
            rom("cop12.6e", 0xC000, 0x2000, 0x257A6706),
            rom("cop13.8e", 0xE000, 0x2000, 0x07C4EA66),
        ],
    ),
    reg(
        "proms",
        0x0600,
        &[
            rom("copproma.13d", 0x0000, 0x0100, 0x97F68A7A),
            rom("coppromb.14d", 0x0100, 0x0100, 0x39A40B4C),
            rom("coppromc.15d", 0x0200, 0x0100, 0x8181748B),
            rom("coppromd.19d", 0x0300, 0x0100, 0x6A63DBB8),
            rom("copprome.2e", 0x0400, 0x0100, 0x214392FA),
            rom_flags("13b", 0x0500, 0x0100, 0, RomFlags::NO_DUMP.with(RomFlags::OPTIONAL)),
        ],
    ),
];

static COP01A_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x10000,
        &[
            rom("cop01alt.001", 0x0000, 0x4000, 0xA13EE0D3),
            rom("cop01alt.002", 0x4000, 0x4000, 0x20BAD28E),
            rom("cop01alt.003", 0x8000, 0x4000, 0xA7E10B79),
        ],
    ),
    reg(
        "audiocpu",
        0x10000,
        &[
            rom("cop01alt.015", 0x0000, 0x4000, 0x95BE9270),
            rom("cop01alt.016", 0x4000, 0x4000, 0xC20BF649),
        ],
    ),
    reg("chars", 0x2000, &[rom("cop01alt.014", 0x0000, 0x2000, 0xEDD8A474)]),
    reg(
        "tiles",
        0x8000,
        &[
            rom("cop04.15c", 0x0000, 0x4000, 0x622D32E6),
            rom("cop05.16c", 0x4000, 0x4000, 0xC6AC5A35),
        ],
    ),
    reg(
        "sprites",
        0x10000,
        &[
            rom("cop01alt.006", 0x0000, 0x2000, 0xCAC7DAC8),
            rom("cop07.5g", 0x2000, 0x2000, 0x11DB7B72),
            rom("cop08.6g", 0x4000, 0x2000, 0xA63DDDA6),
            rom("cop09.8g", 0x6000, 0x2000, 0x855A2EC3),
            rom("cop01alt.010", 0x8000, 0x2000, 0x94AEE9D6),
            rom("cop11.5e", 0xA000, 0x2000, 0x9078BC04),
            rom("cop12.6e", 0xC000, 0x2000, 0x257A6706),
            rom("cop13.8e", 0xE000, 0x2000, 0x07C4EA66),
        ],
    ),
    reg(
        "proms",
        0x0600,
        &[
            rom("copproma.13d", 0x0000, 0x0100, 0x97F68A7A),
            rom("coppromb.14d", 0x0100, 0x0100, 0x39A40B4C),
            rom("coppromc.15d", 0x0200, 0x0100, 0x8181748B),
            rom("coppromd.19d", 0x0300, 0x0100, 0x6A63DBB8),
            rom("copprome.2e", 0x0400, 0x0100, 0x214392FA),
            rom_flags("13b", 0x0500, 0x0100, 0, RomFlags::NO_DUMP.with(RomFlags::OPTIONAL)),
        ],
    ),
];

static MIGHTGUY_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x10000,
        &[
            rom("1.2b", 0x0000, 0x4000, 0xBC8E4557),
            rom("2.4b", 0x4000, 0x4000, 0xFB73D684),
            rom("3.5b", 0x8000, 0x4000, 0xB14B6AB8),
        ],
    ),
    reg("audiocpu", 0x10000, &[rom("11.15b", 0x0000, 0x4000, 0x576183EA)]),
    reg("prot_chip", 0x8000, &[rom("10.ic2", 0x0000, 0x8000, 0x1A5D2BB1)]),
    reg("chars", 0x2000, &[rom("10.15g", 0x0000, 0x2000, 0x17874300)]),
    reg(
        "tiles",
        0x8000,
        &[rom("4.15c", 0x0000, 0x4000, 0x84D29E76), rom("5.16c", 0x4000, 0x4000, 0xF7BB8D82)],
    ),
    reg(
        "sprites",
        0x14000,
        &[
            rom("6.3g", 0x0000, 0x2000, 0x6FF88615),
            rom("7.8g", 0x2000, 0x8000, 0xE79EA66F),
            rom("8.3e", 0xA000, 0x2000, 0x29F6EB44),
            rom("9.8e", 0xC000, 0x8000, 0xB9F64C6F),
        ],
    ),
    reg(
        "proms",
        0x0600,
        &[
            rom("clr.13d", 0x0000, 0x0100, 0xC4CF0BDD),
            rom("clr.14d", 0x0100, 0x0100, 0x5B3B8A9B),
            rom("clr.15d", 0x0200, 0x0100, 0x6C072A64),
            rom("clr.19d", 0x0300, 0x0100, 0x19B66AC6),
            rom("2e", 0x0400, 0x0100, 0xD9C45126),
            rom_flags("13b", 0x0500, 0x0100, 0x4A6F9A6D, RomFlags::OPTIONAL),
        ],
    ),
];

// ============================================================================
// 3. Tube Panic / Roller Jammer (`tubep.cpp`)
// ============================================================================

static TUBEP_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x10000,
        &[
            rom("tp-p.5", 0x0000, 0x2000, 0xD5E0CC2F),
            rom("tp-p.6", 0x2000, 0x2000, 0x97B791A0),
            rom("tp-p.7", 0x4000, 0x2000, 0xADD9983E),
            rom("tp-p.8", 0x6000, 0x2000, 0xB3793CB5),
        ],
    ),
    reg(
        "slave",
        0x10000,
        &[
            rom("tp-p.1", 0x0000, 0x2000, 0xB4020FCC),
            rom("tp-p.2", 0x2000, 0x2000, 0xA69862D6),
            rom("tp-p.3", 0x4000, 0x2000, 0xF1D86E00),
            rom("tp-p.4", 0x6000, 0x2000, 0x0A1027BC),
        ],
    ),
    reg(
        "soundcpu",
        0x10000,
        &[rom("tp-s.1", 0x0000, 0x2000, 0x78964FCC), rom("tp-s.2", 0x2000, 0x2000, 0x61232E29)],
    ),
    reg(
        "mcu",
        0x10000,
        &[rom("tp-g5.e1", 0xC000, 0x2000, 0x9F375B27), rom("tp-g6.d1", 0xE000, 0x2000, 0x3EA127B8)],
    ),
    reg(
        "background",
        0xC000,
        &[
            rom("tp-b.1", 0x0000, 0x2000, 0xFDA355E0),
            rom("tp-b.2", 0x2000, 0x2000, 0xCBE30149),
            rom("tp-b.3", 0x4000, 0x2000, 0xF5D118E7),
            rom("tp-b.4", 0x6000, 0x2000, 0x01952144),
            rom("tp-b.5", 0x8000, 0x2000, 0x4DABEA43),
            rom("tp-b.6", 0xA000, 0x2000, 0x01952144),
        ],
    ),
    reg(
        "sprites",
        0x18000,
        &[
            rom("tp-c.1", 0x0000, 0x2000, 0xEC002AF2),
            rom("tp-c.2", 0x2000, 0x2000, 0xC44F7128),
            rom("tp-c.3", 0x4000, 0x2000, 0x4146B0C9),
            rom("tp-c.4", 0x6000, 0x2000, 0x552B58CF),
            rom("tp-c.5", 0x8000, 0x2000, 0x2BB481D7),
            rom("tp-c.6", 0xA000, 0x2000, 0xC07A4338),
            rom("tp-c.7", 0xC000, 0x2000, 0x87B8700A),
            rom("tp-c.8", 0xE000, 0x2000, 0xA6497A03),
            rom("tp-g4.d10", 0x10000, 0x1000, 0x40A1FE00),
            rom("tp-g1.e13", 0x12000, 0x1000, 0x4A7407A2),
            rom("tp-g2.f13", 0x13000, 0x1000, 0xF0B26C2E),
            rom("tp-g7.h2", 0x14000, 0x2000, 0x105CB9E4),
            rom("tp-g8.i2", 0x16000, 0x2000, 0x27E5E6C1),
        ],
    ),
    reg("text", 0x1000, &[rom("tp-g3.c10", 0x0000, 0x1000, 0x657A465D)]),
    reg(
        "proms",
        0x0040,
        &[rom("tp-2.c12", 0x0000, 0x0020, 0xAC7E582F), rom("tp-1.c13", 0x0020, 0x0020, 0xCD0910D6)],
    ),
];

static TUBEPB_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x10000,
        &[
            rom("a15.bin", 0x0000, 0x1000, 0x806370A8),
            rom("a16.bin", 0x1000, 0x1000, 0x0917FB76),
            rom("a13.bin", 0x2000, 0x1000, 0x6E4BB47E),
            rom("a14.bin", 0x3000, 0x1000, 0x3DF78441),
            rom("a11.bin", 0x4000, 0x1000, 0x2B557E49),
            rom("a12.bin", 0x5000, 0x1000, 0xD04A548E),
            rom("a9.bin", 0x6000, 0x1000, 0xA20DE3D1),
            rom("a10.bin", 0x7000, 0x1000, 0x033BA70C),
        ],
    ),
    reg(
        "slave",
        0x10000,
        &[
            rom("a1.bin", 0x0000, 0x1000, 0x8A68523D),
            rom("a2.bin", 0x1000, 0x1000, 0xD15A8645),
            rom("a3.bin", 0x2000, 0x1000, 0x7ACF777C),
            rom("a4.bin", 0x3000, 0x1000, 0x8F2BED23),
            rom("a5.bin", 0x4000, 0x1000, 0x8BA045F0),
            rom("a6.bin", 0x5000, 0x1000, 0x8672AB0F),
            rom("a7.bin", 0x6000, 0x1000, 0x417DD321),
            rom("a8.bin", 0x7000, 0x1000, 0xD26AB4C0),
        ],
    ),
    reg(
        "soundcpu",
        0x10000,
        &[rom("15.bin", 0x0000, 0x2000, 0x78964FCC), rom("16.bin", 0x2000, 0x2000, 0x61232E29)],
    ),
    reg(
        "mcu",
        0x10000,
        &[rom("5.bin", 0xC000, 0x2000, 0x9F375B27), rom("6.bin", 0xE000, 0x2000, 0x46A273B5)],
    ),
    reg(
        "background",
        0xC000,
        &[
            rom("9.bin", 0x0000, 0x2000, 0xFDA355E0),
            rom("10.bin", 0x2000, 0x2000, 0x0CCB23B0),
            rom("11.bin", 0x4000, 0x2000, 0xF5D118E7),
            rom("12.bin", 0x6000, 0x2000, 0x01952144),
            rom("13.bin", 0x8000, 0x2000, 0x4DABEA43),
            rom("14.bin", 0xA000, 0x2000, 0x01952144),
        ],
    ),
    reg(
        "sprites",
        0x18000,
        &[
            rom("d1.bin", 0x0000, 0x1000, 0x702348D7),
            rom("d2.bin", 0x1000, 0x1000, 0x47601E8B),
            rom("d3.bin", 0x2000, 0x1000, 0xCAAD3EE2),
            rom("d4.bin", 0x3000, 0x1000, 0xBA5D8666),
            rom("d5.bin", 0x4000, 0x1000, 0xCC709B7F),
            rom("d6.bin", 0x5000, 0x1000, 0xB9BE626A),
            rom("d7.bin", 0x6000, 0x1000, 0x934E09D4),
            rom("d8.bin", 0x7000, 0x1000, 0x7E1970A0),
            rom("d15.bin", 0x8000, 0x1000, 0xF1F15364),
            rom("d16.bin", 0x9000, 0x1000, 0x05C52829),
            rom("d13.bin", 0xA000, 0x1000, 0x7C0B9E16),
            rom("d14.bin", 0xB000, 0x1000, 0x81B31170),
            rom("d11.bin", 0xC000, 0x1000, 0x9E07EF70),
            rom("d12.bin", 0xD000, 0x1000, 0x77E72279),
            rom("d9.bin", 0xE000, 0x1000, 0x7A0EDEA8),
            rom("d10.bin", 0xF000, 0x1000, 0x0C1C2CB1),
            rom("4.bin", 0x10000, 0x1000, 0x40A1FE00),
            rom("1.bin", 0x12000, 0x1000, 0x4A7407A2),
            rom("2.bin", 0x13000, 0x1000, 0xF0B26C2E),
            rom("7.bin", 0x14000, 0x2000, 0x105CB9E4),
            rom("8.bin", 0x16000, 0x2000, 0x27E5E6C1),
        ],
    ),
    reg("text", 0x1000, &[rom("3.bin", 0x0000, 0x1000, 0x657A465D)]),
    reg(
        "proms",
        0x0040,
        &[
            rom("prom6331.b", 0x0000, 0x0020, 0xAC7E582F),
            rom("prom6331.a", 0x0020, 0x0020, 0xCD0910D6),
        ],
    ),
];

static RJAMMER_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x10000,
        &[
            rom("tp-p.1", 0x0000, 0x2000, 0x93EEED67),
            rom("tp-p.2", 0x2000, 0x2000, 0xED2830C4),
            rom("tp-p.3", 0x4000, 0x2000, 0xE29F25E3),
            // 0x4000 bytes loaded at 0x6000; driver swaps 0x6000..0x8000 and 0x8000..0xA000
            // to match `ROM_LOAD(..., 0x8000, 0x2000); ROM_CONTINUE(0x6000, 0x2000)`.
            rom("tp-p.4", 0x6000, 0x4000, 0x6ED71FBC),
        ],
    ),
    reg(
        "slave",
        0x10000,
        &[
            rom("tp-p.8", 0x0000, 0x2000, 0x388B9C66),
            rom("tp-p.7", 0x2000, 0x2000, 0x595030BB),
            rom("tp-p.6", 0x4000, 0x2000, 0xB5AA0F89),
            rom("tp-p.5", 0x6000, 0x2000, 0x56EAE9AC),
        ],
    ),
    reg(
        "soundcpu",
        0x10000,
        &[
            rom("tp-b1.6d", 0x0000, 0x2000, 0xB1C2525C),
            rom("tp-s3.4d", 0x2000, 0x2000, 0x90C9D0B9),
            rom("tp-s2.2d", 0x4000, 0x2000, 0x444B6A1D),
            rom("tp-s1.1d", 0x6000, 0x2000, 0x391097CD),
        ],
    ),
    reg(
        "mcu",
        0x10000,
        &[rom("tp-g7.e1", 0xC000, 0x2000, 0x9F375B27), rom("tp-g8.d1", 0xE000, 0x2000, 0x2E619FEC)],
    ),
    reg(
        "background",
        0x7000,
        &[
            rom("tp-b3.13d", 0x0000, 0x1000, 0xB80EF399),
            rom("tp-b5.11b", 0x1000, 0x2000, 0x0F260BFE),
            rom("tp-b2.11d", 0x3000, 0x2000, 0x8CD2C917),
            rom("tp-b4.19c", 0x5000, 0x2000, 0x6600F306),
        ],
    ),
    reg(
        "sprites",
        0x18000,
        &[
            rom("tp-c.8", 0x0000, 0x2000, 0x9F31ECB5),
            rom("tp-c.7", 0x2000, 0x2000, 0xCBF093F1),
            rom("tp-c.6", 0x4000, 0x2000, 0x11F9752B),
            rom("tp-c.5", 0x6000, 0x2000, 0x513F8777),
            rom("tp-c.1", 0x8000, 0x2000, 0xEF573117),
            rom("tp-c.2", 0xA000, 0x2000, 0x1D29F1E6),
            rom("tp-c.3", 0xC000, 0x2000, 0x086511A7),
            rom("tp-c.4", 0xE000, 0x2000, 0x49F372EA),
            rom("tp-g3.d10", 0x10000, 0x1000, 0x1F2ABEC5),
            rom("tp-g2.e13", 0x12000, 0x1000, 0x4A7407A2),
            rom("tp-g1.f13", 0x13000, 0x1000, 0xF0B26C2E),
            rom("tp-g6.h2", 0x14000, 0x2000, 0x105CB9E4),
            rom("tp-g5.i2", 0x16000, 0x2000, 0x27E5E6C1),
        ],
    ),
    reg("text", 0x1000, &[rom("tp-g4.c10", 0x0000, 0x1000, 0x99E72549)]),
    reg(
        "proms",
        0x0040,
        &[rom("16b", 0x0000, 0x0020, 0x9A12873A), rom("16a", 0x0020, 0x0020, 0x90222A71)],
    ),
];

// ============================================================================
// 4. Gomoku Narabe Renju (`gomoku.cpp`)
// ============================================================================

static GOMOKU_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x10000,
        &[
            rom("rj_1.7a", 0x0000, 0x1000, 0xED20D539),
            rom("rj_2.7c", 0x1000, 0x1000, 0x26A28516),
            rom("rj_3.7d", 0x2000, 0x1000, 0xD05DB072),
            rom("rj_4.7f", 0x3000, 0x1000, 0x6E3D1C18),
            rom("rj_5.4e", 0x4000, 0x0800, 0xEAF541B4),
        ],
    ),
    reg("chars", 0x1000, &[rom("rj_6.4r", 0x0000, 0x1000, 0xED26AE36)]),
    reg("gomoku", 0x1000, &[rom("rj_7.3c", 0x0000, 0x1000, 0xD1ED1365)]),
    reg(
        "proms",
        0x0040,
        &[
            rom("rj_prom.1m", 0x0000, 0x0020, 0x5DA2F2BD),
            rom("rj_prom.1l", 0x0020, 0x0020, 0xFE4EF393),
        ],
    ),
    reg("bg_x", 0x0100, &[rom("rj_prom.8n", 0x0000, 0x0100, 0x9BA43222)]),
    reg("bg_y", 0x0100, &[rom("rj_prom.7p", 0x0000, 0x0100, 0x5B5464F8)]),
    reg("bg_d", 0x0100, &[rom("rj_prom.7r", 0x0000, 0x0100, 0x3004585A)]),
    reg(
        "unkprom",
        0x0020,
        &[rom_flags("rj_prom.9k", 0x0000, 0x0020, 0xCFF72923, RomFlags::OPTIONAL)],
    ),
];

// ============================================================================
// 5. Wiping / Rug Rats (`wiping.cpp`)
// ============================================================================

static WIPING_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x10000,
        &[
            rom("1", 0x0000, 0x2000, 0xB55D0D19),
            rom("2", 0x2000, 0x2000, 0xB1F96E47),
            rom("3", 0x4000, 0x2000, 0xC67BAB5A),
        ],
    ),
    reg("audiocpu", 0x10000, &[rom("4", 0x0000, 0x1000, 0xA1547E18)]),
    reg("chars", 0x1000, &[rom("8", 0x0000, 0x1000, 0x601160F6)]),
    reg("sprites", 0x2000, &[rom("7", 0x0000, 0x2000, 0x2C2CC054)]),
    reg(
        "proms",
        0x0220,
        &[
            rom("wip-g13.bin", 0x0000, 0x0020, 0xB858B897),
            rom("wip-f4.bin", 0x0020, 0x0100, 0x3F56C8D5),
            rom("wip-e11.bin", 0x0120, 0x0100, 0xE7400715),
        ],
    ),
    reg(
        "samples",
        0x4000,
        &[rom("rugr5c8", 0x0000, 0x2000, 0x67BAFBBF), rom("rugr6c9", 0x2000, 0x2000, 0xCAC84A87)],
    ),
    reg(
        "soundproms",
        0x0200,
        &[
            rom("wip-e8.bin", 0x0000, 0x0100, 0xBD2C080B),
            rom("wip-e9.bin", 0x0100, 0x0100, 0x4017A2A6),
        ],
    ),
];

static RUGRATS_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x10000,
        &[
            rom("1.1d", 0x0000, 0x2000, 0xE7E1BD6D),
            rom("2.2d", 0x2000, 0x2000, 0x5F47B9AD),
            rom("3.3d", 0x4000, 0x2000, 0x3D748D1A),
        ],
    ),
    reg("audiocpu", 0x10000, &[rom("4.3b", 0x0000, 0x2000, 0xD4A92C38)]),
    reg("chars", 0x1000, &[rom("8.2d", 0x0000, 0x1000, 0xA3DCACA5)]),
    reg("sprites", 0x2000, &[rom("7.13c", 0x0000, 0x2000, 0xFE1191DD)]),
    reg(
        "proms",
        0x0220,
        &[
            rom("g13.13g", 0x0000, 0x0020, 0xF21238F0),
            rom("eiif4.4f", 0x0020, 0x0100, 0xCFC90F3D),
            rom("eiif4.11e", 0x0120, 0x0100, 0xCFC90F3D),
        ],
    ),
    reg(
        "samples",
        0x4000,
        &[rom("5.8c", 0x0000, 0x2000, 0x67BAFBBF), rom("6.9c", 0x2000, 0x2000, 0xCAC84A87)],
    ),
    reg(
        "soundproms",
        0x0200,
        &[rom("e8.8e", 0x0000, 0x0100, 0xBD2C080B), rom("e9.9e", 0x0100, 0x0100, 0x4017A2A6)],
    ),
];

// ============================================================================
// 6. Clash-Road / Fire Battle (`clshroad.cpp`)
// ============================================================================

static FIREBATL_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x8000,
        &[
            rom("rom01.e8", 0x0000, 0x2000, 0x10E24EF6),
            rom("rom02.d8", 0x2000, 0x2000, 0x47F79BEE),
            rom("rom03.c8", 0x4000, 0x2000, 0x693459B9),
        ],
    ),
    reg("audiocpu", 0x2000, &[rom("rom04.r6", 0x0000, 0x2000, 0x5F232D9A)]),
    reg(
        "sprites",
        0x8000,
        &[
            rom("rom14.f4", 0x0000, 0x2000, 0x36A508A7),
            rom("rom13.h4", 0x2000, 0x2000, 0xA2EC508E),
            rom("rom12.j4", 0x4000, 0x2000, 0xF80ECE92),
            rom("rom11.k4", 0x6000, 0x2000, 0xB293E701),
        ],
    ),
    reg(
        "layer0",
        0x8000,
        &[
            rom("rom09.n4", 0x0000, 0x2000, 0x77EA3E39),
            rom("rom08.p4", 0x2000, 0x2000, 0x1B7585DD),
            rom("rom07.s4", 0x4000, 0x2000, 0xE3EC9825),
            rom("rom06.u4", 0x6000, 0x2000, 0xD29FAB5F),
        ],
    ),
    reg("layer1", 0x1000, &[rom("rom15.m4", 0x0000, 0x1000, 0x8B5464D6)]),
    reg(
        "proms",
        0x0A20,
        &[
            rom("prom6.h1", 0x0000, 0x0100, 0xB117D22C),
            rom("prom7.f1", 0x0100, 0x0100, 0x9B6B4F56),
            rom("prom8.e1", 0x0200, 0x0100, 0x67CB68AE),
            rom("prom9.p2", 0x0300, 0x0100, 0xDD015B80),
            rom("prom10.n2", 0x0400, 0x0100, 0x71B768C7),
            rom_flags("prom4.s1", 0x0500, 0x0100, 0x06523B81, RomFlags::OPTIONAL),
            rom_flags("prom5.p1", 0x0600, 0x0100, 0x75EA8F70, RomFlags::OPTIONAL),
            rom_flags("prom11.m2", 0x0700, 0x0100, 0xBA42A582, RomFlags::OPTIONAL),
            rom_flags("prom12.h2", 0x0800, 0x0100, 0xF2540C51, RomFlags::OPTIONAL),
            rom_flags("prom13.w8", 0x0900, 0x0100, 0x4E2A2781, RomFlags::OPTIONAL),
            rom_flags("prom1.n2", 0x0A00, 0x0020, 0x1AFC04F0, RomFlags::OPTIONAL),
        ],
    ),
    reg("samples", 0x2000, &[rom("rom05.f3", 0x0000, 0x2000, 0x21544CD6)]),
    reg(
        "soundproms",
        0x0200,
        &[rom("prom3.j4", 0x0000, 0x0100, 0xBD2C080B), rom("prom2.k2", 0x0100, 0x0100, 0x4017A2A6)],
    ),
];

static CLSHROAD_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x8000, &[rom("clashr3.bin", 0x0000, 0x8000, 0x865C32AE)]),
    reg("audiocpu", 0x2000, &[rom("clashr2.bin", 0x0000, 0x2000, 0xE6389EC1)]),
    reg(
        "sprites",
        0x8000,
        &[
            rom("clashr5.bin", 0x0000, 0x4000, 0x094858B8),
            rom("clashr6.bin", 0x4000, 0x4000, 0xDAA1DAF3),
        ],
    ),
    reg(
        "layer0",
        0x8000,
        &[
            rom("clashr8.bin", 0x0000, 0x4000, 0xCBB66719),
            rom("clashr9.bin", 0x4000, 0x4000, 0xC15E8EED),
        ],
    ),
    reg(
        "layer1",
        0x4000,
        &[
            rom("clashr4.bin", 0x0000, 0x2000, 0x664201D9),
            rom("clashr7.bin", 0x2000, 0x2000, 0x97973030),
        ],
    ),
    reg(
        "proms",
        0x0B40,
        &[
            rom("82s129.6", 0x0000, 0x0100, 0x38F443DA),
            rom("82s129.7", 0x0100, 0x0100, 0x977FAB0C),
            rom("82s129.8", 0x0200, 0x0100, 0xAE7AE54D),
            rom_flags("clashrd.a2", 0x0900, 0x0100, 0x4E2A2781, RomFlags::OPTIONAL),
            rom_flags("clashrd.g4", 0x0A00, 0x0020, 0x1AFC04F0, RomFlags::OPTIONAL),
            rom_flags("clashrd.b11", 0x0A20, 0x0020, 0xD453F2C5, RomFlags::OPTIONAL),
            rom_flags("clashrd.g10", 0x0A40, 0x0100, 0x73AFEFD0, RomFlags::OPTIONAL),
        ],
    ),
    reg("samples", 0x2000, &[rom("clashr1.bin", 0x0000, 0x2000, 0x0D0A8068)]),
    reg(
        "soundproms",
        0x0200,
        &[
            rom("clashrd.g8", 0x0000, 0x0100, 0xBD2C080B),
            rom("clashrd.g7", 0x0100, 0x0100, 0x4017A2A6),
        ],
    ),
];

static CLSHROADS_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x8000, &[rom("cr-3", 0x0000, 0x8000, 0x23559DF2)]),
    reg("audiocpu", 0x2000, &[rom("clashr2.bin", 0x0000, 0x2000, 0xE6389EC1)]),
    reg(
        "sprites",
        0x8000,
        &[
            rom("cr-12", 0x0000, 0x2000, 0xE5AA4C46),
            rom("cr-11", 0x2000, 0x2000, 0x7FC11C7C),
            rom("cr-10", 0x4000, 0x2000, 0x6B1293B7),
            rom("cr-9", 0x6000, 0x2000, 0xD219722C),
        ],
    ),
    reg(
        "layer0",
        0x8000,
        &[
            rom("cr-7", 0x0000, 0x2000, 0xE8AA7AC3),
            rom("cr-6", 0x2000, 0x2000, 0x037BE475),
            rom("cr-5", 0x4000, 0x2000, 0xA4151734),
            rom("cr-4", 0x6000, 0x2000, 0x5EF24757),
        ],
    ),
    reg(
        "layer1",
        0x4000,
        &[rom("cr-13", 0x0000, 0x2000, 0x012A6412), rom("cr-8", 0x2000, 0x2000, 0x3C2B816C)],
    ),
    reg(
        "proms",
        0x0B40,
        &[
            rom("82s129.6", 0x0000, 0x0100, 0x38F443DA),
            rom("82s129.7", 0x0100, 0x0100, 0x977FAB0C),
            rom("82s129.8", 0x0200, 0x0100, 0xAE7AE54D),
            rom_flags("clashrd.a2", 0x0900, 0x0100, 0x4E2A2781, RomFlags::OPTIONAL),
            rom_flags("clashrd.g4", 0x0A00, 0x0020, 0x1AFC04F0, RomFlags::OPTIONAL),
            rom_flags("clashrd.b11", 0x0A20, 0x0020, 0xD453F2C5, RomFlags::OPTIONAL),
            rom_flags("clashrd.g10", 0x0A40, 0x0100, 0x73AFEFD0, RomFlags::OPTIONAL),
        ],
    ),
    reg("samples", 0x2000, &[rom("clashr1.bin", 0x0000, 0x2000, 0x0D0A8068)]),
    reg(
        "soundproms",
        0x0200,
        &[
            rom("clashrd.g8", 0x0000, 0x0100, 0xBD2C080B),
            rom("clashrd.g7", 0x0100, 0x0100, 0x4017A2A6),
        ],
    ),
];

static CLSHROADD_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x8000, &[rom("crdeco-3.bin", 0x0000, 0x8000, 0x1D54195C)]),
    reg("audiocpu", 0x2000, &[rom("clashr2.bin", 0x0000, 0x2000, 0xE6389EC1)]),
    reg(
        "sprites",
        0x8000,
        &[
            rom("clashr5.bin", 0x0000, 0x4000, 0x094858B8),
            rom("clashr6.bin", 0x4000, 0x4000, 0xDAA1DAF3),
        ],
    ),
    reg(
        "layer0",
        0x8000,
        &[
            rom("clashr8.bin", 0x0000, 0x4000, 0xCBB66719),
            rom("clashr9.bin", 0x4000, 0x4000, 0xC15E8EED),
        ],
    ),
    reg(
        "layer1",
        0x4000,
        &[
            rom("clashr4.bin", 0x0000, 0x2000, 0x664201D9),
            rom("clashr7.bin", 0x2000, 0x2000, 0x97973030),
        ],
    ),
    reg(
        "proms",
        0x0B40,
        &[
            rom("82s129.6", 0x0000, 0x0100, 0x38F443DA),
            rom("82s129.7", 0x0100, 0x0100, 0x977FAB0C),
            rom("82s129.8", 0x0200, 0x0100, 0xAE7AE54D),
            rom_flags("clashrd.a2", 0x0900, 0x0100, 0x4E2A2781, RomFlags::OPTIONAL),
            rom_flags("clashrd.g4", 0x0A00, 0x0020, 0x1AFC04F0, RomFlags::OPTIONAL),
            rom_flags("clashrd.b11", 0x0A20, 0x0020, 0xD453F2C5, RomFlags::OPTIONAL),
            rom_flags("clashrd.g10", 0x0A40, 0x0100, 0x73AFEFD0, RomFlags::OPTIONAL),
        ],
    ),
    reg("samples", 0x2000, &[rom("clashr1.bin", 0x0000, 0x2000, 0x0D0A8068)]),
    reg(
        "soundproms",
        0x0200,
        &[
            rom("clashrd.g8", 0x0000, 0x0100, 0xBD2C080B),
            rom("clashrd.g7", 0x0100, 0x0100, 0x4017A2A6),
        ],
    ),
];

// ============================================================================
// 7. Dacholer / Kick Boy / Itazura Tenshi (`dacholer.cpp`)
// ============================================================================

static DACHOLER_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x10000,
        &[
            rom("dp_1.5k", 0x0000, 0x2000, 0x8B73A441),
            rom("dp_2.5l", 0x2000, 0x2000, 0x9499289F),
            rom("dp_3.5m", 0x4000, 0x2000, 0x39D37281),
            rom("dp_4.5n", 0x6000, 0x2000, 0xBB781EA4),
        ],
    ),
    reg(
        "audiocpu",
        0x10000,
        &[
            rom("ds_1.6g", 0x0000, 0x2000, 0xCC3A4B68),
            rom("ds_2.6h", 0x2000, 0x2000, 0xAA18E126),
            rom("ds_3.6j", 0x4000, 0x2000, 0x3B0131C7),
        ],
    ),
    reg("gfx1", 0x2000, &[rom("dc_7.12j", 0x0000, 0x2000, 0xFD649D36)]),
    reg(
        "gfx2",
        0x6000,
        &[
            rom("dc_3.13a", 0x0000, 0x2000, 0x9CCA0FD2),
            rom("dc_2.12a", 0x2000, 0x2000, 0xC1322B27),
            rom("dc_1.11a", 0x4000, 0x2000, 0x9E1E7198),
        ],
    ),
    reg(
        "gfx3",
        0x6000,
        &[
            rom("dc_5.2d", 0x0000, 0x2000, 0xDD4818F0),
            rom("dc_4.1d", 0x2000, 0x2000, 0x7F338AE0),
            rom("dc_6.3d", 0x4000, 0x2000, 0x0A6D4EC4),
        ],
    ),
    reg(
        "proms",
        0x0060,
        &[
            rom("dc.13d", 0x0000, 0x0020, 0xD273ABE5),
            rom_flags("af-2.1h", 0x0020, 0x0020, 0xE1CAC297, RomFlags::OPTIONAL),
            rom_flags("af-1.3n", 0x0040, 0x0020, 0x5638E485, RomFlags::OPTIONAL),
        ],
    ),
];

static KICKBOY_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x10000,
        &[
            rom("k_1.5k", 0x0000, 0x2000, 0x525746F1),
            rom("k_2.5l", 0x2000, 0x2000, 0x9D091725),
            rom("k_3.5m", 0x4000, 0x2000, 0xD61B6FF6),
            rom("k_4.5n", 0x6000, 0x2000, 0xA8985BFE),
        ],
    ),
    reg(
        "audiocpu",
        0x10000,
        &[
            rom("k_1.6g", 0x0000, 0x2000, 0xCC3A4B68),
            rom("k_2.6h", 0x2000, 0x2000, 0xAA18E126),
            rom("k_3.6j", 0x4000, 0x2000, 0x3B0131C7),
        ],
    ),
    reg("gfx1", 0x2000, &[rom("k_7.12j", 0x0000, 0x2000, 0x22BE46E8)]),
    reg(
        "gfx2",
        0x4000,
        &[rom("k_3.13a", 0x0000, 0x2000, 0x7EAC2A64), rom("k_2.12a", 0x2000, 0x2000, 0xB8829572)],
    ),
    reg(
        "gfx3",
        0x6000,
        &[
            rom("k_5.2d", 0x0000, 0x2000, 0x4B769A1C),
            rom("k_4.1d", 0x2000, 0x2000, 0x45199750),
            rom("k_6.3d", 0x4000, 0x2000, 0xD1795506),
        ],
    ),
    reg(
        "proms",
        0x0060,
        &[
            rom("k.13d", 0x0000, 0x0020, 0x82F87A36),
            rom_flags("af-2.1h", 0x0020, 0x0020, 0xE1CAC297, RomFlags::OPTIONAL),
            rom_flags("af-1.3n", 0x0040, 0x0020, 0x5638E485, RomFlags::OPTIONAL),
        ],
    ),
];

static ITATEN_REGIONS: &[RomRegionDesc] = &[
    reg(
        "maincpu",
        0x10000,
        &[
            rom("1.5k", 0x0000, 0x2000, 0x84C8A010),
            rom("2.5l", 0x2000, 0x2000, 0x19946038),
            rom("3.5m", 0x4000, 0x2000, 0x4F9E26FD),
            rom("4.1f", 0x6000, 0x2000, 0x35F85AEB),
            rom("5.1e", 0x8000, 0x2000, 0x6CF30924),
        ],
    ),
    reg(
        "audiocpu",
        0x10000,
        &[rom("6.6g", 0x0000, 0x2000, 0xDFCB1A3E), rom("7.6h", 0x2000, 0x1000, 0x844E78D6)],
    ),
    reg("gfx1", 0x2000, &[rom("16.12j", 0x0000, 0x2000, 0x8AF2BFB8)]),
    reg(
        "gfx2",
        0x8000,
        &[
            rom("11.13a", 0x0000, 0x2000, 0xED3279D5),
            rom("10.12a", 0x2000, 0x2000, 0xD2B60E5D),
            rom("9.11a", 0x4000, 0x2000, 0x919CAC5E),
            rom("8.10a", 0x6000, 0x2000, 0xC32B0859),
        ],
    ),
    reg(
        "gfx3",
        0x8000,
        &[
            rom("13.2d", 0x0000, 0x2000, 0xD32559F5),
            rom("12.1d", 0x2000, 0x2000, 0xF0F64636),
            rom("14.3d", 0x4000, 0x2000, 0x8C532C74),
            rom("15.4d", 0x6000, 0x2000, 0xD119B483),
        ],
    ),
    reg(
        "proms",
        0x0060,
        &[
            rom("af-3.13d", 0x0000, 0x0020, 0x875429BA),
            rom_flags("af-2.1h", 0x0020, 0x0020, 0xE1CAC297, RomFlags::OPTIONAL),
            rom_flags("af-1.3n", 0x0040, 0x0020, 0x5638E485, RomFlags::OPTIONAL),
        ],
    ),
];

// ============================================================================
// Complete ROM Set Table (26 sets: 14 parents + 12 clones)
// ============================================================================

/// Static catalog of all Nichibutsu 8-bit Z80 ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    // --- seicross (10 sets: 3 parents, 7 clones) ---
    RomSetDesc {
        shortname: "friskyt",
        parent: None,
        bios: None,
        description: "Frisky Tom (set 1)",
        year: "1981",
        manufacturer: "Nichibutsu",
        driver_id: SEICROSS_DRIVER_ID,
        screen: SCREEN_SEICROSS_H,
        players: 2,
        buttons: 0,
        uses_pointer: false,
        uses_analog: false,
        regions: FRISKYT_REGIONS,
    },
    RomSetDesc {
        shortname: "friskyta",
        parent: Some("friskyt"),
        bios: None,
        description: "Frisky Tom (set 2)",
        year: "1981",
        manufacturer: "Nichibutsu",
        driver_id: SEICROSS_DRIVER_ID,
        screen: SCREEN_SEICROSS_H,
        players: 2,
        buttons: 0,
        uses_pointer: false,
        uses_analog: false,
        regions: FRISKYTA_REGIONS,
    },
    RomSetDesc {
        shortname: "friskytb",
        parent: Some("friskyt"),
        bios: None,
        description: "Frisky Tom (set 3)",
        year: "1981",
        manufacturer: "Nichibutsu",
        driver_id: SEICROSS_DRIVER_ID,
        screen: SCREEN_SEICROSS_H,
        players: 2,
        buttons: 0,
        uses_pointer: false,
        uses_analog: false,
        regions: FRISKYTB_REGIONS,
    },
    RomSetDesc {
        shortname: "radrad",
        parent: None,
        bios: None,
        description: "Radical Radial (US)",
        year: "1982",
        manufacturer: "Logitec Corp. (Nichibutsu USA license)",
        driver_id: SEICROSS_DRIVER_ID,
        screen: SCREEN_SEICROSS_H,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: RADRAD_REGIONS,
    },
    RomSetDesc {
        shortname: "radradj",
        parent: Some("radrad"),
        bios: None,
        description: "Radical Radial (Japan)",
        year: "1983",
        manufacturer: "Logitec Corp.",
        driver_id: SEICROSS_DRIVER_ID,
        screen: SCREEN_SEICROSS_H,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: RADRADJ_REGIONS,
    },
    RomSetDesc {
        shortname: "seicross",
        parent: None,
        bios: None,
        description: "Seicross (set 1)",
        year: "1984",
        manufacturer: "Nichibutsu / Alice",
        driver_id: SEICROSS_DRIVER_ID,
        screen: SCREEN_SEICROSS_V,
        players: 2,
        buttons: 1,
        uses_pointer: false,
        uses_analog: false,
        regions: SEICROSS_REGIONS,
    },
    RomSetDesc {
        shortname: "seicrossa",
        parent: Some("seicross"),
        bios: None,
        description: "Seicross (set 2)",
        year: "1984",
        manufacturer: "Nichibutsu / Alice",
        driver_id: SEICROSS_DRIVER_ID,
        screen: SCREEN_SEICROSS_V,
        players: 2,
        buttons: 1,
        uses_pointer: false,
        uses_analog: false,
        regions: SEICROSSA_REGIONS,
    },
    RomSetDesc {
        shortname: "sectrzon",
        parent: Some("seicross"),
        bios: None,
        description: "Sector Zone (set 1)",
        year: "1984",
        manufacturer: "Nichibutsu / Alice",
        driver_id: SEICROSS_DRIVER_ID,
        screen: SCREEN_SEICROSS_V,
        players: 2,
        buttons: 1,
        uses_pointer: false,
        uses_analog: false,
        regions: SECTRZON_REGIONS,
    },
    RomSetDesc {
        shortname: "sectrzona",
        parent: Some("seicross"),
        bios: None,
        description: "Sector Zone (set 2)",
        year: "1984",
        manufacturer: "Nichibutsu / Alice",
        driver_id: SEICROSS_DRIVER_ID,
        screen: SCREEN_SEICROSS_V,
        players: 2,
        buttons: 1,
        uses_pointer: false,
        uses_analog: false,
        regions: SECTRZONA_REGIONS,
    },
    RomSetDesc {
        shortname: "sectrzont",
        parent: Some("seicross"),
        bios: None,
        description: "Sector Zone (bootleg)",
        year: "1984",
        manufacturer: "bootleg (Tecfri)",
        driver_id: SEICROSS_DRIVER_ID,
        screen: SCREEN_SEICROSS_V,
        players: 2,
        buttons: 1,
        uses_pointer: false,
        uses_analog: false,
        regions: SECTRZONT_REGIONS,
    },
    // --- cop01 (3 sets: 2 parents, 1 clone) ---
    RomSetDesc {
        shortname: "cop01",
        parent: None,
        bios: None,
        description: "Cop 01 (set 1)",
        year: "1985",
        manufacturer: "Nichibutsu",
        driver_id: COP01_DRIVER_ID,
        screen: SCREEN_256X224_60_H,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: COP01_REGIONS,
    },
    RomSetDesc {
        shortname: "cop01a",
        parent: Some("cop01"),
        bios: None,
        description: "Cop 01 (set 2)",
        year: "1985",
        manufacturer: "Nichibutsu",
        driver_id: COP01_DRIVER_ID,
        screen: SCREEN_256X224_60_H,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: COP01A_REGIONS,
    },
    RomSetDesc {
        shortname: "mightguy",
        parent: None,
        bios: None,
        description: "Mighty Guy",
        year: "1986",
        manufacturer: "Nichibutsu",
        driver_id: COP01_DRIVER_ID,
        screen: SCREEN_256X224_60_V270,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: MIGHTGUY_REGIONS,
    },
    // --- tubep (3 sets: 2 parents, 1 clone) ---
    RomSetDesc {
        shortname: "tubep",
        parent: None,
        bios: None,
        description: "Tube Panic",
        year: "1984",
        manufacturer: "Nichibutsu / Fujitek",
        driver_id: TUBEP_DRIVER_ID,
        screen: SCREEN_TUBEP,
        players: 2,
        buttons: 1,
        uses_pointer: false,
        uses_analog: false,
        regions: TUBEP_REGIONS,
    },
    RomSetDesc {
        shortname: "tubepb",
        parent: Some("tubep"),
        bios: None,
        description: "Tube Panic (bootleg)",
        year: "1984",
        manufacturer: "bootleg",
        driver_id: TUBEP_DRIVER_ID,
        screen: SCREEN_TUBEP,
        players: 2,
        buttons: 1,
        uses_pointer: false,
        uses_analog: false,
        regions: TUBEPB_REGIONS,
    },
    RomSetDesc {
        shortname: "rjammer",
        parent: None,
        bios: None,
        description: "Roller Jammer",
        year: "1984",
        manufacturer: "Nichibutsu / Alice",
        driver_id: TUBEP_DRIVER_ID,
        screen: SCREEN_TUBEP,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: RJAMMER_REGIONS,
    },
    // --- gomoku (1 set: 1 parent) ---
    RomSetDesc {
        shortname: "gomoku",
        parent: None,
        bios: None,
        description: "Gomoku Narabe Renju",
        year: "1981",
        manufacturer: "Nichibutsu",
        driver_id: GOMOKU_DRIVER_ID,
        screen: SCREEN_256X224_60_V90,
        players: 2,
        buttons: 1,
        uses_pointer: false,
        uses_analog: false,
        regions: GOMOKU_REGIONS,
    },
    // --- wiping (2 sets: 1 parent, 1 clone) ---
    RomSetDesc {
        shortname: "wiping",
        parent: None,
        bios: None,
        description: "Wiping",
        year: "1982",
        manufacturer: "Nichibutsu",
        driver_id: WIPING_DRIVER_ID,
        screen: SCREEN_288X224_V90,
        players: 2,
        buttons: 1,
        uses_pointer: false,
        uses_analog: false,
        regions: WIPING_REGIONS,
    },
    RomSetDesc {
        shortname: "rugrats",
        parent: Some("wiping"),
        bios: None,
        description: "Rug Rats",
        year: "1983",
        manufacturer: "Nichibutsu",
        driver_id: WIPING_DRIVER_ID,
        screen: SCREEN_288X224_V90,
        players: 2,
        buttons: 1,
        uses_pointer: false,
        uses_analog: false,
        regions: RUGRATS_REGIONS,
    },
    // --- clshroad (4 sets: 2 parents, 2 clones) ---
    RomSetDesc {
        shortname: "firebatl",
        parent: None,
        bios: None,
        description: "Fire Battle",
        year: "1984",
        manufacturer: "Wood Place (Taito license)",
        driver_id: CLSHROAD_DRIVER_ID,
        screen: SCREEN_288X224_V90,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: FIREBATL_REGIONS,
    },
    RomSetDesc {
        shortname: "clshroad",
        parent: None,
        bios: None,
        description: "Clash-Road",
        year: "1986",
        manufacturer: "Wood Place",
        driver_id: CLSHROAD_DRIVER_ID,
        screen: SCREEN_288X224_H,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: CLSHROAD_REGIONS,
    },
    RomSetDesc {
        shortname: "clshroads",
        parent: Some("clshroad"),
        bios: None,
        description: "Clash-Road (Status license)",
        year: "1986",
        manufacturer: "Wood Place (Status Game Corp. license)",
        driver_id: CLSHROAD_DRIVER_ID,
        screen: SCREEN_288X224_H,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: CLSHROADS_REGIONS,
    },
    RomSetDesc {
        shortname: "clshroadd",
        parent: Some("clshroad"),
        bios: None,
        description: "Clash-Road (Data East license)",
        year: "1986",
        manufacturer: "Wood Place (Data East license)",
        driver_id: CLSHROAD_DRIVER_ID,
        screen: SCREEN_288X224_H,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: CLSHROADD_REGIONS,
    },
    // --- dacholer (3 sets: 3 parents) ---
    RomSetDesc {
        shortname: "dacholer",
        parent: None,
        bios: None,
        description: "Dacholer",
        year: "1983",
        manufacturer: "Nichibutsu",
        driver_id: DACHOLER_DRIVER_ID,
        screen: SCREEN_256X224_60_H,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: DACHOLER_REGIONS,
    },
    RomSetDesc {
        shortname: "kickboy",
        parent: None,
        bios: None,
        description: "Kick Boy",
        year: "1983",
        manufacturer: "Nichibutsu",
        driver_id: DACHOLER_DRIVER_ID,
        screen: SCREEN_256X224_60_H,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: KICKBOY_REGIONS,
    },
    RomSetDesc {
        shortname: "itaten",
        parent: None,
        bios: None,
        description: "Itazura Tenshi (Japan)",
        year: "1984",
        manufacturer: "Nichibutsu / Alice",
        driver_id: DACHOLER_DRIVER_ID,
        screen: SCREEN_256X224_60_H,
        players: 2,
        buttons: 1,
        uses_pointer: false,
        uses_analog: false,
        regions: ITATEN_REGIONS,
    },
];
