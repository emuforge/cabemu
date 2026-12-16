//! Static ROM set manifests and board profiles for the Toaplan 2 / Raizing
//! (GP9001) arcade family (`raizing`, `batrider`, `snowbro2`, `truxton2`,
//! `enmadaio`).
//!
//! Covers 8 parent sets and 26 clones (34 ROM sets total), derived from audited
//! MAME `mame0289` (`src/mame/toaplan/raizing.cpp`, `raizing_batrider.cpp`,
//! `snowbro2.cpp`, `truxton2.cpp`, `enmadaio.cpp`, BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver family ID for `raizing.cpp` (`sstriker`, `kingdmgp`, `bgaregga`).
pub const DRIVER_RAIZING: &str = "raizing";
/// Driver family ID for `raizing_batrider.cpp` (`batrider`, `bbakraid`).
pub const DRIVER_BATRIDER: &str = "batrider";
/// Driver family ID for `snowbro2.cpp` (`snowbro2`).
pub const DRIVER_SNOWBRO2: &str = "snowbro2";
/// Driver family ID for `truxton2.cpp` (`truxton2`).
pub const DRIVER_TRUXTON2: &str = "truxton2";
/// Driver family ID for `enmadaio.cpp` (`enmadaio`).
pub const DRIVER_ENMADAIO: &str = "enmadaio";

/// Exact GP9001 vertical refresh rate (`27_000_000 / 4 / (432 * 262)`).
pub const GP9001_REFRESH_HZ: f64 = 6_750_000.0 / (432.0 * 262.0);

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

/// Specific PCB hardware variant within the Toaplan 2 / Raizing GP9001 family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardKind {
    /// Sorcer Striker / Mahou Daisakusen (`RA-MA7893-01`: 68k + Z80 + YM2151 + OKI + TxROM).
    Sstriker,
    /// Kingdom Grandprix / Shippu Mahou Daisakusen (`RA-MA9402-03`: 1MB ROM + banked OKI).
    Kingdmgp,
    /// Battle Garegga (`RA9503`: 68k + banked Z80 + YM2151 + GAL-banked OKI + TxROM).
    Bgaregga,
    /// Battle Garegga Chinese/Japan bootlegs (no text layer line-scroll, `dx = 4`).
    BgareggaBootleg,
    /// Armed Police Batrider (`RA9704`: 68k + Z80 + YM2151 + 2x GAL-banked OKI + DMA TxRAM).
    Batrider,
    /// Battle Bakraid (`ET68-V99`: 68k + Z80 + YMZ280B + 93C66 EEPROM + DMA TxRAM).
    Bbakraid,
    /// Snow Bros. 2 (`TP-033`: 68k + YM2151 + banked OKI + GP9001, 4 players).
    Snowbro2,
    /// Truxton II / Tatsujin Oh (`TP-024`: 68k + YM2151 + OKI + GP9001 + 64KB TxRAM).
    Truxton2,
    /// Enma Daio (`TP-031`: 68k 10MHz + YM2151 + 96-bank OKI + GP9001).
    Enmadaio,
}

/// Per-set hardware configuration (board variant and factory jumper/region defaults).
#[derive(Clone, Copy, Debug)]
pub struct GameProfile {
    /// PCB hardware variant.
    pub kind: BoardKind,
    /// Default value for the `JMPR` input port (matching MAME factory defaults).
    pub default_jmpr: u16,
    /// Whether `DriverConfig::region` may override the jumper without failing ROM checks.
    pub allow_region_override: bool,
}

/// Resolves the [`GameProfile`] for a loaded ROM set shortname.
#[must_use]
pub fn profile_for(shortname: &str) -> GameProfile {
    match shortname {
        "sstriker" => GameProfile {
            kind: BoardKind::Sstriker,
            default_jmpr: 0x0005,
            allow_region_override: true,
        },
        "sstrikerk" => GameProfile {
            kind: BoardKind::Sstriker,
            default_jmpr: 0x000B,
            allow_region_override: true,
        },
        "mahoudai" => GameProfile {
            kind: BoardKind::Sstriker,
            default_jmpr: 0x0000,
            allow_region_override: false,
        },
        "kingdmgp" => GameProfile {
            kind: BoardKind::Kingdmgp,
            default_jmpr: 0x0004,
            allow_region_override: false,
        },
        "shippumd" => GameProfile {
            kind: BoardKind::Kingdmgp,
            default_jmpr: 0x0000,
            allow_region_override: false,
        },
        "bgaregga" | "bgareggat" | "bgareggat2" => GameProfile {
            kind: BoardKind::Bgaregga,
            default_jmpr: 0x0001,
            allow_region_override: true,
        },
        "bgareggahk" | "bgareggatw" | "bgareggak" | "bgaregganv" | "bgareggacn" => GameProfile {
            kind: BoardKind::Bgaregga,
            default_jmpr: 0x0003,
            allow_region_override: false,
        },
        "bgareggabl" | "bgareggabla" | "bgareggablj" => GameProfile {
            kind: BoardKind::BgareggaBootleg,
            default_jmpr: 0x0000,
            allow_region_override: false,
        },
        "batrider" | "batrideru" | "batriderc" | "batriderj" | "batriderk" | "batriderja"
        | "batriderhk" | "batridert" => GameProfile {
            kind: BoardKind::Batrider,
            default_jmpr: 0x0000,
            allow_region_override: false,
        },
        "bbakraid" | "bbakraidc" | "bbakraidj" | "bbakraidja" => GameProfile {
            kind: BoardKind::Bbakraid,
            default_jmpr: 0x0000,
            allow_region_override: false,
        },
        "snowbro2" | "snowbro2ny" | "snowbro2b" | "snowbro2b2" => GameProfile {
            kind: BoardKind::Snowbro2,
            default_jmpr: 0x0800,
            allow_region_override: true,
        },
        "truxton2" => GameProfile {
            kind: BoardKind::Truxton2,
            default_jmpr: 0x0002,
            allow_region_override: true,
        },
        "enmadaio" => GameProfile {
            kind: BoardKind::Enmadaio,
            default_jmpr: 0x0000,
            allow_region_override: false,
        },
        _ => GameProfile {
            kind: BoardKind::Bgaregga,
            default_jmpr: 0x0001,
            allow_region_override: false,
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

// ---------------------------------------------------------------------------
// 1. Sorcer Striker / Mahou Daisakusen (raizing.cpp)
// ---------------------------------------------------------------------------

static SSTRIKER_AUDIOCPU: &[RomEntry] =
    &[rom("ra-ma-01_02.u66", 0x00000, 0x10000, 0xEABFA46D, RomFlags::NONE)];
static SSTRIKER_GP9001: &[RomEntry] = &[
    rom("ra-ma01-rom2.u2", 0x000000, 0x100000, 0x54E2BD95, RomFlags::NONE),
    rom("ra-ma01-rom3.u1", 0x100000, 0x100000, 0x21CD378F, RomFlags::NONE),
];
static SSTRIKER_TEXT: &[RomEntry] =
    &[rom("ra-ma-01_05.u81", 0x000000, 0x008000, 0x88B58841, RomFlags::NONE)];
static SSTRIKER_OKI1: &[RomEntry] =
    &[rom("ra-ma01-rom1.u57", 0x00000, 0x40000, 0x6EDB2AB8, RomFlags::NONE)];

static SSTRIKER_MAIN: &[RomEntry] =
    &[rom("ra-ma_01_01.u65", 0x000000, 0x080000, 0x708FD51D, RomFlags::SWAP_16)];
static SSTRIKERK_MAIN: &[RomEntry] =
    &[rom("ra-ma-01_01.u65", 0x000000, 0x080000, 0x92259F84, RomFlags::SWAP_16)];
static MAHOUDAI_MAIN: &[RomEntry] =
    &[rom("ra_ma_01_01.u65", 0x000000, 0x080000, 0x970CCC5C, RomFlags::SWAP_16)];
static MAHOUDAI_TEXT: &[RomEntry] =
    &[rom("ra_ma_01_05.u81", 0x000000, 0x008000, 0xC00D1E80, RomFlags::NONE)];

static SSTRIKER_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, SSTRIKER_MAIN),
    reg("audiocpu", 0x10000, SSTRIKER_AUDIOCPU),
    reg("gp9001", 0x200000, SSTRIKER_GP9001),
    reg("text", 0x008000, SSTRIKER_TEXT),
    reg("oki1", 0x40000, SSTRIKER_OKI1),
];

static SSTRIKERK_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, SSTRIKERK_MAIN),
    reg("audiocpu", 0x10000, SSTRIKER_AUDIOCPU),
    reg("gp9001", 0x200000, SSTRIKER_GP9001),
    reg("text", 0x008000, SSTRIKER_TEXT),
    reg("oki1", 0x40000, SSTRIKER_OKI1),
];

