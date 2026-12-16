//! Static ROM set descriptors for Seibu Kaihatsu Raiden hardware (`raiden.cpp`).
//!
//! Reference: MAME `seibu/raiden.cpp` (BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver identifier for Raiden hardware.
pub const DRIVER_ID: &str = "raiden";

const RAIDEN_SCREEN: ScreenSpec =
    ScreenSpec { width: 256, height: 224, refresh_hz: 59.60, orientation: Orientation::Rotate270 };

const fn rom(
    name: &'static str,
    size: usize,
    crc32: u32,
    offset: usize,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

// Shared ROM regions across standard Raiden sets.
static SUB_STD: &[RomEntry] = &[
    rom("5.u042", 0x20000, 0xED03_562E, 0x00000, RomFlags::SKIP_1),
    rom("6.u043", 0x20000, 0xA19D_5B5D, 0x00001, RomFlags::SKIP_1),
];

static SUB_B: &[RomEntry] = &[
    rom("5__,raidenb.u042", 0x20000, 0x7ACA_6D61, 0x00000, RomFlags::SKIP_1),
    rom("6__,raidenb.u043", 0x20000, 0xE3D3_5CC2, 0x00001, RomFlags::SKIP_1),
];

static SUB_UA: &[RomEntry] = &[
    rom("5.p8", 0x20000, 0x15C1_CF45, 0x00000, RomFlags::SKIP_1),
    rom("6.p7", 0x20000, 0x261C_381B, 0x00001, RomFlags::SKIP_1),
];

static AUDIO_ENC: &[RomEntry] = &[rom("8.u212", 0x10000, 0xCBE0_55C7, 0x00000, RomFlags::NONE)];
static AUDIO_K: &[RomEntry] = &[rom("8b.u212", 0x10000, 0x99EE_7505, 0x00000, RomFlags::NONE)];
static AUDIO_B: &[RomEntry] = &[rom("rai6.u212", 0x10000, 0x723A_483B, 0x00000, RomFlags::NONE)];
static AUDIO_UA: &[RomEntry] = &[rom("8.w8", 0x10000, 0x105B_9C11, 0x00000, RomFlags::NONE)];

static TEXT_STD: &[RomEntry] = &[
    rom("9", 0x08000, 0x1922_B25E, 0x00001, RomFlags::SKIP_1),
    rom("10", 0x08000, 0x5F90_786A, 0x00000, RomFlags::SKIP_1),
];

static BG_STD: &[RomEntry] = &[rom("sei420", 0x80000, 0xDA15_1F0B, 0x00000, RomFlags::NONE)];
static FG_STD: &[RomEntry] = &[rom("sei430", 0x80000, 0xAC1F_57AC, 0x00000, RomFlags::NONE)];
static SPR_STD: &[RomEntry] = &[rom("sei440", 0x80000, 0x946D_7BDE, 0x00000, RomFlags::NONE)];

static BG_KB: &[RomEntry] = &[
    rom("rkb15bg.bin", 0x20000, 0x13A6_9064, 0x00000, RomFlags::SKIP_1),
    rom("rkb17bg.bin", 0x20000, 0xD7A6_C649, 0x00001, RomFlags::SKIP_1),
    rom("rkb16bg.bin", 0x20000, 0x66EA_8484, 0x40000, RomFlags::SKIP_1),
    rom("rkb18bg.bin", 0x20000, 0x4236_2D56, 0x40001, RomFlags::SKIP_1),
];
static FG_KB: &[RomEntry] = &[
    rom("rkb7bg.bin", 0x20000, 0x2523_9711, 0x00000, RomFlags::SKIP_1),
    rom("rkb9bg.bin", 0x20000, 0x6CA0_D7B3, 0x00001, RomFlags::SKIP_1),
    rom("rkb8bg.bin", 0x20000, 0x3CAD_38FC, 0x40000, RomFlags::SKIP_1),
    rom("rkb10bg.bin", 0x20000, 0x6FCE_95A3, 0x40001, RomFlags::SKIP_1),
];
static SPR_KB: &[RomEntry] = &[
    rom("rkb19obj.bin", 0x20000, 0x34FA_4485, 0x00000, RomFlags::SKIP_1),
    rom("rkb21obj.bin", 0x20000, 0xD806_395B, 0x00001, RomFlags::SKIP_1),
    rom("rkb20obj.bin", 0x20000, 0x8B7C_A3C6, 0x40000, RomFlags::SKIP_1),
    rom("rkb22obj.bin", 0x20000, 0x82EE_78A0, 0x40001, RomFlags::SKIP_1),
];

static OKI_STD: &[RomEntry] = &[rom("7.u203", 0x10000, 0x8F92_7822, 0x00000, RomFlags::NONE)];
static OKI_UA: &[RomEntry] = &[rom("7.x10", 0x10000, 0x2051_263E, 0x00000, RomFlags::NONE)];

// Main CPU ROM tables per set.
static MAIN_RAIDEN: &[RomEntry] = &[
    rom("1.u0253", 0x10000, 0xA4B1_2785, 0x00000, RomFlags::SKIP_1),
    rom("2.u0252", 0x10000, 0x1764_0BD5, 0x00001, RomFlags::SKIP_1),
    rom("3.u022", 0x20000, 0xF6AF_09D0, 0x20000, RomFlags::SKIP_1),
    rom("4.u023", 0x20000, 0x6BDF_D416, 0x20001, RomFlags::SKIP_1),
];
static MAIN_RAIDENJ: &[RomEntry] = &[
    rom("1.u0253", 0x10000, 0xA4B1_2785, 0x00000, RomFlags::SKIP_1),
    rom("2.u0252", 0x10000, 0x1764_0BD5, 0x00001, RomFlags::SKIP_1),
    rom("3.u022", 0x20000, 0xF6AF_09D0, 0x20000, RomFlags::SKIP_1),
    rom("4j.u023", 0x20000, 0x505C_4C5D, 0x20001, RomFlags::SKIP_1),
];
static MAIN_RAIDENT: &[RomEntry] = &[
    rom("1.u0253", 0x10000, 0xA4B1_2785, 0x00000, RomFlags::SKIP_1),
    rom("2.u0252", 0x10000, 0x1764_0BD5, 0x00001, RomFlags::SKIP_1),
    rom("3.u022", 0x20000, 0xF6AF_09D0, 0x20000, RomFlags::SKIP_1),
    rom("4t.u023", 0x20000, 0x61EE_FAB1, 0x20001, RomFlags::SKIP_1),
];
static MAIN_RAIDENU: &[RomEntry] = &[
    rom("1.u0253", 0x10000, 0xA4B1_2785, 0x00000, RomFlags::SKIP_1),
    rom("2.u0252", 0x10000, 0x1764_0BD5, 0x00001, RomFlags::SKIP_1),
    rom("3a.u022", 0x20000, 0xA8FA_DBDD, 0x20000, RomFlags::SKIP_1),
    rom("4a.u023", 0x20000, 0xBAFB_268D, 0x20001, RomFlags::SKIP_1),
];
static MAIN_RAIDENK: &[RomEntry] = &[
    rom("1.u0253", 0x10000, 0xA4B1_2785, 0x00000, RomFlags::SKIP_1),
    rom("2.u0252", 0x10000, 0x1764_0BD5, 0x00001, RomFlags::SKIP_1),
    rom("3.u022", 0x20000, 0xF6AF_09D0, 0x20000, RomFlags::SKIP_1),
    rom("4k.u023", 0x20000, 0xFDDF_24DA, 0x20001, RomFlags::SKIP_1),
];
static MAIN_RAIDENB: &[RomEntry] = &[
    rom("1.u0253", 0x10000, 0xA4B1_2785, 0x00000, RomFlags::SKIP_1),
    rom("2.u0252", 0x10000, 0x1764_0BD5, 0x00001, RomFlags::SKIP_1),
    rom("3__,raidenb.u022", 0x20000, 0x9D73_5BF5, 0x20000, RomFlags::SKIP_1),
    rom("4__,raidenb.u023", 0x20000, 0x8D18_4B99, 0x20001, RomFlags::SKIP_1),
];
static MAIN_RAIDENUB: &[RomEntry] = &[
    rom("1.u0253", 0x10000, 0xA4B1_2785, 0x00000, RomFlags::SKIP_1),
    rom("2.u0252", 0x10000, 0x1764_0BD5, 0x00001, RomFlags::SKIP_1),
    rom("3u.u022", 0x20000, 0x9D73_5BF5, 0x20000, RomFlags::SKIP_1),
    rom("4u.u023", 0x20000, 0x95C1_10EF, 0x20001, RomFlags::SKIP_1),
];
static MAIN_RAIDENUA: &[RomEntry] = &[
    rom("1.c8", 0x10000, 0xA4B1_2785, 0x00000, RomFlags::SKIP_1),
    rom("2.c7", 0x10000, 0x1764_0BD5, 0x00001, RomFlags::SKIP_1),
    rom("3dd.e8", 0x20000, 0xB6F3_BAD2, 0x20000, RomFlags::SKIP_1),
    rom("4dd.e7", 0x20000, 0xD294_DFC1, 0x20001, RomFlags::SKIP_1),
];

macro_rules! raiden_regions {
    ($name:ident, $main:expr, $sub:expr, $aud:expr, $bg:expr, $fg:expr, $spr:expr, $oki:expr) => {
        static $name: &[RomRegionDesc] = &[
            RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: $main },
            RomRegionDesc { name: "sub", total_size: 0x40000, fill_byte: 0x00, entries: $sub },
            RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: $aud },
            RomRegionDesc { name: "text", total_size: 0x10000, fill_byte: 0x00, entries: TEXT_STD },
            RomRegionDesc { name: "bgtiles", total_size: 0x80000, fill_byte: 0x00, entries: $bg },
            RomRegionDesc { name: "fgtiles", total_size: 0x80000, fill_byte: 0x00, entries: $fg },
            RomRegionDesc { name: "sprites", total_size: 0x90000, fill_byte: 0x00, entries: $spr },
            RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: $oki },
        ];
    };
}

