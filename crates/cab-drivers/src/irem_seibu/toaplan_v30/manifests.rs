//! Static ROM set manifests and board profiles for the remaining Toaplan 2
//! GP9001 / NEC V25 / HD647180X arcade boards (`dogyuun`, `fixeight`, `vfive`,
//! `batsugun`, `kbash`, `ghox`, `tekipaki`).
//!
//! Covers 7 driver families, 8 parent sets, and 32 clones (40 ROM sets total),
//! strictly disjoint from `shmup16::toaplan`. Derived from audited MAME
//! `mame0289` (`src/mame/toaplan/{dogyuun,fixeight,vfive,batsugun,kbash,ghox,tekipaki}.cpp`,
//! BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use crate::shmup16::toaplan::raizing::manifests::GP9001_REFRESH_HZ;

/// Driver family ID for `dogyuun.cpp` (`dogyuun` and clones).
pub const DRIVER_DOGYUUN: &str = "dogyuun";
/// Driver family ID for `fixeight.cpp` (`fixeight` and clones).
pub const DRIVER_FIXEIGHT: &str = "fixeight";
/// Driver family ID for `vfive.cpp` (`grindstm`, `vfive`).
pub const DRIVER_VFIVE: &str = "vfive";
/// Driver family ID for `batsugun.cpp` (`batsugun`, `batsugunsp`, `batsugunbl`, `dogyuunbl`).
pub const DRIVER_BATSUGUN: &str = "batsugun";
/// Driver family ID for `kbash.cpp` (`kbash`, `kbash2`).
pub const DRIVER_KBASH: &str = "kbash";
/// Driver family ID for `ghox.cpp` (`ghox`, `ghoxj`, `ghoxjo`).
pub const DRIVER_GHOX: &str = "ghox";
/// Driver family ID for `tekipaki.cpp` (`tekipaki`, `tekipakit`, `whoopee`).
pub const DRIVER_TEKIPAKI: &str = "tekipaki";