static MAHOUDAI_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, MAHOUDAI_MAIN),
    reg("audiocpu", 0x10000, SSTRIKER_AUDIOCPU),
    reg("gp9001", 0x200000, SSTRIKER_GP9001),
    reg("text", 0x008000, MAHOUDAI_TEXT),
    reg("oki1", 0x40000, SSTRIKER_OKI1),
];

// ---------------------------------------------------------------------------
// 2. Kingdom Grandprix / Shippu Mahou Daisakusen (raizing.cpp)
// ---------------------------------------------------------------------------

static KINGDMGP_MAIN: &[RomEntry] = &[
    rom("ma02rom1.bin", 0x000000, 0x080000, 0xA678B149, RomFlags::SKIP_1),
    rom("ma02rom0.bin", 0x000001, 0x080000, 0xF226A212, RomFlags::SKIP_1),
];
static KINGDMGP_AUDIOCPU: &[RomEntry] =
    &[rom("ma02rom2.bin", 0x00000, 0x10000, 0xDDE8A57E, RomFlags::NONE)];
static KINGDMGP_GP9001: &[RomEntry] = &[
    rom("ma02rom3.bin", 0x000000, 0x200000, 0x0E797142, RomFlags::NONE),
    rom("ma02rom4.bin", 0x200000, 0x200000, 0x72A6FA53, RomFlags::NONE),
];
static KINGDMGP_TEXT: &[RomEntry] =
    &[rom("ma02rom5.eng", 0x000000, 0x008000, 0x8C28460B, RomFlags::NONE)];
static SHIPPUMD_TEXT: &[RomEntry] =
    &[rom("ma02rom5.bin", 0x000000, 0x008000, 0x116AE559, RomFlags::NONE)];
static KINGDMGP_OKI1: &[RomEntry] =
    &[rom("ma02rom6.bin", 0x00000, 0x80000, 0x199E7CAE, RomFlags::NONE)];

static KINGDMGP_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x100000, KINGDMGP_MAIN),
    reg("audiocpu", 0x10000, KINGDMGP_AUDIOCPU),
    reg("gp9001", 0x400000, KINGDMGP_GP9001),
    reg("text", 0x008000, KINGDMGP_TEXT),
    reg("oki1", 0x80000, KINGDMGP_OKI1),
];

static SHIPPUMD_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x100000, KINGDMGP_MAIN),
    reg("audiocpu", 0x10000, KINGDMGP_AUDIOCPU),
    reg("gp9001", 0x400000, KINGDMGP_GP9001),
    reg("text", 0x008000, SHIPPUMD_TEXT),
    reg("oki1", 0x80000, KINGDMGP_OKI1),
];

// ---------------------------------------------------------------------------
// 3. Battle Garegga + Clones & Bootlegs (raizing.cpp)
// ---------------------------------------------------------------------------

static BGAREGGA_AUDIOCPU: &[RomEntry] =
    &[rom("snd.bin", 0x00000, 0x20000, 0x68632952, RomFlags::NONE)];
static BGAREGGAT_AUDIOCPU: &[RomEntry] =
    &[rom("battlegaregga-snd-8-1-18-loke-ver.bin", 0x00000, 0x20000, 0xF5EA56F7, RomFlags::NONE)];
static BGAREGGA_GP9001: &[RomEntry] = &[
    rom("rom4.bin", 0x000000, 0x200000, 0xB333D81F, RomFlags::NONE),
    rom("rom3.bin", 0x200000, 0x200000, 0x51B9EBFB, RomFlags::NONE),
    rom("rom2.bin", 0x400000, 0x200000, 0xB330E5E2, RomFlags::NONE),
    rom("rom1.bin", 0x600000, 0x200000, 0x7EAFDD70, RomFlags::NONE),
];
static BGAREGGABL_GP9001: &[RomEntry] = &[
    rom("6@-322", 0x000000, 0x400000, 0x37FE48ED, RomFlags::NONE),
    rom("5@-322", 0x400000, 0x400000, 0x5A06C031, RomFlags::NONE),
];
static BGAREGGABLJ_GP9001: &[RomEntry] = &[
    rom("322_2.bin", 0x000000, 0x400000, 0x37FE48ED, RomFlags::NONE),
    rom("322_1.bin", 0x400000, 0x400000, 0x5A06C031, RomFlags::NONE),
];
static BGAREGGA_TEXT: &[RomEntry] =
    &[rom("text.u81", 0x00000, 0x08000, 0xE67FD534, RomFlags::NONE)];