raiden_regions!(REG_RAIDEN, MAIN_RAIDEN, SUB_STD, AUDIO_ENC, BG_STD, FG_STD, SPR_STD, OKI_STD);
raiden_regions!(REG_RAIDENJ, MAIN_RAIDENJ, SUB_STD, AUDIO_ENC, BG_STD, FG_STD, SPR_STD, OKI_STD);
raiden_regions!(REG_RAIDENT, MAIN_RAIDENT, SUB_STD, AUDIO_ENC, BG_STD, FG_STD, SPR_STD, OKI_STD);
raiden_regions!(REG_RAIDENU, MAIN_RAIDENU, SUB_STD, AUDIO_ENC, BG_STD, FG_STD, SPR_STD, OKI_STD);
raiden_regions!(REG_RAIDENK, MAIN_RAIDENK, SUB_STD, AUDIO_K, BG_STD, FG_STD, SPR_STD, OKI_STD);
raiden_regions!(REG_RAIDENKB, MAIN_RAIDENK, SUB_STD, AUDIO_K, BG_KB, FG_KB, SPR_KB, OKI_STD);
raiden_regions!(REG_RAIDENB, MAIN_RAIDENB, SUB_B, AUDIO_B, BG_STD, FG_STD, SPR_STD, OKI_STD);
raiden_regions!(REG_RAIDENUB, MAIN_RAIDENUB, SUB_B, AUDIO_B, BG_STD, FG_STD, SPR_STD, OKI_STD);
raiden_regions!(REG_RAIDENUA, MAIN_RAIDENUA, SUB_UA, AUDIO_UA, BG_STD, FG_STD, SPR_STD, OKI_UA);