const SCREEN_VERT: ScreenSpec = ScreenSpec {
    width: 320,
    height: 240,
    refresh_hz: GP9001_REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

const SCREEN_HORIZ: ScreenSpec = ScreenSpec {
    width: 320,
    height: 240,
    refresh_hz: GP9001_REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

/// Specific PCB variant within the Toaplan V25 / HD647180X GP9001 family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardVariant {
    /// Dogyuun TP-022: 68k 12.5 MHz + V25 (NITRO) + 2x GP9001 + YM2151 + OKI6295.
    Dogyuun,
    /// Dogyuun TX-022 location test (`dogyuunto`): 68k 12 MHz + Z80 + 2x GP9001 + YM2151 + OKI6295.
    DogyuunZ80,
    /// FixEight TP-026: 68k 16 MHz + V25 (TS001TURBO) + GP9001 + TxRAM + YM2151 + OKI6295 + 93C46.
    Fixeight,
    /// FixEight Shine bootleg: 68k 10 MHz + GP9001 + TxROM + banked OKI6295.
    FixeightBl,
    /// Grind Stormer / V-Five TP-027: 68k 10 MHz + V25 (NITRO) + GP9001 + YM2151.
    Vfive,
    /// Batsugun TP-030: 68k 16 MHz + unencrypted V25 + 2x GP9001 (GAL mix) + YM2151 + OKI6295.
    Batsugun,
    /// Batsugun / Dogyuun bootleg (`batsugunbl`, `dogyuunbl`): 68k + 2x GP9001 + banked OKI6295.
    BatsugunBl,
    /// Knuckle Bash TP-023: 68k 16 MHz + ROM-based V25 (NITRO) + GP9001 + YM2151 + OKI6295.
    Kbash,
    /// Knuckle Bash 2 bootleg: 68k 16 MHz + GP9001 + 2x OKI6295.
    Kbash2,
    /// Ghox TP-021: 68k 10 MHz + HD647180X + GP9001 + YM2151 + paddle/joystick.
    Ghox,
    /// Teki Paki / Whoopee TP-020: 68k 10 MHz + HD647180X + GP9001 + YM3812.
    Tekipaki,
}

/// Per-set hardware profile (PCB variant, default region jumper, and paddle flag).
#[derive(Clone, Copy, Debug)]
pub struct ToaplanProfile {
    /// Hardware PCB variant.
    pub variant: BoardVariant,
    /// Default region jumper byte (matching MAME factory default).
    pub default_jmpr: u8,
    /// Default DSW A byte.
    pub default_dswa: u8,
    /// Default DSW B byte.
    pub default_dswb: u8,
    /// True when the set uses a spinner/paddle (`ghox`).
    pub uses_paddle: bool,
}

/// Resolves the [`ToaplanProfile`] for a given ROM set shortname.
#[must_use]
pub fn profile_for(shortname: &str) -> ToaplanProfile {
    match shortname {
        "dogyuun" => ToaplanProfile {
            variant: BoardVariant::Dogyuun,
            default_jmpr: 0x30,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        "dogyuuna" => ToaplanProfile {
            variant: BoardVariant::Dogyuun,
            default_jmpr: 0x30,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        "dogyuunb" | "dogyuunt" => ToaplanProfile {
            variant: BoardVariant::Dogyuun,
            default_jmpr: 0x20,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        "dogyuunto" => ToaplanProfile {
            variant: BoardVariant::DogyuunZ80,
            default_jmpr: 0x20,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        "fixeightbl" => ToaplanProfile {
            variant: BoardVariant::FixeightBl,
            default_jmpr: 0x00,
            default_dswa: 0x04,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        s if s.starts_with("fixeight") => ToaplanProfile {
            variant: BoardVariant::Fixeight,
            default_jmpr: 0x00,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        "grindstm" | "grindstma" => ToaplanProfile {
            variant: BoardVariant::Vfive,
            default_jmpr: 0x90,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        "vfive" => ToaplanProfile {
            variant: BoardVariant::Vfive,
            default_jmpr: 0x00,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        "batsugunbl" | "dogyuunbl" => ToaplanProfile {
            variant: BoardVariant::BatsugunBl,
            default_jmpr: 0xF9,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        s if s.starts_with("batsugun") => ToaplanProfile {
            variant: BoardVariant::Batsugun,
            default_jmpr: 0x90,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        "kbashk" => ToaplanProfile {
            variant: BoardVariant::Kbash,
            default_jmpr: 0x00,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        "kbash2" => ToaplanProfile {
            variant: BoardVariant::Kbash2,
            default_jmpr: 0x06,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        s if s.starts_with("kbash") => ToaplanProfile {
            variant: BoardVariant::Kbash,
            default_jmpr: 0x20,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        "ghox" => ToaplanProfile {
            variant: BoardVariant::Ghox,
            default_jmpr: 0x02,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: true,
        },
        "ghoxj" | "ghoxjo" => ToaplanProfile {
            variant: BoardVariant::Ghox,
            default_jmpr: 0x02,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        "whoopee" => ToaplanProfile {
            variant: BoardVariant::Tekipaki,
            default_jmpr: 0x06,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
        _ => ToaplanProfile {
            variant: BoardVariant::Tekipaki,
            default_jmpr: 0x02,
            default_dswa: 0x00,
            default_dswb: 0x00,
            uses_paddle: false,
        },
    }
}

const fn rom(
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
// 1. Dogyuun (dogyuun.cpp) - 5 sets
// ============================================================================

static DOGYUUN_GP0: &[RomEntry] = &[
    rom("tp022_3.w92", 0x000000, 0x100000, 0x191B595F, RomFlags::SWAP_16),
    rom("tp022_4.w93", 0x100000, 0x100000, 0xD58D29CA, RomFlags::SWAP_16),
];
static DOGYUUN_GP1: &[RomEntry] = &[
    rom("tp022_5.w16", 0x000000, 0x200000, 0xD4C1DB45, RomFlags::SWAP_16),
    rom("tp022_6.w17", 0x200000, 0x200000, 0xD48DC74F, RomFlags::SWAP_16),
];
static DOGYUUN_OKI: &[RomEntry] =
    &[rom("tp022_2.w30", 0x00000, 0x40000, 0x043271B3, RomFlags::NONE)];

static DOGYUUN_MAIN: &[RomEntry] =
    &[rom("tp022_01.r16", 0x000000, 0x080000, 0x79EB2429, RomFlags::SWAP_16)];
static DOGYUUNA_MAIN: &[RomEntry] =
    &[rom("01.u64", 0x000000, 0x080000, 0xFE5BD7F4, RomFlags::SWAP_16)];
static DOGYUUNB_MAIN: &[RomEntry] =
    &[rom("mr.u64", 0x000000, 0x080000, 0x4DC258DC, RomFlags::SWAP_16)];
static DOGYUUNT_MAIN: &[RomEntry] =
    &[rom("sample10.9.u64.bin", 0x000000, 0x080000, 0x585F5016, RomFlags::SWAP_16)];
static DOGYUUNTO_MAIN: &[RomEntry] =
    &[rom("8-25.u11", 0x000000, 0x080000, 0x4D3C952F, RomFlags::SWAP_16)];
static DOGYUUNTO_AUDIO: &[RomEntry] = &[rom("u25", 0x00000, 0x08000, 0x41A34A7E, RomFlags::NONE)];
static DOGYUUNTO_OKI: &[RomEntry] = &[rom("2m.u29", 0x00000, 0x40000, 0x5E7A77D8, RomFlags::NONE)];

static DOGYUUN_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, DOGYUUN_MAIN),
    reg("gp9001_0", 0x200000, DOGYUUN_GP0),
    reg("gp9001_1", 0x400000, DOGYUUN_GP1),
    reg("oki", 0x40000, DOGYUUN_OKI),
];
static DOGYUUNA_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, DOGYUUNA_MAIN),
    reg("gp9001_0", 0x200000, DOGYUUN_GP0),
    reg("gp9001_1", 0x400000, DOGYUUN_GP1),
    reg("oki", 0x40000, DOGYUUN_OKI),
];
static DOGYUUNB_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, DOGYUUNB_MAIN),
    reg("gp9001_0", 0x200000, DOGYUUN_GP0),
    reg("gp9001_1", 0x400000, DOGYUUN_GP1),
    reg("oki", 0x40000, DOGYUUN_OKI),
];
static DOGYUUNT_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, DOGYUUNT_MAIN),
    reg("gp9001_0", 0x200000, DOGYUUN_GP0),
    reg("gp9001_1", 0x400000, DOGYUUN_GP1),
    reg("oki", 0x40000, DOGYUUN_OKI),
];
static DOGYUUNTO_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, DOGYUUNTO_MAIN),
    reg("audiocpu", 0x08000, DOGYUUNTO_AUDIO),
    reg("gp9001_0", 0x200000, DOGYUUN_GP0),
    reg("gp9001_1", 0x400000, DOGYUUN_GP1),
    reg("oki", 0x40000, DOGYUUNTO_OKI),
];

// ============================================================================
// 2. FixEight (fixeight.cpp) - 15 sets
// ============================================================================

static FIXEIGHT_MAIN: &[RomEntry] =
    &[rom("tp-026-1", 0x000000, 0x080000, 0xF7B1746A, RomFlags::SWAP_16)];
static FIXEIGHT_GP: &[RomEntry] = &[
    rom("tp-026-3", 0x000000, 0x200000, 0xE5578D98, RomFlags::NONE),
    rom("tp-026-4", 0x200000, 0x200000, 0xB760CB53, RomFlags::NONE),
];
static FIXEIGHT_OKI: &[RomEntry] = &[rom("tp-026-2", 0x00000, 0x40000, 0x85063F1F, RomFlags::NONE)];

macro_rules! fixeight_regions {
    ($reg_ident:ident, $ee_ident:ident, $nv_name:literal, $nv_crc:literal) => {
        static $ee_ident: &[RomEntry] = &[rom($nv_name, 0x00, 0x80, $nv_crc, RomFlags::OPTIONAL)];
        static $reg_ident: &[RomRegionDesc] = &[
            reg("maincpu", 0x080000, FIXEIGHT_MAIN),
            reg("gp9001", 0x400000, FIXEIGHT_GP),
            reg("oki", 0x40000, FIXEIGHT_OKI),
            reg("eeprom", 0x80, $ee_ident),
        ];
    };
}

fixeight_regions!(FIXEIGHT_REGIONS, FIXEIGHT_EE, "fixeight.nv", 0x02E925D0);
fixeight_regions!(FIXEIGHTK_REGIONS, FIXEIGHTK_EE, "fixeightk.nv", 0xCAC91C6F);
fixeight_regions!(FIXEIGHTH_REGIONS, FIXEIGHTH_EE, "fixeighth.nv", 0x95DEC584);
fixeight_regions!(FIXEIGHTTW_REGIONS, FIXEIGHTTW_EE, "fixeighttw.nv", 0x74E6AFB9);
fixeight_regions!(FIXEIGHTA_REGIONS, FIXEIGHTA_EE, "fixeighta.nv", 0x2BF17652);
fixeight_regions!(FIXEIGHTU_REGIONS, FIXEIGHTU_EE, "fixeightu.nv", 0x5DFEFC3B);
fixeight_regions!(FIXEIGHTJ_REGIONS, FIXEIGHTJ_EE, "fixeightj.nv", 0x21E22038);
fixeight_regions!(FIXEIGHTT_REGIONS, FIXEIGHTT_EE, "fixeightt.nv", 0xC0DA4A05);
fixeight_regions!(FIXEIGHTKT_REGIONS, FIXEIGHTKT_EE, "fixeightkt.nv", 0x08FA73BA);
fixeight_regions!(FIXEIGHTHT_REGIONS, FIXEIGHTHT_EE, "fixeightht.nv", 0x57EDAA51);
fixeight_regions!(FIXEIGHTTWT_REGIONS, FIXEIGHTTWT_EE, "fixeighttwt.nv", 0xB6D5C06C);
fixeight_regions!(FIXEIGHTAT_REGIONS, FIXEIGHTAT_EE, "fixeightat.nv", 0xE9C21987);
fixeight_regions!(FIXEIGHTUT_REGIONS, FIXEIGHTUT_EE, "fixeightut.nv", 0x9FCD93EE);
fixeight_regions!(FIXEIGHTJT_REGIONS, FIXEIGHTJT_EE, "fixeightjt.nv", 0xE3D14FED);

static FIXEIGHTBL_MAIN: &[RomEntry] = &[
    rom("3.bin", 0x000000, 0x080000, 0xCC77D4B4, RomFlags::SKIP_1),
    rom("2.bin", 0x000001, 0x080000, 0xED715488, RomFlags::SKIP_1),
];
static FIXEIGHTBL_TEXT: &[RomEntry] = &[rom("4.bin", 0x00000, 0x08000, 0xA6ACA465, RomFlags::NONE)];
static FIXEIGHTBL_OKI: &[RomEntry] = &[rom("1.bin", 0x00000, 0x80000, 0x888F19AC, RomFlags::NONE)];
static FIXEIGHTBL_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x100000, FIXEIGHTBL_MAIN),
    reg("gp9001", 0x400000, FIXEIGHT_GP),
    reg("text", 0x08000, FIXEIGHTBL_TEXT),
    reg("oki", 0x80000, FIXEIGHTBL_OKI),
];

// ============================================================================
// 3. Grind Stormer / V-Five (vfive.cpp) - 3 sets
// ============================================================================

static VFIVE_GP: &[RomEntry] = &[
    rom("tp027_02.bin", 0x000000, 0x100000, 0x877B45E8, RomFlags::NONE),
    rom("tp027_03.bin", 0x100000, 0x100000, 0xB1FC6362, RomFlags::NONE),
];
static GRINDSTM_MAIN: &[RomEntry] =
    &[rom("01.bin", 0x000000, 0x080000, 0x4923F790, RomFlags::SWAP_16)];
static GRINDSTMA_MAIN: &[RomEntry] =
    &[rom("tp027-01.rom", 0x000000, 0x080000, 0x8D8C0392, RomFlags::SWAP_16)];
static VFIVE_MAIN: &[RomEntry] =
    &[rom("tp027_01.bin", 0x000000, 0x080000, 0x731D50F4, RomFlags::SWAP_16)];

static GRINDSTM_REGIONS: &[RomRegionDesc] =
    &[reg("maincpu", 0x080000, GRINDSTM_MAIN), reg("gp9001", 0x200000, VFIVE_GP)];
static GRINDSTMA_REGIONS: &[RomRegionDesc] =
    &[reg("maincpu", 0x080000, GRINDSTMA_MAIN), reg("gp9001", 0x200000, VFIVE_GP)];
static VFIVE_REGIONS: &[RomRegionDesc] =
    &[reg("maincpu", 0x080000, VFIVE_MAIN), reg("gp9001", 0x200000, VFIVE_GP)];

// ============================================================================
// 4. Batsugun (batsugun.cpp) - 7 sets
// ============================================================================

static BATSUGUN_GP0: &[RomEntry] = &[
    rom("tp030_3l.bin", 0x000000, 0x100000, 0x3024B793, RomFlags::NONE),
    rom("tp030_3h.bin", 0x100000, 0x100000, 0xED75730B, RomFlags::NONE),
    rom("tp030_4l.bin", 0x200000, 0x100000, 0xFEDB9861, RomFlags::NONE),
    rom("tp030_4h.bin", 0x300000, 0x100000, 0xD482948B, RomFlags::NONE),
];
static BATSUGUN_GP1: &[RomEntry] = &[
    rom("tp030_5.bin", 0x000000, 0x100000, 0xBCF5BA05, RomFlags::NONE),
    rom("tp030_6.bin", 0x100000, 0x100000, 0x0666FECD, RomFlags::NONE),
];
static BATSUGUN_OKI: &[RomEntry] =
    &[rom("tp030_2.bin", 0x00000, 0x40000, 0x276146F5, RomFlags::NONE)];

static BATSUGUN_MAIN: &[RomEntry] =
    &[rom("tp030_1a.bin", 0x000000, 0x080000, 0xCB1D4554, RomFlags::SWAP_16)];
static BATSUGUNA_MAIN: &[RomEntry] =
    &[rom("tp030_01.bin", 0x000000, 0x080000, 0x3873D7DD, RomFlags::SWAP_16)];
static BATSUGUNC_MAIN: &[RomEntry] =
    &[rom("tp-030_01.u69", 0x000000, 0x080000, 0x545305C4, RomFlags::SWAP_16)];
static BATSUGUNSP_MAIN: &[RomEntry] =
    &[rom("tp-030sp.u69", 0x000000, 0x080000, 0x8072A0CD, RomFlags::SWAP_16)];

static BATSUGUNB_MAIN: &[RomEntry] =
    &[rom("large_rom1.bin", 0x000000, 0x080000, 0xC9DE8ED8, RomFlags::SWAP_16)];
static BATSUGUNB_GP0: &[RomEntry] = &[
    rom("rom12.bin", 0x000000, 0x080000, 0xD25AFFC6, RomFlags::SKIP_1),
    rom("rom6.bin", 0x000001, 0x080000, 0xDDD6DF60, RomFlags::SKIP_1),
    rom("rom11.bin", 0x100000, 0x080000, 0xED72FE3E, RomFlags::SKIP_1),
    rom("rom5.bin", 0x100001, 0x080000, 0xFD44B33B, RomFlags::SKIP_1),
    rom("rom10.bin", 0x200000, 0x080000, 0x86B2C6A9, RomFlags::SKIP_1),
    rom("rom4.bin", 0x200001, 0x080000, 0xE7C1C623, RomFlags::SKIP_1),
    rom("rom9.bin", 0x300000, 0x080000, 0xFDA8EE00, RomFlags::SKIP_1),
    rom("rom3.bin", 0x300001, 0x080000, 0xA7C4DEE8, RomFlags::SKIP_1),
];
static BATSUGUNB_GP1: &[RomEntry] = &[
    rom("rom8.bin", 0x000000, 0x080000, 0xA2C6A170, RomFlags::SKIP_1),
    rom("rom2.bin", 0x000001, 0x080000, 0xA457E202, RomFlags::SKIP_1),
    rom("rom7.bin", 0x100000, 0x080000, 0x8644518F, RomFlags::SKIP_1),
    rom("rom1.bin", 0x100001, 0x080000, 0x8E339897, RomFlags::SKIP_1),
];

static BATSUGUNBL_MAIN: &[RomEntry] =
    &[rom("27c240.bin", 0x000000, 0x080000, 0xA34DF8BB, RomFlags::SWAP_16)];
static BATSUGUNBL_OKI: &[RomEntry] =
    &[rom("27c040.bin", 0x00000, 0x80000, 0x1F8EC1B6, RomFlags::NONE)];

static DOGYUUNBL_MAIN: &[RomEntry] = &[
    rom("1.bin", 0x000000, 0x040000, 0x7407D908, RomFlags::SKIP_1),
    rom("2.bin", 0x000001, 0x040000, 0x013E9801, RomFlags::SKIP_1),
];
static DOGYUUNBL_GP0: &[RomEntry] = &[
    rom("201.bin", 0x000000, 0x100000, 0x8BB2FF15, RomFlags::NONE),
    rom("202.bin", 0x100000, 0x100000, 0xC38E7673, RomFlags::NONE),
];
static DOGYUUNBL_GP1: &[RomEntry] = &[
    rom("203_bad.bin", 0x000000, 0x200000, 0xD35AF12E, RomFlags::BAD_DUMP),
    rom("204_bad.bin", 0x200000, 0x200000, 0xFD35E7E1, RomFlags::BAD_DUMP),
];
static DOGYUUNBL_OKI: &[RomEntry] =
    &[rom("sound.bin", 0x00000, 0x80000, 0xC963AA9C, RomFlags::NONE)];

static BATSUGUN_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, BATSUGUN_MAIN),
    reg("gp9001_0", 0x400000, BATSUGUN_GP0),
    reg("gp9001_1", 0x200000, BATSUGUN_GP1),
    reg("oki", 0x40000, BATSUGUN_OKI),
];
static BATSUGUNA_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, BATSUGUNA_MAIN),
    reg("gp9001_0", 0x400000, BATSUGUN_GP0),
    reg("gp9001_1", 0x200000, BATSUGUN_GP1),
    reg("oki", 0x40000, BATSUGUN_OKI),
];
static BATSUGUNC_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, BATSUGUNC_MAIN),
    reg("gp9001_0", 0x400000, BATSUGUN_GP0),
    reg("gp9001_1", 0x200000, BATSUGUN_GP1),
    reg("oki", 0x40000, BATSUGUN_OKI),
];
static BATSUGUNB_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, BATSUGUNB_MAIN),
    reg("gp9001_0", 0x400000, BATSUGUNB_GP0),
    reg("gp9001_1", 0x200000, BATSUGUNB_GP1),
    reg("oki", 0x40000, BATSUGUN_OKI),
];
static BATSUGUNSP_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, BATSUGUNSP_MAIN),
    reg("gp9001_0", 0x400000, BATSUGUN_GP0),
    reg("gp9001_1", 0x200000, BATSUGUN_GP1),
    reg("oki", 0x40000, BATSUGUN_OKI),
];
static BATSUGUNBL_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, BATSUGUNBL_MAIN),
    reg("gp9001_0", 0x400000, BATSUGUN_GP0),
    reg("gp9001_1", 0x200000, BATSUGUN_GP1),
    reg("oki", 0x80000, BATSUGUNBL_OKI),
];
static DOGYUUNBL_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, DOGYUUNBL_MAIN),
    reg("gp9001_0", 0x200000, DOGYUUNBL_GP0),
    reg("gp9001_1", 0x400000, DOGYUUNBL_GP1),
    reg("oki", 0x80000, DOGYUUNBL_OKI),
];