static BGAREGGABL_TEXT: &[RomEntry] =
    &[rom("1@-256", 0x00000, 0x08000, 0x760DCD14, RomFlags::NONE)];
static BGAREGGABLA_TEXT: &[RomEntry] =
    &[rom("text.bin", 0x00000, 0x08000, 0x00D100BD, RomFlags::NONE)];
static BGAREGGABLJ_TEXT: &[RomEntry] =
    &[rom("text.bin", 0x00000, 0x08000, 0xE67FD534, RomFlags::NONE)];
static BGAREGGA_OKI1: &[RomEntry] =
    &[rom("rom5.bin", 0x000000, 0x100000, 0xF6D49863, RomFlags::NONE)];

static BGAREGGA_MAIN: &[RomEntry] = &[
    rom("prg0.bin", 0x000000, 0x080000, 0xF80C2FC2, RomFlags::SKIP_1),
    rom("prg1.bin", 0x000001, 0x080000, 0x2CCFDD1E, RomFlags::SKIP_1),
];
static BGAREGGAT_MAIN: &[RomEntry] = &[
    rom("battlegaregga-prg0-8-1-17.bin", 0x000000, 0x080000, 0xC032176F, RomFlags::SKIP_1),
    rom("battlegaregga-prg1-8-1-17.bin", 0x000001, 0x080000, 0x3822F375, RomFlags::SKIP_1),
];
static BGAREGGAHK_MAIN: &[RomEntry] = &[
    rom("prg_0.rom", 0x000000, 0x080000, 0x26E0019E, RomFlags::SKIP_1),
    rom("prg_1.rom", 0x000001, 0x080000, 0x2CCFDD1E, RomFlags::SKIP_1),
];
static BGAREGGATW_MAIN: &[RomEntry] = &[
    rom("garegga_prg0.u123", 0x000000, 0x080000, 0x235B7405, RomFlags::SKIP_1),
    rom("garegga_prg1.u65", 0x000001, 0x080000, 0xC29CCF6A, RomFlags::SKIP_1),
];
static BGAREGGAK_MAIN: &[RomEntry] = &[
    rom("prg0.bin", 0x000000, 0x080000, 0x40A108A7, RomFlags::SKIP_1),
    rom("prg1.bin", 0x000001, 0x080000, 0x45A6E48A, RomFlags::SKIP_1),
];
static BGAREGGANV_MAIN: &[RomEntry] = &[
    rom("prg_0.bin", 0x000000, 0x080000, 0x951ECC07, RomFlags::SKIP_1),
    rom("prg_1.bin", 0x000001, 0x080000, 0x729A60C6, RomFlags::SKIP_1),
];
static BGAREGGAT2_MAIN: &[RomEntry] = &[
    rom("prg0", 0x000000, 0x080000, 0x84094099, RomFlags::SKIP_1),
    rom("prg1", 0x000001, 0x080000, 0x46F92FE4, RomFlags::SKIP_1),
];
static BGAREGGACN_MAIN: &[RomEntry] = &[
    rom("u123", 0x000000, 0x080000, 0x88A4E66A, RomFlags::SKIP_1),
    rom("u65", 0x000001, 0x080000, 0x5DEA32A3, RomFlags::SKIP_1),
];
static BGAREGGABL_MAIN: &[RomEntry] =
    &[rom("xt-8m.bin", 0x000000, 0x100000, 0x4A6657CB, RomFlags::SWAP_16)];
static BGAREGGABLA_MAIN: &[RomEntry] =
    &[rom("27c8100.mon-sys", 0x000000, 0x100000, 0xD334E5AA, RomFlags::SWAP_16)];
static BGAREGGABLJ_MAIN: &[RomEntry] =
    &[rom("sys.bin", 0x000000, 0x200000, 0xB2A1225F, RomFlags::SWAP_16)];

macro_rules! bgaregga_regions {
    ($name:ident, $main:ident) => {
        static $name: &[RomRegionDesc] = &[
            reg("maincpu", 0x100000, $main),
            reg("audiocpu", 0x20000, BGAREGGA_AUDIOCPU),
            reg("gp9001", 0x800000, BGAREGGA_GP9001),
            reg("text", 0x008000, BGAREGGA_TEXT),
            reg("oki1", 0x100000, BGAREGGA_OKI1),
        ];
    };
}

bgaregga_regions!(BGAREGGA_REGIONS, BGAREGGA_MAIN);
bgaregga_regions!(BGAREGGAHK_REGIONS, BGAREGGAHK_MAIN);
bgaregga_regions!(BGAREGGATW_REGIONS, BGAREGGATW_MAIN);
bgaregga_regions!(BGAREGGAK_REGIONS, BGAREGGAK_MAIN);
bgaregga_regions!(BGAREGGANV_REGIONS, BGAREGGANV_MAIN);
bgaregga_regions!(BGAREGGAT2_REGIONS, BGAREGGAT2_MAIN);
bgaregga_regions!(BGAREGGACN_REGIONS, BGAREGGACN_MAIN);

static BGAREGGAT_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x100000, BGAREGGAT_MAIN),
    reg("audiocpu", 0x20000, BGAREGGAT_AUDIOCPU),
    reg("gp9001", 0x800000, BGAREGGA_GP9001),
    reg("text", 0x008000, BGAREGGA_TEXT),
    reg("oki1", 0x100000, BGAREGGA_OKI1),
];

static BGAREGGABL_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x100000, BGAREGGABL_MAIN),
    reg("audiocpu", 0x20000, BGAREGGA_AUDIOCPU),
    reg("gp9001", 0x800000, BGAREGGABL_GP9001),
    reg("text", 0x008000, BGAREGGABL_TEXT),
    reg("oki1", 0x100000, BGAREGGA_OKI1),
];