/// All Raiden ROM set descriptors (1 parent + 8 clones = 9 sets).
pub static ROM_SETS: &[RomSetDesc] = &[
    RomSetDesc {
        shortname: "raiden",
        parent: None,
        bios: None,
        description: "Raiden (World set 1)",
        year: "1990",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: RAIDEN_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN,
    },
    RomSetDesc {
        shortname: "raidenj",
        parent: Some("raiden"),
        bios: None,
        description: "Raiden (Japan)",
        year: "1990",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: RAIDEN_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENJ,
    },
    RomSetDesc {
        shortname: "raidenu",
        parent: Some("raiden"),
        bios: None,
        description: "Raiden (US set 1)",
        year: "1990",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: RAIDEN_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENU,
    },
    RomSetDesc {
        shortname: "raident",
        parent: Some("raiden"),
        bios: None,
        description: "Raiden (Taiwan)",
        year: "1990",
        manufacturer: "Seibu Kaihatsu (Liang HWA Electronics license)",
        driver_id: DRIVER_ID,
        screen: RAIDEN_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENT,
    },
    RomSetDesc {
        shortname: "raidenk",
        parent: Some("raiden"),
        bios: None,
        description: "Raiden (Korea)",
        year: "1990",
        manufacturer: "Seibu Kaihatsu (IBL Corporation license)",
        driver_id: DRIVER_ID,
        screen: RAIDEN_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENK,
    },
    RomSetDesc {
        shortname: "raidenkb",
        parent: Some("raiden"),
        bios: None,
        description: "Raiden (Korea, bootleg)",
        year: "1990",
        manufacturer: "bootleg",
        driver_id: DRIVER_ID,
        screen: RAIDEN_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENKB,
    },
    RomSetDesc {
        shortname: "raidenua",
        parent: Some("raiden"),
        bios: None,
        description: "Raiden (US set 2, SEI8904 hardware)",
        year: "1990",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: RAIDEN_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENUA,
    },
    RomSetDesc {
        shortname: "raidenb",
        parent: Some("raiden"),
        bios: None,
        description: "Raiden (World set 2, newer hardware)",
        year: "1990",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: RAIDEN_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENB,
    },
    RomSetDesc {
        shortname: "raidenub",
        parent: Some("raiden"),
        bios: None,
        description: "Raiden (US set 3, newer hardware)",
        year: "1990",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: RAIDEN_SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENUB,
    },
];