// ============================================================================
// 5. Knuckle Bash / Knuckle Bash 2 (kbash.cpp) - 4 sets
// ============================================================================

static KBASH_MAIN: &[RomEntry] =
    &[rom("tp023_01.bin", 0x000000, 0x080000, 0x2965F81D, RomFlags::SWAP_16)];
static KBASHK_MAIN: &[RomEntry] =
    &[rom("tp023_01.u52", 0x000000, 0x080000, 0x099AEFBC, RomFlags::SWAP_16)];
static KBASHP_MAIN: &[RomEntry] =
    &[rom("2-19.u52", 0x000000, 0x080000, 0x60DFDFEC, RomFlags::SWAP_16)];
static KBASH_AUDIO: &[RomEntry] =
    &[rom("tp023_02.bin", 0x0000, 0x8000, 0x4CD882A1, RomFlags::NONE)];
static KBASHP_AUDIO: &[RomEntry] =
    &[rom("aou-nb-sound.u34", 0x0000, 0x8000, 0x26BA8FB1, RomFlags::NONE)];
static KBASH_GP: &[RomEntry] = &[
    rom("tp023_3.bin", 0x000000, 0x200000, 0x32AD508B, RomFlags::NONE),
    rom("tp023_5.bin", 0x200000, 0x200000, 0xB84C90EB, RomFlags::NONE),
    rom("tp023_4.bin", 0x400000, 0x200000, 0xE493C077, RomFlags::NONE),
    rom("tp023_6.bin", 0x600000, 0x200000, 0x9084B50A, RomFlags::NONE),
];
static KBASHP_GP: &[RomEntry] = &[
    rom("0.u1", 0x000000, 0x080000, 0x1B87FFA5, RomFlags::NONE),
    rom("2.u2", 0x080000, 0x080000, 0xA411457E, RomFlags::NONE),
    rom("4.u3", 0x100000, 0x080000, 0x631F770D, RomFlags::NONE),
    rom("6.u4", 0x180000, 0x080000, 0x5A46D262, RomFlags::NONE),
    rom("8.u1", 0x200000, 0x080000, 0x11B1C986, RomFlags::NONE),
    rom("a.u2", 0x280000, 0x080000, 0x4C4B47CE, RomFlags::NONE),
    rom("c.u3", 0x300000, 0x080000, 0x1CCC6A19, RomFlags::NONE),
    rom("e.u4", 0x380000, 0x080000, 0x731AD154, RomFlags::NONE),
    rom("3.u1", 0x400000, 0x080000, 0x7FBE0452, RomFlags::NONE),
    rom("1.u2", 0x480000, 0x080000, 0x6CD94E90, RomFlags::NONE),
    rom("5.u3", 0x500000, 0x080000, 0x9CB4884E, RomFlags::NONE),
    rom("7.u4", 0x580000, 0x080000, 0x53C2E0B6, RomFlags::NONE),
    rom("g.u1", 0x600000, 0x080000, 0xA63C795C, RomFlags::NONE),
    rom("b.u2", 0x680000, 0x080000, 0x32F8C39B, RomFlags::NONE),
    rom("d.u3", 0x700000, 0x080000, 0x40AC17D5, RomFlags::NONE),
    rom("f.u4", 0x780000, 0x080000, 0x2CA4EB83, RomFlags::NONE),
];
static KBASH_OKI: &[RomEntry] = &[rom("tp023_7.bin", 0x00000, 0x40000, 0x3732318F, RomFlags::NONE)];