static BGAREGGABLA_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x100000, BGAREGGABLA_MAIN),
    reg("audiocpu", 0x20000, BGAREGGA_AUDIOCPU),
    reg("gp9001", 0x800000, BGAREGGA_GP9001),
    reg("text", 0x008000, BGAREGGABLA_TEXT),
    reg("oki1", 0x100000, BGAREGGA_OKI1),
];

static BGAREGGABLJ_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x200000, BGAREGGABLJ_MAIN),
    reg("audiocpu", 0x20000, BGAREGGA_AUDIOCPU),
    reg("gp9001", 0x800000, BGAREGGABLJ_GP9001),
    reg("text", 0x008000, BGAREGGABLJ_TEXT),
    reg("oki1", 0x100000, BGAREGGA_OKI1),
];

// ---------------------------------------------------------------------------
// 4. Armed Police Batrider + Clones (raizing_batrider.cpp)
// ---------------------------------------------------------------------------

static BATRIDER_AUDIOCPU: &[RomEntry] =
    &[rom("snd.u77", 0x00000, 0x40000, 0x56682696, RomFlags::NONE)];
static BATRIDER_GP9001: &[RomEntry] = &[
    rom("rom-1.bin", 0x000000, 0x400000, 0x0DF69CA2, RomFlags::NONE),
    rom("rom-3.bin", 0x400000, 0x400000, 0x60167D38, RomFlags::NONE),
    rom("rom-2.bin", 0x800000, 0x400000, 0x1BFEA593, RomFlags::NONE),
    rom("rom-4.bin", 0xC00000, 0x400000, 0xBEE03C94, RomFlags::NONE),
];
static BATRIDER_OKI1: &[RomEntry] =
    &[rom("rom-5.bin", 0x000000, 0x100000, 0x4274DAF6, RomFlags::NONE)];
static BATRIDER_OKI2: &[RomEntry] =
    &[rom("rom-6.bin", 0x000000, 0x100000, 0x2A1C2426, RomFlags::NONE)];

macro_rules! batrider_main {
    ($name:ident, $p0_file:literal, $p0_crc:literal, $p1_file:literal, $p1_crc:literal) => {
        static $name: &[RomEntry] = &[
            rom($p0_file, 0x000000, 0x080000, $p0_crc, RomFlags::SKIP_1),
            rom($p1_file, 0x000001, 0x080000, $p1_crc, RomFlags::SKIP_1),
            rom("prg2.u21", 0x100000, 0x080000, 0xBDAA5FBF, RomFlags::SKIP_1),
            rom("prg3.u24", 0x100001, 0x080000, 0x7AA9F941, RomFlags::SKIP_1),
        ];
    };
}

batrider_main!(BATRIDER_MAIN, "prg0_europe.u22", 0x91D3E975, "prg1b.u23", 0x8E70B492);
batrider_main!(BATRIDERU_MAIN, "prg0_usa.u22", 0x2049D007, "prg1b.u23", 0x8E70B492);
batrider_main!(BATRIDERC_MAIN, "prg0_china.u22", 0xC3B91F7E, "prg1b.u23", 0x8E70B492);
batrider_main!(BATRIDERJ_MAIN, "prg0b.u22", 0x4F3FC729, "prg1b.u23", 0x8E70B492);
batrider_main!(BATRIDERK_MAIN, "prg0_korea.u22", 0xD9D8C907, "prg1b.u23", 0x8E70B492);
batrider_main!(BATRIDERJA_MAIN, "prg0.bin", 0xF93EA27C, "prg1.u23", 0x8AE7F592);
batrider_main!(BATRIDERHK_MAIN, "prg0.u22", 0x00AFBB7C, "prg1.u23", 0x8AE7F592);
batrider_main!(BATRIDERT_MAIN, "u22.bin", 0xB135820E, "prg1.u23", 0x8AE7F592);

macro_rules! batrider_regions {
    ($name:ident, $main:ident) => {
        static $name: &[RomRegionDesc] = &[
            reg("maincpu", 0x200000, $main),
            reg("audiocpu", 0x40000, BATRIDER_AUDIOCPU),
            reg("gp9001", 0x1000000, BATRIDER_GP9001),
            reg("oki1", 0x100000, BATRIDER_OKI1),
            reg("oki2", 0x100000, BATRIDER_OKI2),
        ];
    };
}

batrider_regions!(BATRIDER_REGIONS, BATRIDER_MAIN);
batrider_regions!(BATRIDERU_REGIONS, BATRIDERU_MAIN);
batrider_regions!(BATRIDERC_REGIONS, BATRIDERC_MAIN);
batrider_regions!(BATRIDERJ_REGIONS, BATRIDERJ_MAIN);
batrider_regions!(BATRIDERK_REGIONS, BATRIDERK_MAIN);
batrider_regions!(BATRIDERJA_REGIONS, BATRIDERJA_MAIN);
batrider_regions!(BATRIDERHK_REGIONS, BATRIDERHK_MAIN);
batrider_regions!(BATRIDERT_REGIONS, BATRIDERT_MAIN);

// ---------------------------------------------------------------------------
// 5. Battle Bakraid + Clones (raizing_batrider.cpp)
// ---------------------------------------------------------------------------

static BBAKRAID_AUDIOCPU: &[RomEntry] =
    &[rom("sndu0720.bin", 0x00000, 0x20000, 0xE62AB246, RomFlags::NONE)];
static BBAKRAID_GP9001: &[RomEntry] = &[
    rom("gfxu0510.bin", 0x000000, 0x400000, 0x9CCA3446, RomFlags::NONE),
    rom("gfxu0512.bin", 0x400000, 0x400000, 0xA2A281D5, RomFlags::NONE),
    rom("gfxu0511.bin", 0x800000, 0x400000, 0xE16472C0, RomFlags::NONE),
    rom("gfxu0513.bin", 0xC00000, 0x400000, 0x8BB635A0, RomFlags::NONE),
];
static BBAKRAID_YMZ: &[RomEntry] = &[
    rom("rom6.829", 0x000000, 0x400000, 0x8848B4A0, RomFlags::NONE),
    rom("rom7.830", 0x400000, 0x400000, 0xD6224267, RomFlags::NONE),
    rom("rom8.831", 0x800000, 0x400000, 0xA101DFB0, RomFlags::NONE),
];
static BBAKRAID_EEPROM_NEW: &[RomEntry] =
    &[rom("eeprom-bbakraid-new.bin", 0x000, 0x200, 0x35C9275A, RomFlags::OPTIONAL)];
static BBAKRAID_EEPROM_OLD: &[RomEntry] =
    &[rom("eeprom-bbakraid.bin", 0x000, 0x200, 0x7F97D347, RomFlags::OPTIONAL)];

static BBAKRAID_MAIN: &[RomEntry] = &[
    rom("prg0u022_usa.bin", 0x000000, 0x080000, 0x95FB2FFD, RomFlags::SKIP_1),
    rom("prg1u023.new", 0x000001, 0x080000, 0x4AE9AA64, RomFlags::SKIP_1),
    rom("prg2u021.bin", 0x100000, 0x080000, 0xFFBA8656, RomFlags::SKIP_1),
    rom("prg3u024.bin", 0x100001, 0x080000, 0x834B8AD6, RomFlags::SKIP_1),
];
static BBAKRAIDC_MAIN: &[RomEntry] = &[
    rom("prg0u022_china.bin", 0x000000, 0x080000, 0x760BE084, RomFlags::SKIP_1),
    rom("prg1u023.new", 0x000001, 0x080000, 0x4AE9AA64, RomFlags::SKIP_1),
    rom("prg2u021.bin", 0x100000, 0x080000, 0xFFBA8656, RomFlags::SKIP_1),
    rom("prg3u024.bin", 0x100001, 0x080000, 0x834B8AD6, RomFlags::SKIP_1),
];
static BBAKRAIDJ_MAIN: &[RomEntry] = &[
    rom("prg0u022.new", 0x000000, 0x080000, 0xFA8D38D3, RomFlags::SKIP_1),
    rom("prg1u023.new", 0x000001, 0x080000, 0x4AE9AA64, RomFlags::SKIP_1),
    rom("prg2u021.bin", 0x100000, 0x080000, 0xFFBA8656, RomFlags::SKIP_1),
    rom("prg3u024.bin", 0x100001, 0x080000, 0x834B8AD6, RomFlags::SKIP_1),
];
static BBAKRAIDJA_MAIN: &[RomEntry] = &[
    rom("prg0u022.bin", 0x000000, 0x080000, 0x0DD59512, RomFlags::SKIP_1),
    rom("prg1u023.bin", 0x000001, 0x080000, 0xFECDE223, RomFlags::SKIP_1),
    rom("prg2u021.bin", 0x100000, 0x080000, 0xFFBA8656, RomFlags::SKIP_1),
    rom("prg3u024.bin", 0x100001, 0x080000, 0x834B8AD6, RomFlags::SKIP_1),
];

static BBAKRAID_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x200000, BBAKRAID_MAIN),
    reg("audiocpu", 0x20000, BBAKRAID_AUDIOCPU),
    reg("gp9001", 0x1000000, BBAKRAID_GP9001),
    reg("ymz", 0xC00000, BBAKRAID_YMZ),
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x200,
        fill_byte: 0xFF,
        entries: BBAKRAID_EEPROM_NEW,
    },
];
static BBAKRAIDC_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x200000, BBAKRAIDC_MAIN),
    reg("audiocpu", 0x20000, BBAKRAID_AUDIOCPU),
    reg("gp9001", 0x1000000, BBAKRAID_GP9001),
    reg("ymz", 0xC00000, BBAKRAID_YMZ),
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x200,
        fill_byte: 0xFF,
        entries: BBAKRAID_EEPROM_NEW,
    },
];
static BBAKRAIDJ_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x200000, BBAKRAIDJ_MAIN),
    reg("audiocpu", 0x20000, BBAKRAID_AUDIOCPU),
    reg("gp9001", 0x1000000, BBAKRAID_GP9001),
    reg("ymz", 0xC00000, BBAKRAID_YMZ),
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x200,
        fill_byte: 0xFF,
        entries: BBAKRAID_EEPROM_NEW,
    },
];
static BBAKRAIDJA_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x200000, BBAKRAIDJA_MAIN),
    reg("audiocpu", 0x20000, BBAKRAID_AUDIOCPU),
    reg("gp9001", 0x1000000, BBAKRAID_GP9001),
    reg("ymz", 0xC00000, BBAKRAID_YMZ),
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x200,
        fill_byte: 0xFF,
        entries: BBAKRAID_EEPROM_OLD,
    },
];

// ---------------------------------------------------------------------------
// 6. Snow Bros. 2 + Clones (snowbro2.cpp)
// ---------------------------------------------------------------------------

static SNOWBRO2_MAIN: &[RomEntry] =
    &[rom("pro-4", 0x000000, 0x080000, 0x4C7EE341, RomFlags::SWAP_16)];
static SNOWBRO2_GP9001: &[RomEntry] = &[
    rom("rom2-l", 0x000000, 0x100000, 0xE9D366A9, RomFlags::NONE),
    rom("rom2-h", 0x100000, 0x080000, 0x9AAB7A62, RomFlags::NONE),
    rom("rom3-l", 0x180000, 0x100000, 0xEB06E332, RomFlags::NONE),
    rom("rom3-h", 0x280000, 0x080000, 0xDF4A952A, RomFlags::NONE),
];
static SNOWBRO2_OKI: &[RomEntry] = &[rom("rom4", 0x00000, 0x80000, 0x638F341E, RomFlags::NONE)];

static SNOWBRO2NY_MAIN: &[RomEntry] =
    &[rom("rom1_c8.u61", 0x000000, 0x080000, 0x9E6EB76B, RomFlags::SWAP_16)];
static SNOWBRO2NY_GP9001: &[RomEntry] = &[
    rom("rom2-l_tp-033.u13", 0x000000, 0x100000, 0xE9D366A9, RomFlags::NONE),
    rom("rom2-h_c10.u26", 0x100000, 0x080000, 0x9AAB7A62, RomFlags::NONE),
    rom("rom3-l_tp-033.u12", 0x180000, 0x100000, 0xEB06E332, RomFlags::NONE),
    rom("rom3-h_c9.u27", 0x280000, 0x080000, 0x6DE2B059, RomFlags::NONE),
];
static SNOWBRO2NY_OKI: &[RomEntry] =
    &[rom("rom4-tp-033.u33", 0x00000, 0x80000, 0x638F341E, RomFlags::NONE)];