static KBASH2_MAIN: &[RomEntry] =
    &[rom("mecat-m", 0x000000, 0x080000, 0xBD2263C6, RomFlags::SWAP_16)];
static KBASH2_GP: &[RomEntry] = &[
    rom("mecat-34", 0x000000, 0x400000, 0x6BE7B37E, RomFlags::NONE),
    rom("mecat-12", 0x400000, 0x400000, 0x49E46B1F, RomFlags::NONE),
];
static KBASH2_OKI: &[RomEntry] = &[rom("mecat-s", 0x00000, 0x80000, 0x3EB7ADF4, RomFlags::NONE)];
static KBASH2_MUSICOKI: &[RomEntry] = &[rom("eprom", 0x00000, 0x40000, 0x31115CB9, RomFlags::NONE)];

static KBASH_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, KBASH_MAIN),
    reg("audiocpu", 0x8000, KBASH_AUDIO),
    reg("gp9001", 0x800000, KBASH_GP),
    reg("oki", 0x40000, KBASH_OKI),
];
static KBASHK_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, KBASHK_MAIN),
    reg("audiocpu", 0x8000, KBASH_AUDIO),
    reg("gp9001", 0x800000, KBASH_GP),
    reg("oki", 0x40000, KBASH_OKI),
];
static KBASHP_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, KBASHP_MAIN),
    reg("audiocpu", 0x8000, KBASHP_AUDIO),
    reg("gp9001", 0x800000, KBASHP_GP),
    reg("oki", 0x40000, KBASH_OKI),
];
static KBASH2_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, KBASH2_MAIN),
    reg("gp9001", 0x800000, KBASH2_GP),
    reg("oki", 0x80000, KBASH2_OKI),
    reg("musicoki", 0x40000, KBASH2_MUSICOKI),
];