static SNOWBRO2B_MAIN: &[RomEntry] = &[
    rom("sb2-prg1.u39", 0x000000, 0x040000, 0xE1FEC8A2, RomFlags::SKIP_1),
    rom("sb2-prg0.u23", 0x000001, 0x040000, 0xB473CD57, RomFlags::SKIP_1),
];
static SNOWBRO2B_GP9001: &[RomEntry] = &[
    rom("sb2-gfx.u177", 0x000000, 0x200000, 0xEBEEC910, RomFlags::NONE),
    rom("sb2-gfx.u175", 0x200000, 0x200000, 0xE349C75B, RomFlags::NONE),
];
static SNOWBRO2B_OKI: &[RomEntry] =
    &[rom("sb2-snd-4.u17", 0x00000, 0x80000, 0x638F341E, RomFlags::NONE)];

static SNOWBRO2B2_MAIN: &[RomEntry] =
    &[rom("rom10.bin", 0x000000, 0x080000, 0x3E96DA41, RomFlags::SWAP_16)];
static SNOWBRO2B2_GP9001: &[RomEntry] = &[
    rom("rom07.bin", 0x000000, 0x080000, 0xC54AE0B3, RomFlags::SKIP_1),
    rom("rom05.bin", 0x000001, 0x080000, 0xAF3C74D1, RomFlags::SKIP_1),
    rom("rom08.bin", 0x100000, 0x040000, 0x72812088, RomFlags::SKIP_1),
    rom("rom06.bin", 0x100001, 0x040000, 0xC8F80774, RomFlags::SKIP_1),
    rom("rom03.bin", 0x180000, 0x080000, 0x42FECBD7, RomFlags::SKIP_1),
    rom("rom01.bin", 0x180001, 0x080000, 0xE7134937, RomFlags::SKIP_1),
    rom("rom04.bin", 0x280000, 0x040000, 0x3343B7A7, RomFlags::SKIP_1),
    rom("rom02.bin", 0x280001, 0x040000, 0xAF4D9551, RomFlags::SKIP_1),
];
static SNOWBRO2B2_OKI: &[RomEntry] =
    &[rom("rom09.bin", 0x00000, 0x80000, 0x638F341E, RomFlags::NONE)];

static SNOWBRO2_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, SNOWBRO2_MAIN),
    reg("gp9001", 0x300000, SNOWBRO2_GP9001),
    reg("oki", 0x80000, SNOWBRO2_OKI),
];
static SNOWBRO2NY_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, SNOWBRO2NY_MAIN),
    reg("gp9001", 0x300000, SNOWBRO2NY_GP9001),
    reg("oki", 0x80000, SNOWBRO2NY_OKI),
];
static SNOWBRO2B_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, SNOWBRO2B_MAIN),
    reg("gp9001", 0x400000, SNOWBRO2B_GP9001),
    reg("oki", 0x80000, SNOWBRO2B_OKI),
];
static SNOWBRO2B2_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, SNOWBRO2B2_MAIN),
    reg("gp9001", 0x300000, SNOWBRO2B2_GP9001),
    reg("oki", 0x80000, SNOWBRO2B2_OKI),
];

// ---------------------------------------------------------------------------
// 7. Truxton II / Tatsujin Oh (truxton2.cpp)
// ---------------------------------------------------------------------------

static TRUXTON2_MAIN: &[RomEntry] =
    &[rom("tp024_1.bin", 0x000000, 0x080000, 0xF5CFE6EE, RomFlags::NONE)];
static TRUXTON2_GP9001: &[RomEntry] = &[
    rom("tp024_4.bin", 0x000000, 0x100000, 0x805C449E, RomFlags::NONE),
    rom("tp024_3.bin", 0x100000, 0x100000, 0x47587164, RomFlags::NONE),
];
static TRUXTON2_OKI: &[RomEntry] =
    &[rom("tp024_2.bin", 0x00000, 0x80000, 0xF2F6CAE4, RomFlags::NONE)];

static TRUXTON2_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, TRUXTON2_MAIN),
    reg("gp9001", 0x200000, TRUXTON2_GP9001),
    reg("oki", 0x80000, TRUXTON2_OKI),
];

// ---------------------------------------------------------------------------
// 8. Enma Daio (enmadaio.cpp)
// ---------------------------------------------------------------------------

static ENMADAIO_MAIN: &[RomEntry] =
    &[rom("03n_u53.c8", 0x00000, 0x80000, 0x1A6CA2EE, RomFlags::SWAP_16)];
static ENMADAIO_GP9001: &[RomEntry] = &[
    rom("rom4_u30.c19", 0x000000, 0x100000, 0x7A012D8B, RomFlags::NONE),
    rom("rom5_u31.c18", 0x100000, 0x100000, 0x60B127AB, RomFlags::NONE),
];
static ENMADAIO_OKI: &[RomEntry] = &[
    rom("rom6_u65.a1", 0x0000000, 0x200000, 0xF33C6C0B, RomFlags::NONE),
    rom("rom7_u66.a3", 0x0200000, 0x200000, 0x1306F8B3, RomFlags::NONE),
    rom("rom8_u61.a4", 0x0400000, 0x200000, 0x4F211C00, RomFlags::NONE),
    rom("rom9_u62.a6", 0x0600000, 0x200000, 0x292D3EF6, RomFlags::NONE),
    rom("rom10_u67.a8", 0x0800000, 0x200000, 0x5219BF86, RomFlags::NONE),
    rom("rom11_u68.a10", 0x0A00000, 0x200000, 0x56FE4B1D, RomFlags::NONE),
    rom("rom12_u63.a11", 0x0C00000, 0x200000, 0xCC48FF18, RomFlags::NONE),
    rom("rom13_u64.a13", 0x0E00000, 0x200000, 0xA3CD181A, RomFlags::NONE),
    rom("rom14_u69.a14", 0x1000000, 0x200000, 0x5D8CDDEC, RomFlags::NONE),
    rom("rom15_u70.a16", 0x1200000, 0x200000, 0xC75012F5, RomFlags::NONE),
    rom("rom16_u71.a18", 0x1400000, 0x200000, 0xEFD02B0D, RomFlags::NONE),
    rom("rom17_u72.a19", 0x1600000, 0x200000, 0x6B8717C3, RomFlags::NONE),
];

static ENMADAIO_REGIONS: &[RomRegionDesc] = &[
    reg("maincpu", 0x080000, ENMADAIO_MAIN),
    reg("gp9001", 0x200000, ENMADAIO_GP9001),
    reg("oki", 0x1800000, ENMADAIO_OKI),
];

// ---------------------------------------------------------------------------
// Complete static ROM set catalog (8 parents + 26 clones = 34 ROM sets)
// ---------------------------------------------------------------------------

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
            uses_pointer: false,
            uses_analog: false,
            regions: $regions,
        };
    };
}

// raizing.cpp (16 sets, 3 parents)
set_desc!(
    SET_SSTRIKER,
    "sstriker",
    None,
    "Sorcer Striker",
    "1993",
    "Raizing",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    SSTRIKER_REGIONS
);
set_desc!(
    SET_SSTRIKERK,
    "sstrikerk",
    Some("sstriker"),
    "Sorcer Striker (Korea)",
    "1993",
    "Raizing (Unite Trading license)",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    SSTRIKERK_REGIONS
);
set_desc!(
    SET_MAHOUDAI,
    "mahoudai",
    Some("sstriker"),
    "Mahou Daisakusen (Japan)",
    "1993",
    "Raizing (Able license)",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    MAHOUDAI_REGIONS
);

set_desc!(
    SET_KINGDMGP,
    "kingdmgp",
    None,
    "Kingdom Grandprix",
    "1994",
    "Raizing / Eighting",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    KINGDMGP_REGIONS
);
set_desc!(
    SET_SHIPPUMD,
    "shippumd",
    Some("kingdmgp"),
    "Shippu Mahou Daisakusen (Japan)",
    "1994",
    "Raizing / Eighting",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    SHIPPUMD_REGIONS
);

set_desc!(
    SET_BGAREGGA,
    "bgaregga",
    None,
    "Battle Garegga (Europe / USA / Japan / Asia) (Sat Feb 3 1996)",
    "1996",
    "Raizing / Eighting",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    BGAREGGA_REGIONS
);
set_desc!(
    SET_BGAREGGAT,
    "bgareggat",
    Some("bgaregga"),
    "Battle Garegga (location test) (Wed Jan 17 1996)",
    "1996",
    "Raizing / Eighting",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    BGAREGGAT_REGIONS
);
set_desc!(
    SET_BGAREGGAHK,
    "bgareggahk",
    Some("bgaregga"),
    "Battle Garegga (Austria / Hong Kong) (Sat Feb 3 1996)",
    "1996",
    "Raizing / Eighting",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    BGAREGGAHK_REGIONS
);
set_desc!(
    SET_BGAREGGATW,
    "bgareggatw",
    Some("bgaregga"),
    "Battle Garegga (Taiwan / Germany) (Thu Feb 1 1996)",
    "1996",
    "Raizing / Eighting",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    BGAREGGATW_REGIONS
);
set_desc!(
    SET_BGAREGGAK,
    "bgareggak",
    Some("bgaregga"),
    "Battle Garegga (Korea / Greece) (Wed Feb 7 1996)",
    "1996",
    "Raizing / Eighting",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    BGAREGGAK_REGIONS
);
set_desc!(
    SET_BGAREGGANV,
    "bgaregganv",
    Some("bgaregga"),
    "Battle Garegga - New Version (Austria / Hong Kong) (Sat Mar 2 1996)",
    "1996",
    "Raizing / Eighting",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    BGAREGGANV_REGIONS
);
set_desc!(
    SET_BGAREGGAT2,
    "bgareggat2",
    Some("bgaregga"),
    "Battle Garegga - Type 2 (Europe / USA / Japan / Asia) (Sat Mar 2 1996)",
    "1996",
    "Raizing / Eighting",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    BGAREGGAT2_REGIONS
);
set_desc!(
    SET_BGAREGGACN,
    "bgareggacn",
    Some("bgaregga"),
    "Battle Garegga - Type 2 (Denmark / China) (Tue Apr 2 1996)",
    "1996",
    "Raizing / Eighting",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    BGAREGGACN_REGIONS
);
set_desc!(
    SET_BGAREGGABL,
    "bgareggabl",
    Some("bgaregga"),
    "1945 Er Dai / 1945 Part-2 (Chinese hack of Battle Garegga)",
    "1998",
    "bootleg (Melody)",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    BGAREGGABL_REGIONS
);
set_desc!(
    SET_BGAREGGABLA,
    "bgareggabla",
    Some("bgaregga"),
    "Leishen Chuan / Thunder Deity Biography (Chinese hack of Battle Garegga)",
    "1997",
    "bootleg (Melody)",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    BGAREGGABLA_REGIONS
);
set_desc!(
    SET_BGAREGGABLJ,
    "bgareggablj",
    Some("bgaregga"),
    "Battle Garegga (Japan, bootleg) (Sat Feb 3 1996)",
    "1996",
    "bootleg",
    DRIVER_RAIZING,
    SCREEN_VERT,
    2,
    3,
    BGAREGGABLJ_REGIONS
);

// raizing_batrider.cpp (12 sets, 2 parents)
set_desc!(
    SET_BATRIDER,
    "batrider",
    None,
    "Armed Police Batrider (Europe) (Fri Feb 13 1998)",
    "1998",
    "Raizing / Eighting",
    DRIVER_BATRIDER,
    SCREEN_VERT,
    2,
    3,
    BATRIDER_REGIONS
);
set_desc!(
    SET_BATRIDERU,
    "batrideru",
    Some("batrider"),
    "Armed Police Batrider (USA) (Fri Feb 13 1998)",
    "1998",
    "Raizing / Eighting",
    DRIVER_BATRIDER,
    SCREEN_VERT,
    2,
    3,
    BATRIDERU_REGIONS
);
set_desc!(
    SET_BATRIDERC,
    "batriderc",
    Some("batrider"),
    "Armed Police Batrider (China) (Fri Feb 13 1998)",
    "1998",
    "Raizing / Eighting",
    DRIVER_BATRIDER,
    SCREEN_VERT,
    2,
    3,
    BATRIDERC_REGIONS
);
set_desc!(
    SET_BATRIDERJ,
    "batriderj",
    Some("batrider"),
    "Armed Police Batrider (Japan, B version) (Fri Feb 13 1998)",
    "1998",
    "Raizing / Eighting",
    DRIVER_BATRIDER,
    SCREEN_VERT,
    2,
    3,
    BATRIDERJ_REGIONS
);
set_desc!(
    SET_BATRIDERK,
    "batriderk",
    Some("batrider"),
    "Armed Police Batrider (Korea) (Fri Feb 13 1998)",
    "1998",
    "Raizing / Eighting",
    DRIVER_BATRIDER,
    SCREEN_VERT,
    2,
    3,
    BATRIDERK_REGIONS
);
set_desc!(
    SET_BATRIDERJA,
    "batriderja",
    Some("batrider"),
    "Armed Police Batrider (Japan, older version) (Mon Dec 22 1997)",
    "1998",
    "Raizing / Eighting",
    DRIVER_BATRIDER,
    SCREEN_VERT,
    2,
    3,
    BATRIDERJA_REGIONS
);
set_desc!(
    SET_BATRIDERHK,
    "batriderhk",
    Some("batrider"),
    "Armed Police Batrider (Hong Kong) (Mon Dec 22 1997)",
    "1998",
    "Raizing / Eighting",
    DRIVER_BATRIDER,
    SCREEN_VERT,
    2,
    3,
    BATRIDERHK_REGIONS
);
set_desc!(
    SET_BATRIDERT,
    "batridert",
    Some("batrider"),
    "Armed Police Batrider (Taiwan) (Mon Dec 22 1997)",
    "1998",
    "Raizing / Eighting",
    DRIVER_BATRIDER,
    SCREEN_VERT,
    2,
    3,
    BATRIDERT_REGIONS
);