// ============================================================================
// 6. Ghox (ghox.cpp) - 3 sets
// ============================================================================

static GHOX_AUDIO: &[RomEntry] =
    &[rom("hd647180.021", 0x00000, 0x08000, 0x6AB59E5B, RomFlags::NONE)];
static GHOX_GP: &[RomEntry] = &[
    rom("tp021-03.u36", 0x000000, 0x080000, 0xA15D8E9D, RomFlags::NONE),
    rom("tp021-04.u37", 0x080000, 0x080000, 0x26ED1C9A, RomFlags::NONE),
];
static GHOX_MAIN: &[RomEntry] = &[
    rom("tp021-01.u10", 0x000000, 0x020000, 0x9E56AC67, RomFlags::SKIP_1),
    rom("tp021-02.u11", 0x000001, 0x020000, 0x15CAC60F, RomFlags::SKIP_1),
];
static GHOXJ_MAIN: &[RomEntry] = &[
    rom("tp021-01a.u10", 0x000000, 0x020000, 0xC11B13C8, RomFlags::SKIP_1),
    rom("tp021-02a.u11", 0x000001, 0x020000, 0x8D426767, RomFlags::SKIP_1),
];
static GHOXJO_MAIN: &[RomEntry] = &[
    rom("tp021-01.ghoxsticker.u10", 0x000000, 0x020000, 0xAD3A8817, RomFlags::SKIP_1),
    rom("tp021-02.ghoxsticker.u11", 0x000001, 0x020000, 0x2340E981, RomFlags::SKIP_1),
];

static GHOX_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x040000, GHOX_MAIN),
    reg("audiocpu", 0x10000, GHOX_AUDIO),
    reg("gp9001", 0x100000, GHOX_GP),
];
static GHOXJ_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x040000, GHOXJ_MAIN),
    reg("audiocpu", 0x10000, GHOX_AUDIO),
    reg("gp9001", 0x100000, GHOX_GP),
];
static GHOXJO_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x040000, GHOXJO_MAIN),
    reg("audiocpu", 0x10000, GHOX_AUDIO),
    reg("gp9001", 0x100000, GHOX_GP),
];

// ============================================================================
// 7. Teki Paki / Whoopee (tekipaki.cpp) - 3 sets
// ============================================================================

static TEKIPAKI_MAIN: &[RomEntry] = &[
    rom("tp020-1.bin", 0x000000, 0x010000, 0xD8420BD5, RomFlags::SKIP_1),
    rom("tp020-2.bin", 0x000001, 0x010000, 0x7222DE8E, RomFlags::SKIP_1),
];
static TEKIPAKI_AUDIO: &[RomEntry] =
    &[rom("hd647180.020", 0x00000, 0x08000, 0xD5157C12, RomFlags::NONE)];
static TEKIPAKI_GP: &[RomEntry] = &[
    rom("tp020-4.bin", 0x000000, 0x080000, 0x3EBBE41E, RomFlags::NONE),
    rom("tp020-3.bin", 0x080000, 0x080000, 0x2D5E2201, RomFlags::NONE),
];

static TEKIPAKIT_MAIN: &[RomEntry] = &[
    rom("e.e5", 0x000000, 0x010000, 0x89AFFC73, RomFlags::SKIP_1),
    rom("o.e6", 0x000001, 0x010000, 0xA2244558, RomFlags::SKIP_1),
];
static TEKIPAKIT_GP: &[RomEntry] = &[
    rom("0-1_4.4_cb45.a16", 0x000000, 0x080000, 0x35E14729, RomFlags::NONE),
    rom("3-4_4.4_547d.a15", 0x080000, 0x080000, 0x41975FCC, RomFlags::NONE),
];

static WHOOPEE_MAIN: &[RomEntry] = &[
    rom("whoopee.1", 0x000000, 0x020000, 0x28882E7E, RomFlags::SKIP_1),
    rom("whoopee.2", 0x000001, 0x020000, 0x6796F133, RomFlags::SKIP_1),
];
static WHOOPEE_AUDIO: &[RomEntry] =
    &[rom("hd647180.025", 0x00000, 0x08000, 0xC02436F6, RomFlags::NONE)];
static WHOOPEE_GP: &[RomEntry] = &[
    rom("tp025-4.bin", 0x000000, 0x100000, 0xAB97F744, RomFlags::NONE),
    rom("tp025-3.bin", 0x100000, 0x100000, 0x7B16101E, RomFlags::NONE),
];

static TEKIPAKI_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x040000, TEKIPAKI_MAIN),
    reg("audiocpu", 0x08000, TEKIPAKI_AUDIO),
    reg("gp9001", 0x100000, TEKIPAKI_GP),
];
static TEKIPAKIT_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x040000, TEKIPAKIT_MAIN),
    reg("audiocpu", 0x08000, TEKIPAKI_AUDIO),
    reg("gp9001", 0x100000, TEKIPAKIT_GP),
];
static WHOOPEE_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x040000, WHOOPEE_MAIN),
    reg("audiocpu", 0x08000, WHOOPEE_AUDIO),
    reg("gp9001", 0x200000, WHOOPEE_GP),
];

// ============================================================================
// Complete static ROM set catalog (8 parents + 32 clones = 40 ROM sets)
// ============================================================================

macro_rules! set_desc {
    (
        $ident:ident,
        $short:literal,
        $parent:expr,
        $desc:literal,
        $year:literal,
        $mfg:literal,
        $drv:ident,
        $screen:ident,
        $players:literal,
        $buttons:literal,
        $ptr:literal,
        $ana:literal,
        $regions:ident
    ) => {
        static $ident: RomSetDesc = RomSetDesc {
            shortname: $short,
            parent: $parent,
            bios: None,
            description: $desc,
            year: $year,
            manufacturer: $mfg,
            driver_id: $drv,
            screen: $screen,
            players: $players,
            buttons: $buttons,
            uses_pointer: $ptr,
            uses_analog: $ana,
            regions: $regions,
        };
    };
}

// Dogyuun (5 sets)
set_desc!(
    SET_DOGYUUN,
    "dogyuun",
    None,
    "Dogyuun",
    "1992",
    "Toaplan",
    DRIVER_DOGYUUN,
    SCREEN_VERT,
    2,
    3,
    false,
    false,
    DOGYUUN_REGIONS
);
set_desc!(
    SET_DOGYUUNA,
    "dogyuuna",
    Some("dogyuun"),
    "Dogyuun (older set)",
    "1992",
    "Toaplan",
    DRIVER_DOGYUUN,
    SCREEN_VERT,
    2,
    3,
    false,
    false,
    DOGYUUNA_REGIONS
);
set_desc!(
    SET_DOGYUUNB,
    "dogyuunb",
    Some("dogyuun"),
    "Dogyuun (oldest set)",
    "1992",
    "Toaplan",
    DRIVER_DOGYUUN,
    SCREEN_VERT,
    2,
    3,
    false,
    false,
    DOGYUUNB_REGIONS
);
set_desc!(
    SET_DOGYUUNT,
    "dogyuunt",
    Some("dogyuun"),
    "Dogyuun (10/9/1992 location test)",
    "1992",
    "Toaplan",
    DRIVER_DOGYUUN,
    SCREEN_VERT,
    2,
    3,
    false,
    false,
    DOGYUUNT_REGIONS
);
set_desc!(
    SET_DOGYUUNTO,
    "dogyuunto",
    Some("dogyuun"),
    "Dogyuun (8/25/1992 location test)",
    "1992",
    "Toaplan",
    DRIVER_DOGYUUN,
    SCREEN_VERT,
    2,
    3,
    false,
    false,
    DOGYUUNTO_REGIONS
);