set_desc!(
    SET_BBAKRAID,
    "bbakraid",
    None,
    "Battle Bakraid - Unlimited Version (USA) (Tue Jun 8 1999)",
    "1999",
    "Eighting",
    DRIVER_BATRIDER,
    SCREEN_VERT,
    2,
    3,
    BBAKRAID_REGIONS
);
set_desc!(
    SET_BBAKRAIDC,
    "bbakraidc",
    Some("bbakraid"),
    "Battle Bakraid - Unlimited Version (China) (Tue Jun 8 1999)",
    "1999",
    "Eighting",
    DRIVER_BATRIDER,
    SCREEN_VERT,
    2,
    3,
    BBAKRAIDC_REGIONS
);
set_desc!(
    SET_BBAKRAIDJ,
    "bbakraidj",
    Some("bbakraid"),
    "Battle Bakraid - Unlimited Version (Japan) (Tue Jun 8 1999)",
    "1999",
    "Eighting",
    DRIVER_BATRIDER,
    SCREEN_VERT,
    2,
    3,
    BBAKRAIDJ_REGIONS
);
set_desc!(
    SET_BBAKRAIDJA,
    "bbakraidja",
    Some("bbakraid"),
    "Battle Bakraid (Japan) (Wed Apr 7 1999)",
    "1999",
    "Eighting",
    DRIVER_BATRIDER,
    SCREEN_VERT,
    2,
    3,
    BBAKRAIDJA_REGIONS
);

// snowbro2.cpp (4 sets, 1 parent)
set_desc!(
    SET_SNOWBRO2,
    "snowbro2",
    None,
    "Snow Bros. 2 - With New Elves / Otenki Paradise (Hanafram)",
    "1994",
    "Hanafram",
    DRIVER_SNOWBRO2,
    SCREEN_HORIZ,
    4,
    2,
    SNOWBRO2_REGIONS
);
set_desc!(
    SET_SNOWBRO2NY,
    "snowbro2ny",
    Some("snowbro2"),
    "Snow Bros. 2 - With New Elves / Otenki Paradise (Nyanko)",
    "1994",
    "Nyanko",
    DRIVER_SNOWBRO2,
    SCREEN_HORIZ,
    4,
    2,
    SNOWBRO2NY_REGIONS
);
set_desc!(
    SET_SNOWBRO2B,
    "snowbro2b",
    Some("snowbro2"),
    "Snow Bros. 2 - With New Elves / Otenki Paradise (bootleg, set 1)",
    "1998",
    "bootleg",
    DRIVER_SNOWBRO2,
    SCREEN_HORIZ,
    4,
    2,
    SNOWBRO2B_REGIONS
);
set_desc!(
    SET_SNOWBRO2B2,
    "snowbro2b2",
    Some("snowbro2"),
    "Snow Bros. 2 - With New Elves / Otenki Paradise (bootleg, set 2)",
    "1994",
    "bootleg (Q Elec)",
    DRIVER_SNOWBRO2,
    SCREEN_HORIZ,
    4,
    2,
    SNOWBRO2B2_REGIONS
);

// truxton2.cpp (1 set, 1 parent)
set_desc!(
    SET_TRUXTON2,
    "truxton2",
    None,
    "Truxton II / Tatsujin Oh",
    "1992",
    "Toaplan",
    DRIVER_TRUXTON2,
    SCREEN_VERT,
    2,
    3,
    TRUXTON2_REGIONS
);

// enmadaio.cpp (1 set, 1 parent)
set_desc!(
    SET_ENMADAIO,
    "enmadaio",
    None,
    "Enma Daio (Japan)",
    "1993",
    "Toaplan / Taito",
    DRIVER_ENMADAIO,
    SCREEN_HORIZ,
    1,
    2,
    ENMADAIO_REGIONS
);

/// All 34 Toaplan 2 / Raizing GP9001 static ROM set manifests (8 parents + 26 clones).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &SET_SSTRIKER,
    &SET_SSTRIKERK,
    &SET_MAHOUDAI,
    &SET_KINGDMGP,
    &SET_SHIPPUMD,
    &SET_BGAREGGA,
    &SET_BGAREGGAT,
    &SET_BGAREGGAHK,
    &SET_BGAREGGATW,
    &SET_BGAREGGAK,
    &SET_BGAREGGANV,
    &SET_BGAREGGAT2,
    &SET_BGAREGGACN,
    &SET_BGAREGGABL,
    &SET_BGAREGGABLA,
    &SET_BGAREGGABLJ,
    &SET_BATRIDER,
    &SET_BATRIDERU,
    &SET_BATRIDERC,
    &SET_BATRIDERJ,
    &SET_BATRIDERK,
    &SET_BATRIDERJA,
    &SET_BATRIDERHK,
    &SET_BATRIDERT,
    &SET_BBAKRAID,
    &SET_BBAKRAIDC,
    &SET_BBAKRAIDJ,
    &SET_BBAKRAIDJA,
    &SET_SNOWBRO2,
    &SET_SNOWBRO2NY,
    &SET_SNOWBRO2B,
    &SET_SNOWBRO2B2,
    &SET_TRUXTON2,
    &SET_ENMADAIO,
];