// FixEight (15 sets)
set_desc!(
    SET_FIXEIGHT,
    "fixeight",
    None,
    "FixEight (Europe)",
    "1992",
    "Toaplan",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHT_REGIONS
);
set_desc!(
    SET_FIXEIGHTK,
    "fixeightk",
    Some("fixeight"),
    "FixEight (Korea)",
    "1992",
    "Toaplan",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTK_REGIONS
);
set_desc!(
    SET_FIXEIGHTH,
    "fixeighth",
    Some("fixeight"),
    "FixEight (Hong Kong)",
    "1992",
    "Toaplan",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTH_REGIONS
);
set_desc!(
    SET_FIXEIGHTTW,
    "fixeighttw",
    Some("fixeight"),
    "FixEight (Taiwan)",
    "1992",
    "Toaplan",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTTW_REGIONS
);
set_desc!(
    SET_FIXEIGHTA,
    "fixeighta",
    Some("fixeight"),
    "FixEight (Southeast Asia)",
    "1992",
    "Toaplan",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTA_REGIONS
);
set_desc!(
    SET_FIXEIGHTU,
    "fixeightu",
    Some("fixeight"),
    "FixEight (USA)",
    "1992",
    "Toaplan",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTU_REGIONS
);
set_desc!(
    SET_FIXEIGHTJ,
    "fixeightj",
    Some("fixeight"),
    "FixEight - Jigoku no Eiyuu Densetsu (Japan)",
    "1992",
    "Toaplan",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTJ_REGIONS
);
set_desc!(
    SET_FIXEIGHTT,
    "fixeightt",
    Some("fixeight"),
    "FixEight (Europe, Taito license)",
    "1992",
    "Toaplan (Taito license)",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTT_REGIONS
);
set_desc!(
    SET_FIXEIGHTKT,
    "fixeightkt",
    Some("fixeight"),
    "FixEight (Korea, Taito license)",
    "1992",
    "Toaplan (Taito license)",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTKT_REGIONS
);
set_desc!(
    SET_FIXEIGHTHT,
    "fixeightht",
    Some("fixeight"),
    "FixEight (Hong Kong, Taito license)",
    "1992",
    "Toaplan (Taito license)",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTHT_REGIONS
);
set_desc!(
    SET_FIXEIGHTTWT,
    "fixeighttwt",
    Some("fixeight"),
    "FixEight (Taiwan, Taito license)",
    "1992",
    "Toaplan (Taito license)",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTTWT_REGIONS
);
set_desc!(
    SET_FIXEIGHTAT,
    "fixeightat",
    Some("fixeight"),
    "FixEight (Southeast Asia, Taito license)",
    "1992",
    "Toaplan (Taito license)",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTAT_REGIONS
);
set_desc!(
    SET_FIXEIGHTUT,
    "fixeightut",
    Some("fixeight"),
    "FixEight (USA, Taito license)",
    "1992",
    "Toaplan (Taito license)",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTUT_REGIONS
);
set_desc!(
    SET_FIXEIGHTJT,
    "fixeightjt",
    Some("fixeight"),
    "FixEight - Jigoku no Eiyuu Densetsu (Japan, Taito license)",
    "1992",
    "Toaplan (Taito license)",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTJT_REGIONS
);
set_desc!(
    SET_FIXEIGHTBL,
    "fixeightbl",
    Some("fixeight"),
    "FixEight (Korea, bootleg)",
    "1992",
    "bootleg (Shine)",
    DRIVER_FIXEIGHT,
    SCREEN_VERT,
    3,
    2,
    false,
    false,
    FIXEIGHTBL_REGIONS
);

// Grind Stormer / V-Five (3 sets)
set_desc!(
    SET_GRINDSTM,
    "grindstm",
    None,
    "Grind Stormer",
    "1992",
    "Toaplan",
    DRIVER_VFIVE,
    SCREEN_VERT,
    2,
    2,
    false,
    false,
    GRINDSTM_REGIONS
);
set_desc!(
    SET_GRINDSTMA,
    "grindstma",
    Some("grindstm"),
    "Grind Stormer (older set)",
    "1992",
    "Toaplan",
    DRIVER_VFIVE,
    SCREEN_VERT,
    2,
    2,
    false,
    false,
    GRINDSTMA_REGIONS
);
set_desc!(
    SET_VFIVE,
    "vfive",
    Some("grindstm"),
    "V-Five (Japan)",
    "1993",
    "Toaplan",
    DRIVER_VFIVE,
    SCREEN_VERT,
    2,
    2,
    false,
    false,
    VFIVE_REGIONS
);

// Batsugun (7 sets)
set_desc!(
    SET_BATSUGUN,
    "batsugun",
    None,
    "Batsugun",
    "1993",
    "Toaplan",
    DRIVER_BATSUGUN,
    SCREEN_VERT,
    2,
    3,
    false,
    false,
    BATSUGUN_REGIONS
);
set_desc!(
    SET_BATSUGUNA,
    "batsuguna",
    Some("batsugun"),
    "Batsugun (older, set 1)",
    "1993",
    "Toaplan",
    DRIVER_BATSUGUN,
    SCREEN_VERT,
    2,
    3,
    false,
    false,
    BATSUGUNA_REGIONS
);
set_desc!(
    SET_BATSUGUNC,
    "batsugunc",
    Some("batsugun"),
    "Batsugun (older, set 2)",
    "1993",
    "Toaplan",
    DRIVER_BATSUGUN,
    SCREEN_VERT,
    2,
    3,
    false,
    false,
    BATSUGUNC_REGIONS
);
set_desc!(
    SET_BATSUGUNB,
    "batsugunb",
    Some("batsugun"),
    "Batsugun (Korean PCB)",
    "1993",
    "Toaplan",
    DRIVER_BATSUGUN,
    SCREEN_VERT,
    2,
    3,
    false,
    false,
    BATSUGUNB_REGIONS
);
set_desc!(
    SET_BATSUGUNSP,
    "batsugunsp",
    Some("batsugun"),
    "Batsugun - Special Version",
    "1993",
    "Toaplan",
    DRIVER_BATSUGUN,
    SCREEN_VERT,
    2,
    3,
    false,
    false,
    BATSUGUNSP_REGIONS
);
set_desc!(
    SET_BATSUGUNBL,
    "batsugunbl",
    Some("batsugun"),
    "Batsugun (bootleg)",
    "1993",
    "Toaplan",
    DRIVER_BATSUGUN,
    SCREEN_VERT,
    2,
    3,
    false,
    false,
    BATSUGUNBL_REGIONS
);
set_desc!(
    SET_DOGYUUNBL,
    "dogyuunbl",
    Some("dogyuun"),
    "Dogyuun (bootleg)",
    "1993",
    "Toaplan",
    DRIVER_BATSUGUN,
    SCREEN_VERT,
    2,
    3,
    false,
    false,
    DOGYUUNBL_REGIONS
);

// Knuckle Bash (4 sets)
set_desc!(
    SET_KBASH,
    "kbash",
    None,
    "Knuckle Bash",
    "1993",
    "Toaplan / Atari",
    DRIVER_KBASH,
    SCREEN_HORIZ,
    2,
    3,
    false,
    false,
    KBASH_REGIONS
);
set_desc!(
    SET_KBASHK,
    "kbashk",
    Some("kbash"),
    "Knuckle Bash (Korean PCB)",
    "1993",
    "Toaplan / Taito",
    DRIVER_KBASH,
    SCREEN_HORIZ,
    2,
    3,
    false,
    false,
    KBASHK_REGIONS
);
set_desc!(
    SET_KBASHP,
    "kbashp",
    Some("kbash"),
    "Knuckle Bash (location test)",
    "1993",
    "Toaplan / Taito",
    DRIVER_KBASH,
    SCREEN_HORIZ,
    2,
    3,
    false,
    false,
    KBASHP_REGIONS
);
set_desc!(
    SET_KBASH2,
    "kbash2",
    None,
    "Knuckle Bash 2 (bootleg of Knuckle Bash)",
    "1999",
    "bootleg",
    DRIVER_KBASH,
    SCREEN_HORIZ,
    2,
    3,
    false,
    false,
    KBASH2_REGIONS
);

// Ghox (3 sets)
set_desc!(
    SET_GHOX,
    "ghox",
    None,
    "Ghox (spinner)",
    "1991",
    "Toaplan",
    DRIVER_GHOX,
    SCREEN_VERT,
    2,
    2,
    true,
    true,
    GHOX_REGIONS
);
set_desc!(
    SET_GHOXJ,
    "ghoxj",
    Some("ghox"),
    "Ghox (joystick)",
    "1991",
    "Toaplan",
    DRIVER_GHOX,
    SCREEN_VERT,
    2,
    2,
    false,
    false,
    GHOXJ_REGIONS
);
set_desc!(
    SET_GHOXJO,
    "ghoxjo",
    Some("ghox"),
    "Ghox (joystick, older)",
    "1991",
    "Toaplan",
    DRIVER_GHOX,
    SCREEN_VERT,
    2,
    2,
    false,
    false,
    GHOXJO_REGIONS
);

// Teki Paki / Whoopee (3 sets)
set_desc!(
    SET_TEKIPAKI,
    "tekipaki",
    None,
    "Teki Paki",
    "1991",
    "Toaplan",
    DRIVER_TEKIPAKI,
    SCREEN_HORIZ,
    2,
    2,
    false,
    false,
    TEKIPAKI_REGIONS
);
set_desc!(
    SET_TEKIPAKIT,
    "tekipakit",
    Some("tekipaki"),
    "Teki Paki (location test)",
    "1991",
    "Toaplan",
    DRIVER_TEKIPAKI,
    SCREEN_HORIZ,
    2,
    2,
    false,
    false,
    TEKIPAKIT_REGIONS
);
set_desc!(
    SET_WHOOPEE,
    "whoopee",
    Some("pipibibs"),
    "Pipi & Bibis / Whoopee!! (Teki Paki hardware)",
    "1991",
    "Toaplan",
    DRIVER_TEKIPAKI,
    SCREEN_HORIZ,
    2,
    2,
    false,
    false,
    WHOOPEE_REGIONS
);

/// All 40 static ROM set descriptors for Toaplan V25 / HD647180X GP9001 boards.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &SET_DOGYUUN,
    &SET_DOGYUUNA,
    &SET_DOGYUUNB,
    &SET_DOGYUUNT,
    &SET_DOGYUUNTO,
    &SET_FIXEIGHT,
    &SET_FIXEIGHTK,
    &SET_FIXEIGHTH,
    &SET_FIXEIGHTTW,
    &SET_FIXEIGHTA,
    &SET_FIXEIGHTU,
    &SET_FIXEIGHTJ,
    &SET_FIXEIGHTT,
    &SET_FIXEIGHTKT,
    &SET_FIXEIGHTHT,
    &SET_FIXEIGHTTWT,
    &SET_FIXEIGHTAT,
    &SET_FIXEIGHTUT,
    &SET_FIXEIGHTJT,
    &SET_FIXEIGHTBL,
    &SET_GRINDSTM,
    &SET_GRINDSTMA,
    &SET_VFIVE,
    &SET_BATSUGUN,
    &SET_BATSUGUNA,
    &SET_BATSUGUNC,
    &SET_BATSUGUNB,
    &SET_BATSUGUNSP,
    &SET_BATSUGUNBL,
    &SET_DOGYUUNBL,
    &SET_KBASH,
    &SET_KBASHK,
    &SET_KBASHP,
    &SET_KBASH2,
    &SET_GHOX,
    &SET_GHOXJ,
    &SET_GHOXJO,
    &SET_TEKIPAKI,
    &SET_TEKIPAKIT,
    &SET_WHOOPEE,
];
