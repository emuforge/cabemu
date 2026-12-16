//! Static ROM set manifests for the Jaleco Cisco Heat (`cischeat`) and Scud Hammer (`scudhamm`)
//! arcade board families.
//!
//! Covers all 15 ROM sets (9 parents + 6 clones) from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `cischeat.cpp` (8 sets: 5 parents + 3 clones): `bigrun`, `bigrunu`, `cischeat`,
//!   `f1gpstar`, `f1gpstar3`, `f1gpstar2`, `wildplt`, `f1gpstr2`
//! - `scudhamm.cpp` (7 sets: 4 parents + 3 clones): `armchmp2`, `armchmp2o2`, `armchmp2o`,
//!   `captflag`, `vscaptfl`, `scudhamm`, `scudhamma`
#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Board driver identifier for the Jaleco Cisco Heat / F1 GP Star multi-68000 family.
pub const CISCHEAT_DRIVER_ID: &str = "cischeat";

/// Board driver identifier for the Jaleco Scud Hammer / Arm Champs II / Captain Flag family.
pub const SCUDHAMM_DRIVER_ID: &str = "scudhamm";

/// Hardware variant within the `cischeat` multi-68000 driving/shooter board family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CisCheatVariant {
    /// Big Run (4x 68000, D65006 gate array, Big Run sprite layout, standard road).
    BigRun,
    /// Cisco Heat (4x 68000, GS88000 gate array, 5-bit tilemap color, standard road, 256x216).
    CisCheat,
    /// Grand Prix Star (4x 68000 @ 12 MHz, zoomable road, analog pedal + wheel).
    F1GpStar,
    /// F-1 Grand Prix Star II (5x 68000 with I/O CPU, zoomable road).
    F1GpStr2,
    /// Wild Pilot (5x 68000 with I/O CPU, sprite DMA, dual light-gun/AD stick).
    WildPlt,
}

/// Returns the [`CisCheatVariant`] for a given `cischeat` shortname.
#[must_use]
pub fn cischeat_variant_for(shortname: &str) -> CisCheatVariant {
    match shortname {
        "bigrun" | "bigrunu" => CisCheatVariant::BigRun,
        "cischeat" => CisCheatVariant::CisCheat,
        "f1gpstr2" => CisCheatVariant::F1GpStr2,
        "wildplt" => CisCheatVariant::WildPlt,
        _ => CisCheatVariant::F1GpStar,
    }
}

/// Hardware variant within the `scudhamm` single-68000 sports/redemption board family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScudHammVariant {
    /// Scud Hammer (`scudhamm`, `scudhamma`).
    ScudHamm,
    /// Arm Champs II (`armchmp2`, `armchmp2o2`, `armchmp2o`).
    ArmChmp2,
    /// Captain Flag (`captflag`).
    CaptFlag,
    /// Vs. Super Captain Flag (`vscaptfl`, alternate port/motor layout).
    VsCaptFl,
}

/// Returns the [`ScudHammVariant`] for a given `scudhamm` shortname.
#[must_use]
pub fn scudhamm_variant_for(shortname: &str) -> ScudHammVariant {
    match shortname {
        "armchmp2" | "armchmp2o2" | "armchmp2o" => ScudHammVariant::ArmChmp2,
        "captflag" => ScudHammVariant::CaptFlag,
        "vscaptfl" => ScudHammVariant::VsCaptFl,
        _ => ScudHammVariant::ScudHamm,
    }
}

const SCREEN_256X224: ScreenSpec =
    ScreenSpec { width: 256, height: 224, refresh_hz: 60.0, orientation: Orientation::Horizontal };

const SCREEN_CISCHEAT: ScreenSpec =
    ScreenSpec { width: 256, height: 216, refresh_hz: 60.0, orientation: Orientation::Horizontal };

const REFRESH_SCUDHAMM: f64 = (12_000_000.0 / 2.0) / (396.0 * 256.0);

const SCREEN_SCUDHAMM: ScreenSpec = ScreenSpec {
    width: 256,
    height: 224,
    refresh_hz: REFRESH_SCUDHAMM,
    orientation: Orientation::Rotate270,
};

const fn rom(
    name: &'static str,
    offset: usize,
    size: usize,
    crc32: u32,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

const F_NONE: RomFlags = RomFlags::NONE;
const F_SKIP1: RomFlags = RomFlags::SKIP_1;

// =========================================================================
// Big Run (bigrun, bigrunu)
// =========================================================================

static BIGRUN_MAIN: &[RomEntry] = &[
    rom("br8950b.e1", 0x000000, 0x040000, 0xbfb54a62, F_SKIP1),
    rom("br8950b.e2", 0x000001, 0x040000, 0xc0483e81, F_SKIP1),
];
static BIGRUNU_MAIN: &[RomEntry] = &[
    rom("br8950b.1", 0x000000, 0x040000, 0x748d1525, F_SKIP1),
    rom("br8950b.2", 0x000001, 0x040000, 0x4164a542, F_SKIP1),
];
static BIGRUN_ROAD1CPU: &[RomEntry] = &[
    rom("br8952a.19", 0x000000, 0x020000, 0xfcf6b70c, F_SKIP1),
    rom("br8952a.20", 0x000001, 0x020000, 0xc43d367b, F_SKIP1),
];
static BIGRUN_ROAD2CPU: &[RomEntry] = &[
    rom("br8952a.9", 0x000000, 0x020000, 0xf803f0d9, F_SKIP1),
    rom("br8952a.10", 0x000001, 0x020000, 0x8c0df287, F_SKIP1),
];
static BIGRUN_SOUNDCPU: &[RomEntry] = &[
    rom("br8953c.2", 0x000000, 0x020000, 0xb690d8d9, F_SKIP1),
    rom("br8953c.1", 0x000001, 0x020000, 0x79fc7bc0, F_SKIP1),
];
static BIGRUN_USER1: &[RomEntry] = &[
    rom("br8950b.3", 0x000000, 0x020000, 0x864cebf7, F_SKIP1),
    rom("br8950b.4", 0x000001, 0x020000, 0x702c2a6e, F_SKIP1),
];
static BIGRUN_SCROLL0: &[RomEntry] = &[
    rom("br8950b.5", 0x000000, 0x020000, 0x0530764e, F_NONE),
    rom("br8950b.6", 0x020000, 0x020000, 0xcf40ecfa, F_NONE),
];
static BIGRUN_SCROLL1: &[RomEntry] = &[
    rom("br8950b.7", 0x000000, 0x020000, 0xbd5fd061, F_NONE),
    rom("br8950b.8", 0x020000, 0x020000, 0x7d66f418, F_NONE),
];
static BIGRUN_SCROLL2: &[RomEntry] = &[rom("br8950b.9", 0x000000, 0x020000, 0xbe0864c4, F_NONE)];
static BIGRUN_SPRITES: &[RomEntry] = &[
    rom("mr88004a.t41", 0x000000, 0x080000, 0xc781d8c5, F_SKIP1),
    rom("mr88004d.t43", 0x000001, 0x080000, 0xe4041208, F_SKIP1),
    rom("mr88004b.t42", 0x100000, 0x080000, 0x2df2e7b9, F_SKIP1),
    rom("mr88004e.t44", 0x100001, 0x080000, 0x7af7fbf6, F_SKIP1),
    rom("mb88004c.t48", 0x200000, 0x040000, 0x02e2931d, F_SKIP1),
    rom("mb88004f.t49", 0x200001, 0x040000, 0x4f012dab, F_SKIP1),
];
static BIGRUN_ROAD: &[RomEntry] = &[
    rom("mr88004g.t45", 0x000000, 0x080000, 0xbb397bae, F_NONE),
    rom("mb88004h.t46", 0x080000, 0x080000, 0x6b31a1ba, F_NONE),
];
// Note: BigRun's OKI ROMs are 0x80000 bytes with middle 0x20000 chunks swapped in CisCheatDriver::new.
static BIGRUN_OKI1: &[RomEntry] = &[rom("mb88004l.t50", 0x000000, 0x080000, 0x6b11fb10, F_NONE)];
static BIGRUN_OKI2: &[RomEntry] = &[rom("mb88004m.t51", 0x000000, 0x080000, 0xee52f04d, F_NONE)];

static BIGRUN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: BIGRUN_MAIN },
    RomRegionDesc {
        name: "road1cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: BIGRUN_ROAD1CPU,
    },
    RomRegionDesc {
        name: "road2cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: BIGRUN_ROAD2CPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: BIGRUN_SOUNDCPU,
    },
    RomRegionDesc { name: "user1", total_size: 0x040000, fill_byte: 0, entries: BIGRUN_USER1 },
    RomRegionDesc { name: "scroll0", total_size: 0x040000, fill_byte: 0, entries: BIGRUN_SCROLL0 },
    RomRegionDesc { name: "scroll1", total_size: 0x040000, fill_byte: 0, entries: BIGRUN_SCROLL1 },
    RomRegionDesc { name: "scroll2", total_size: 0x020000, fill_byte: 0, entries: BIGRUN_SCROLL2 },
    RomRegionDesc { name: "sprites", total_size: 0x280000, fill_byte: 0, entries: BIGRUN_SPRITES },
    RomRegionDesc { name: "road0", total_size: 0x100000, fill_byte: 0, entries: BIGRUN_ROAD },
    RomRegionDesc { name: "road1", total_size: 0x100000, fill_byte: 0, entries: BIGRUN_ROAD },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: BIGRUN_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: BIGRUN_OKI2 },
];

static BIGRUNU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: BIGRUNU_MAIN },
    RomRegionDesc {
        name: "road1cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: BIGRUN_ROAD1CPU,
    },
    RomRegionDesc {
        name: "road2cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: BIGRUN_ROAD2CPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: BIGRUN_SOUNDCPU,
    },
    RomRegionDesc { name: "user1", total_size: 0x040000, fill_byte: 0, entries: BIGRUN_USER1 },
    RomRegionDesc { name: "scroll0", total_size: 0x040000, fill_byte: 0, entries: BIGRUN_SCROLL0 },
    RomRegionDesc { name: "scroll1", total_size: 0x040000, fill_byte: 0, entries: BIGRUN_SCROLL1 },
    RomRegionDesc { name: "scroll2", total_size: 0x020000, fill_byte: 0, entries: BIGRUN_SCROLL2 },
    RomRegionDesc { name: "sprites", total_size: 0x280000, fill_byte: 0, entries: BIGRUN_SPRITES },
    RomRegionDesc { name: "road0", total_size: 0x100000, fill_byte: 0, entries: BIGRUN_ROAD },
    RomRegionDesc { name: "road1", total_size: 0x100000, fill_byte: 0, entries: BIGRUN_ROAD },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: BIGRUN_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: BIGRUN_OKI2 },
];

// =========================================================================
// Cisco Heat (cischeat)
// =========================================================================

static CISCHEAT_MAIN: &[RomEntry] = &[
    rom("ch9071v2.03", 0x000000, 0x040000, 0xdd1bb26f, F_SKIP1),
    rom("ch9071v2.01", 0x000001, 0x040000, 0x7b65276a, F_SKIP1),
];
static CISCHEAT_ROAD1CPU: &[RomEntry] = &[
    rom("ch9073.01", 0x000000, 0x040000, 0xba331526, F_SKIP1),
    rom("ch9073.02", 0x000001, 0x040000, 0xb45ff10f, F_SKIP1),
];
static CISCHEAT_ROAD2CPU: &[RomEntry] = &[
    rom("ch9073v1.03", 0x000000, 0x040000, 0xbf1d1cbf, F_SKIP1),
    rom("ch9073v1.04", 0x000001, 0x040000, 0x1ec8a597, F_SKIP1),
];
static CISCHEAT_SOUNDCPU: &[RomEntry] = &[
    rom("ch9071.11", 0x000000, 0x020000, 0xbc137bea, F_SKIP1),
    rom("ch9071.10", 0x000001, 0x020000, 0xbf7b634d, F_SKIP1),
];
static CISCHEAT_USER1: &[RomEntry] = &[
    rom("ch9071.04", 0x000000, 0x040000, 0x7fb48cbc, F_SKIP1),
    rom("ch9071.02", 0x000001, 0x040000, 0xa5d0f4dc, F_SKIP1),
];
static CISCHEAT_SCROLL0: &[RomEntry] = &[rom("ch9071.a14", 0x000000, 0x040000, 0x7a6d147f, F_NONE)];
static CISCHEAT_SCROLL1: &[RomEntry] = &[rom("ch9071.t74", 0x000000, 0x040000, 0x735a2e25, F_NONE)];
static CISCHEAT_SCROLL2: &[RomEntry] = &[rom("ch9071.07", 0x000000, 0x010000, 0x3724ccc3, F_NONE)];
static CISCHEAT_SPRITES: &[RomEntry] = &[
    rom("ch9072.r15", 0x000000, 0x080000, 0x38af4aea, F_SKIP1),
    rom("ch9072.r16", 0x000001, 0x080000, 0x71388dad, F_SKIP1),
    rom("ch9072.r17", 0x100000, 0x080000, 0x9d052cf3, F_SKIP1),
    rom("ch9072.r18", 0x100001, 0x080000, 0xfe402a56, F_SKIP1),
    rom("ch9072.r25", 0x200000, 0x080000, 0xbe8cca47, F_SKIP1),
    rom("ch9072.r26", 0x200001, 0x080000, 0x2f96f47b, F_SKIP1),
    rom("ch9072.r19", 0x300000, 0x080000, 0x4e996fa8, F_SKIP1),
    rom("ch9072.r20", 0x300001, 0x080000, 0xfa70b92d, F_SKIP1),
];
static CISCHEAT_ROAD: &[RomEntry] = &[
    rom("ch9073.r21", 0x000000, 0x080000, 0x2943d2f6, F_NONE),
    rom("ch9073.r22", 0x080000, 0x080000, 0x2dd44f85, F_NONE),
];
static CISCHEAT_OKI1: &[RomEntry] = &[rom("ch9071.r23", 0x000000, 0x080000, 0xc7dbb992, F_NONE)];
static CISCHEAT_OKI2: &[RomEntry] = &[rom("ch9071.r24", 0x000000, 0x080000, 0xe87ca4d7, F_NONE)];

static CISCHEAT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: CISCHEAT_MAIN },
    RomRegionDesc {
        name: "road1cpu",
        total_size: 0x080000,
        fill_byte: 0,
        entries: CISCHEAT_ROAD1CPU,
    },
    RomRegionDesc {
        name: "road2cpu",
        total_size: 0x080000,
        fill_byte: 0,
        entries: CISCHEAT_ROAD2CPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: CISCHEAT_SOUNDCPU,
    },
    RomRegionDesc { name: "user1", total_size: 0x080000, fill_byte: 0, entries: CISCHEAT_USER1 },
    RomRegionDesc {
        name: "scroll0",
        total_size: 0x040000,
        fill_byte: 0,
        entries: CISCHEAT_SCROLL0,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x040000,
        fill_byte: 0,
        entries: CISCHEAT_SCROLL1,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x010000,
        fill_byte: 0,
        entries: CISCHEAT_SCROLL2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x400000,
        fill_byte: 0,
        entries: CISCHEAT_SPRITES,
    },
    RomRegionDesc { name: "road0", total_size: 0x100000, fill_byte: 0, entries: CISCHEAT_ROAD },
    RomRegionDesc { name: "road1", total_size: 0x100000, fill_byte: 0, entries: CISCHEAT_ROAD },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: CISCHEAT_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: CISCHEAT_OKI2 },
];

// =========================================================================
// Grand Prix Star (f1gpstar, f1gpstar3, f1gpstar2)
// =========================================================================

static F1GPSTAR_MAIN: &[RomEntry] = &[
    rom("gp9188a27ver4.0.bin", 0x000000, 0x040000, 0x47224c65, F_SKIP1),
    rom("gp9188a22ver4.0.bin", 0x000001, 0x040000, 0x05ca6410, F_SKIP1),
];
static F1GPSTAR3_MAIN: &[RomEntry] = &[
    rom("gp9188a27ver3.0.ic125", 0x000000, 0x040000, 0xe3ab0085, F_SKIP1),
    rom("gp9188a22ver3.0.ic92", 0x000001, 0x040000, 0x7022061b, F_SKIP1),
];
static F1GPSTAR2_MAIN: &[RomEntry] = &[
    rom("9188a-27.v20", 0x000000, 0x040000, 0x0a9d3896, F_SKIP1),
    rom("9188a-22.v20", 0x000001, 0x040000, 0xde15c9ca, F_SKIP1),
];
static F1GPSTAR_ROAD1CPU: &[RomEntry] = &[
    rom("9188a-16.v10", 0x000000, 0x020000, 0xef0f7ca9, F_SKIP1),
    rom("9188a-11.v10", 0x000001, 0x020000, 0xde292ea3, F_SKIP1),
];
static F1GPSTAR_ROAD2CPU: &[RomEntry] = &[
    rom("9188a-6.v10", 0x000000, 0x020000, 0x18ba0340, F_SKIP1),
    rom("9188a-1.v10", 0x000001, 0x020000, 0x109d2913, F_SKIP1),
];
static F1GPSTAR_SOUNDCPU: &[RomEntry] = &[
    rom("9190a-2.v11", 0x000000, 0x020000, 0xacb2fd80, F_SKIP1),
    rom("9190a-1.v11", 0x000001, 0x020000, 0x7cccadaf, F_SKIP1),
];
static F1GPSTAR_USER1: &[RomEntry] = &[
    rom("9188a-26.v10", 0x000000, 0x040000, 0x0b76673f, F_SKIP1),
    rom("9188a-21.v10", 0x000001, 0x040000, 0x3e098d77, F_SKIP1),
];
static F1GPSTAR_SCROLL0: &[RomEntry] =
    &[rom("90015-31.r56", 0x000000, 0x080000, 0x0c8f0e2b, F_NONE)];
static F1GPSTAR_SCROLL1: &[RomEntry] =
    &[rom("90015-32.r57", 0x000000, 0x080000, 0x9c921cfb, F_NONE)];
static F1GPSTAR_SCROLL2: &[RomEntry] =
    &[rom("9188a-30.v10", 0x000000, 0x020000, 0x0ef1fbf1, F_NONE)];
static F1GPSTAR_SPRITES: &[RomEntry] = &[
    rom("90015-21.r46", 0x000000, 0x080000, 0x6f30211f, F_SKIP1),
    rom("90015-22.r47", 0x000001, 0x080000, 0x05a9a5da, F_SKIP1),
    rom("90015-23.r48", 0x100000, 0x080000, 0x58e9c6d2, F_SKIP1),
    rom("90015-24.r49", 0x100001, 0x080000, 0xabd6c91d, F_SKIP1),
    rom("90015-25.r50", 0x200000, 0x080000, 0x7ded911f, F_SKIP1),
    rom("90015-26.r51", 0x200001, 0x080000, 0x18a6c663, F_SKIP1),
    rom("90015-27.r52", 0x300000, 0x080000, 0x7378c82f, F_SKIP1),
    rom("90015-28.r53", 0x300001, 0x080000, 0x9944dacd, F_SKIP1),
    rom("90015-29.r54", 0x400000, 0x080000, 0x2cdec370, F_SKIP1),
    rom("90015-30.r55", 0x400001, 0x080000, 0x47e37604, F_SKIP1),
];
static F1GPSTAR_ROAD0: &[RomEntry] = &[
    rom("90015-05.w10", 0x000000, 0x080000, 0x8eb48a23, F_NONE),
    rom("90015-06.w11", 0x080000, 0x080000, 0x32063a68, F_NONE),
    rom("90015-07.w12", 0x100000, 0x080000, 0x0d0d54f3, F_NONE),
    rom("90015-08.w14", 0x180000, 0x080000, 0xf48a42c5, F_NONE),
];
static F1GPSTAR_ROAD1: &[RomEntry] = &[
    rom("90015-09.w13", 0x000000, 0x080000, 0x55f49315, F_NONE),
    rom("90015-10.w15", 0x080000, 0x080000, 0x678be0cb, F_NONE),
];
static F1GPSTAR_OKI1: &[RomEntry] = &[rom("90015-34.w32", 0x000000, 0x080000, 0x2ca9b062, F_NONE)];
static F1GPSTAR_OKI2: &[RomEntry] = &[rom("90015-33.w31", 0x000000, 0x080000, 0x6121d247, F_NONE)];

static F1GPSTAR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: F1GPSTAR_MAIN },
    RomRegionDesc {
        name: "road1cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: F1GPSTAR_ROAD1CPU,
    },
    RomRegionDesc {
        name: "road2cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: F1GPSTAR_ROAD2CPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: F1GPSTAR_SOUNDCPU,
    },
    RomRegionDesc { name: "user1", total_size: 0x080000, fill_byte: 0, entries: F1GPSTAR_USER1 },
    RomRegionDesc {
        name: "scroll0",
        total_size: 0x080000,
        fill_byte: 0,
        entries: F1GPSTAR_SCROLL0,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x080000,
        fill_byte: 0,
        entries: F1GPSTAR_SCROLL1,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x020000,
        fill_byte: 0,
        entries: F1GPSTAR_SCROLL2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x500000,
        fill_byte: 0,
        entries: F1GPSTAR_SPRITES,
    },
    RomRegionDesc { name: "road0", total_size: 0x200000, fill_byte: 0, entries: F1GPSTAR_ROAD0 },
    RomRegionDesc { name: "road1", total_size: 0x100000, fill_byte: 0, entries: F1GPSTAR_ROAD1 },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: F1GPSTAR_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: F1GPSTAR_OKI2 },
];

static F1GPSTAR3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: F1GPSTAR3_MAIN },
    RomRegionDesc {
        name: "road1cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: F1GPSTAR_ROAD1CPU,
    },
    RomRegionDesc {
        name: "road2cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: F1GPSTAR_ROAD2CPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: F1GPSTAR_SOUNDCPU,
    },
    RomRegionDesc { name: "user1", total_size: 0x080000, fill_byte: 0, entries: F1GPSTAR_USER1 },
    RomRegionDesc {
        name: "scroll0",
        total_size: 0x080000,
        fill_byte: 0,
        entries: F1GPSTAR_SCROLL0,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x080000,
        fill_byte: 0,
        entries: F1GPSTAR_SCROLL1,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x020000,
        fill_byte: 0,
        entries: F1GPSTAR_SCROLL2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x500000,
        fill_byte: 0,
        entries: F1GPSTAR_SPRITES,
    },
    RomRegionDesc { name: "road0", total_size: 0x200000, fill_byte: 0, entries: F1GPSTAR_ROAD0 },
    RomRegionDesc { name: "road1", total_size: 0x100000, fill_byte: 0, entries: F1GPSTAR_ROAD1 },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: F1GPSTAR_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: F1GPSTAR_OKI2 },
];

static F1GPSTAR2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: F1GPSTAR2_MAIN },
    RomRegionDesc {
        name: "road1cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: F1GPSTAR_ROAD1CPU,
    },
    RomRegionDesc {
        name: "road2cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: F1GPSTAR_ROAD2CPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: F1GPSTAR_SOUNDCPU,
    },
    RomRegionDesc { name: "user1", total_size: 0x080000, fill_byte: 0, entries: F1GPSTAR_USER1 },
    RomRegionDesc {
        name: "scroll0",
        total_size: 0x080000,
        fill_byte: 0,
        entries: F1GPSTAR_SCROLL0,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x080000,
        fill_byte: 0,
        entries: F1GPSTAR_SCROLL1,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x020000,
        fill_byte: 0,
        entries: F1GPSTAR_SCROLL2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x500000,
        fill_byte: 0,
        entries: F1GPSTAR_SPRITES,
    },
    RomRegionDesc { name: "road0", total_size: 0x200000, fill_byte: 0, entries: F1GPSTAR_ROAD0 },
    RomRegionDesc { name: "road1", total_size: 0x100000, fill_byte: 0, entries: F1GPSTAR_ROAD1 },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: F1GPSTAR_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: F1GPSTAR_OKI2 },
];

// =========================================================================
// Wild Pilot (wildplt)
// =========================================================================

static WILDPLT_MAIN: &[RomEntry] = &[
    rom("gp-9188a_27_ver1-4.bin", 0x000000, 0x040000, 0x4754f023, F_SKIP1),
    rom("gp-9188a_22_ver1-4.bin", 0x000001, 0x040000, 0x9e099111, F_SKIP1),
];
static WILDPLT_ROAD1CPU: &[RomEntry] = &[
    rom("gp-9188a_16_ver1-0.bin", 0x000000, 0x020000, 0x75e48920, F_SKIP1),
    rom("gp-9188a_11_ver1-0.bin", 0x000001, 0x020000, 0x8174e65b, F_SKIP1),
];
static WILDPLT_ROAD2CPU: &[RomEntry] = &[
    rom("gp-9188a_06_ver1-0.bin", 0x000000, 0x020000, 0x99139696, F_SKIP1),
    rom("gp-9188a_01_ver1-0.bin", 0x000001, 0x020000, 0x2c3d7ec4, F_SKIP1),
];
static WILDPLT_SOUNDCPU: &[RomEntry] = &[
    rom("wp-92116_3_ver1-1.bin", 0x000000, 0x020000, 0x51dd594b, F_SKIP1),
    rom("wp-92116_4_ver1-1.bin", 0x000001, 0x020000, 0x9ba3cb7b, F_SKIP1),
];
static WILDPLT_IOCPU: &[RomEntry] = &[
    rom("wp-92116_5_ver1-0.bin", 0x000000, 0x020000, 0x8952e07c, F_SKIP1),
    rom("wp-92116_6_ver1-0.bin", 0x000001, 0x020000, 0x2c8108c2, F_SKIP1),
];
static WILDPLT_USER1: &[RomEntry] = &[
    rom("gp-9188a_26_ver1-0.bin", 0x000000, 0x040000, 0xbc48db69, F_SKIP1),
    rom("gp-9188a_21_ver1-0.bin", 0x000001, 0x040000, 0xc3192fbe, F_SKIP1),
];
static WILDPLT_SCROLL0: &[RomEntry] =
    &[rom("gp-9188a_25_ver1-0.bin", 0x000000, 0x080000, 0xe69d3ccc, F_NONE)];
static WILDPLT_SCROLL1: &[RomEntry] =
    &[rom("gp-9188a_28_ver1-0.bin", 0x000000, 0x080000, 0x2166c803, F_NONE)];
static WILDPLT_SCROLL2: &[RomEntry] =
    &[rom("gp-9188a_30_ver1-0.bin", 0x000000, 0x020000, 0x35478ed9, F_NONE)];
static WILDPLT_SPRITES: &[RomEntry] = &[
    rom("mr92020-11_w65.bin", 0x000000, 0x080000, 0x585448cb, F_SKIP1),
    rom("mr92020-12_w66.bin", 0x000001, 0x080000, 0x07104f78, F_SKIP1),
    rom("mr92020-13_w67.bin", 0x100000, 0x080000, 0xc4afa3dc, F_SKIP1),
    rom("mr92020-14_w68.bin", 0x100001, 0x080000, 0xc8676eca, F_SKIP1),
    rom("mr92020-15_w69.bin", 0x200000, 0x080000, 0xcc24a3d7, F_SKIP1),
    rom("mr92020-16_w70.bin", 0x200001, 0x080000, 0x6f4c9d4e, F_SKIP1),
    rom("gp-9189_7_ver1-0.bin", 0x300000, 0x080000, 0x1ea6a85d, F_SKIP1),
    rom("gp-9189_8_ver1-0.bin", 0x300001, 0x080000, 0xd9822da0, F_SKIP1),
    rom("gp-9189_9_ver1-0.bin", 0x400000, 0x080000, 0x0d4f6b5e, F_SKIP1),
    rom("gp-9189_10_ver1-0.bin", 0x400001, 0x080000, 0x9240969c, F_SKIP1),
];
static WILDPLT_ROAD0: &[RomEntry] = &[
    rom("mr92020-08_c50.bin", 0x000000, 0x080000, 0x5e840567, F_NONE),
    rom("mr92020-07_c49.bin", 0x080000, 0x080000, 0x48d8ecb2, F_NONE),
    rom("mr92020-06_c51.bin", 0x100000, 0x080000, 0xc00f1245, F_NONE),
    rom("mr92020-05_c48.bin", 0x180000, 0x080000, 0x74ef3306, F_NONE),
];
static WILDPLT_ROAD1: &[RomEntry] = &[
    rom("mr92020-04_c47.bin", 0x000000, 0x080000, 0xc752f467, F_NONE),
    rom("mr92020-03_c52.bin", 0x080000, 0x080000, 0x985b5fe0, F_NONE),
    rom("mr92020-02_c53.bin", 0x100000, 0x080000, 0xda961dd4, F_NONE),
    rom("mr92020-01_c46.bin", 0x180000, 0x080000, 0xf908c6e0, F_NONE),
];
static WILDPLT_OKI1: &[RomEntry] =
    &[rom("wp-92116_2_ver1-0.bin", 0x000000, 0x080000, 0x95237bd0, F_NONE)];
static WILDPLT_OKI2: &[RomEntry] =
    &[rom("wp-92116_1_ver1-0.bin", 0x000000, 0x080000, 0x559bafc3, F_NONE)];

static WILDPLT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: WILDPLT_MAIN },
    RomRegionDesc {
        name: "road1cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: WILDPLT_ROAD1CPU,
    },
    RomRegionDesc {
        name: "road2cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: WILDPLT_ROAD2CPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: WILDPLT_SOUNDCPU,
    },
    RomRegionDesc { name: "iocpu", total_size: 0x080000, fill_byte: 0, entries: WILDPLT_IOCPU },
    RomRegionDesc { name: "user1", total_size: 0x080000, fill_byte: 0, entries: WILDPLT_USER1 },
    RomRegionDesc { name: "scroll0", total_size: 0x080000, fill_byte: 0, entries: WILDPLT_SCROLL0 },
    RomRegionDesc { name: "scroll1", total_size: 0x080000, fill_byte: 0, entries: WILDPLT_SCROLL1 },
    RomRegionDesc { name: "scroll2", total_size: 0x020000, fill_byte: 0, entries: WILDPLT_SCROLL2 },
    RomRegionDesc { name: "sprites", total_size: 0x500000, fill_byte: 0, entries: WILDPLT_SPRITES },
    RomRegionDesc { name: "road0", total_size: 0x200000, fill_byte: 0, entries: WILDPLT_ROAD0 },
    RomRegionDesc { name: "road1", total_size: 0x200000, fill_byte: 0, entries: WILDPLT_ROAD1 },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: WILDPLT_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: WILDPLT_OKI2 },
];

// =========================================================================
// F-1 Grand Prix Star II (f1gpstr2)
// =========================================================================

static F1GPSTR2_MAIN: &[RomEntry] = &[
    rom("9188a-27.125", 0x000000, 0x040000, 0xee60b894, F_SKIP1),
    rom("9188a-22.92", 0x000001, 0x040000, 0xf229332b, F_SKIP1),
];
static F1GPSTR2_ROAD1CPU: &[RomEntry] = &[
    rom("9188a-16.70", 0x000000, 0x020000, 0x3b3d57a0, F_SKIP1),
    rom("9188a-11.46", 0x000001, 0x020000, 0x4d2afddf, F_SKIP1),
];
static F1GPSTR2_ROAD2CPU: &[RomEntry] = &[
    rom("9188a-6.27", 0x000000, 0x020000, 0x68faa23b, F_SKIP1),
    rom("9188a-1.2", 0x000001, 0x020000, 0xe4d83b4f, F_SKIP1),
];
static F1GPSTR2_SOUNDCPU: &[RomEntry] = &[
    rom("92116-3.37", 0x000000, 0x020000, 0x2a541095, F_SKIP1),
    rom("92116-4.38", 0x000001, 0x020000, 0x70da1825, F_SKIP1),
];
static F1GPSTR2_IOCPU: &[RomEntry] = &[
    rom("92116-5.116", 0x000000, 0x040000, 0xda16db49, F_SKIP1),
    rom("92116-6.117", 0x000001, 0x040000, 0x1f1e147a, F_SKIP1),
];
static F1GPSTR2_USER1: &[RomEntry] = &[
    rom("9188a-26.124", 0x000000, 0x040000, 0x8690bb79, F_SKIP1),
    rom("9188a-21.91", 0x000001, 0x040000, 0xc5a5807e, F_SKIP1),
];
static F1GPSTR2_SCROLL0: &[RomEntry] =
    &[rom("9188a-25.123", 0x000000, 0x080000, 0x000c83d2, F_NONE)];
static F1GPSTR2_SCROLL1: &[RomEntry] =
    &[rom("9188a-28.152", 0x000000, 0x080000, 0xe734f8ea, F_NONE)];
static F1GPSTR2_SCROLL2: &[RomEntry] =
    &[rom("9188a-30.174", 0x000000, 0x020000, 0xc5906023, F_NONE)];
static F1GPSTR2_SPRITES: &[RomEntry] = &[
    rom("92021-11.1", 0x000000, 0x100000, 0xfec883a7, F_SKIP1),
    rom("92021-12.2", 0x000001, 0x100000, 0xdf283a7e, F_SKIP1),
    rom("92021-13.11", 0x200000, 0x100000, 0x1ceb593a, F_SKIP1),
    rom("92021-14.12", 0x200001, 0x100000, 0x673c2c61, F_SKIP1),
    rom("92021-15.21", 0x400000, 0x100000, 0x66e8b197, F_SKIP1),
    rom("92021-16.22", 0x400001, 0x100000, 0x1f672dd8, F_SKIP1),
];
static F1GPSTR2_ROAD0: &[RomEntry] = &[
    rom("92021-08.64", 0x000000, 0x080000, 0x54ff00c4, F_NONE),
    rom("92021-07.63", 0x080000, 0x080000, 0x258d524a, F_NONE),
    rom("92021-06.62", 0x100000, 0x080000, 0xf1423efe, F_NONE),
    rom("92021-05.61", 0x180000, 0x080000, 0x88bb6db1, F_NONE),
];
static F1GPSTR2_ROAD1: &[RomEntry] = &[
    rom("92021-04.17", 0x000000, 0x080000, 0x3a2e6b1e, F_NONE),
    rom("92021-03.16", 0x080000, 0x080000, 0x1f041f65, F_NONE),
    rom("92021-02.15", 0x100000, 0x080000, 0xd0582ad8, F_NONE),
    rom("92021-01.14", 0x180000, 0x080000, 0x06e50be4, F_NONE),
];
static F1GPSTR2_OKI1: &[RomEntry] = &[rom("92116-2.18", 0x000000, 0x080000, 0x8c06cded, F_NONE)];
static F1GPSTR2_OKI2: &[RomEntry] = &[rom("92116-1.4", 0x000000, 0x080000, 0x8da37b9d, F_NONE)];

static F1GPSTR2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: F1GPSTR2_MAIN },
    RomRegionDesc {
        name: "road1cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: F1GPSTR2_ROAD1CPU,
    },
    RomRegionDesc {
        name: "road2cpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: F1GPSTR2_ROAD2CPU,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: F1GPSTR2_SOUNDCPU,
    },
    RomRegionDesc { name: "iocpu", total_size: 0x080000, fill_byte: 0, entries: F1GPSTR2_IOCPU },
    RomRegionDesc { name: "user1", total_size: 0x080000, fill_byte: 0, entries: F1GPSTR2_USER1 },
    RomRegionDesc {
        name: "scroll0",
        total_size: 0x080000,
        fill_byte: 0,
        entries: F1GPSTR2_SCROLL0,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x080000,
        fill_byte: 0,
        entries: F1GPSTR2_SCROLL1,
    },
    RomRegionDesc {
        name: "scroll2",
        total_size: 0x020000,
        fill_byte: 0,
        entries: F1GPSTR2_SCROLL2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x600000,
        fill_byte: 0,
        entries: F1GPSTR2_SPRITES,
    },
    RomRegionDesc { name: "road0", total_size: 0x200000, fill_byte: 0, entries: F1GPSTR2_ROAD0 },
    RomRegionDesc { name: "road1", total_size: 0x200000, fill_byte: 0, entries: F1GPSTR2_ROAD1 },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: F1GPSTR2_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: F1GPSTR2_OKI2 },
];

// =========================================================================
// Scud Hammer (scudhamm, scudhamma)
// =========================================================================

static SCUDHAMM_MAIN: &[RomEntry] = &[
    rom("scud_hammer_cf-92128b-3_ver.1.4.bin", 0x000000, 0x040000, 0x4747370e, F_SKIP1),
    rom("scud_hammer_cf-92128b-4_ver.1.4.bin", 0x000001, 0x040000, 0x7a04955c, F_SKIP1),
];
static SCUDHAMMA_MAIN: &[RomEntry] = &[
    rom("3", 0x000000, 0x040000, 0xa908e7bd, F_SKIP1),
    rom("4", 0x000001, 0x040000, 0x981c8b02, F_SKIP1),
];
static SCUDHAMM_SCROLL0: &[RomEntry] = &[rom("5", 0x000000, 0x080000, 0x714c115e, F_NONE)];
static SCUDHAMM_SCROLL1: &[RomEntry] = &[rom("6", 0x000000, 0x020000, 0xb39aab63, F_NONE)];
static SCUDHAMM_SPRITES: &[RomEntry] = &[
    rom("1.bot", 0x000000, 0x080000, 0x46450d73, F_SKIP1),
    rom("2.bot", 0x000001, 0x080000, 0xfb7b66dd, F_SKIP1),
    rom("3.bot", 0x100000, 0x080000, 0x7d45960b, F_SKIP1),
    rom("4.bot", 0x100001, 0x080000, 0x393b6a22, F_SKIP1),
    rom("5.bot", 0x200000, 0x080000, 0x7a3c33ad, F_SKIP1),
    rom("6.bot", 0x200001, 0x080000, 0xd19c4bf7, F_SKIP1),
    rom("7.bot", 0x300000, 0x080000, 0x9e5edf59, F_SKIP1),
    rom("8.bot", 0x300001, 0x080000, 0x4980051e, F_SKIP1),
    rom("9.bot", 0x400000, 0x080000, 0xc1b301f1, F_SKIP1),
    rom("10.bot", 0x400001, 0x080000, 0xdab4528f, F_SKIP1),
];
static SCUDHAMM_OKI1: &[RomEntry] = &[
    rom("2.l", 0x000000, 0x080000, 0x889311da, F_NONE),
    rom("2.h", 0x080000, 0x080000, 0x347928fc, F_NONE),
];
static SCUDHAMM_OKI2: &[RomEntry] = &[
    rom("1.l", 0x000000, 0x080000, 0x3c94aa90, F_NONE),
    rom("1.h", 0x080000, 0x080000, 0x5caee787, F_NONE),
];

static SCUDHAMM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: SCUDHAMM_MAIN },
    RomRegionDesc {
        name: "scroll0",
        total_size: 0x080000,
        fill_byte: 0,
        entries: SCUDHAMM_SCROLL0,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x020000,
        fill_byte: 0,
        entries: SCUDHAMM_SCROLL1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x500000,
        fill_byte: 0,
        entries: SCUDHAMM_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0, entries: SCUDHAMM_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0, entries: SCUDHAMM_OKI2 },
];

static SCUDHAMMA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: SCUDHAMMA_MAIN },
    RomRegionDesc {
        name: "scroll0",
        total_size: 0x080000,
        fill_byte: 0,
        entries: SCUDHAMM_SCROLL0,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x020000,
        fill_byte: 0,
        entries: SCUDHAMM_SCROLL1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x500000,
        fill_byte: 0,
        entries: SCUDHAMM_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0, entries: SCUDHAMM_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0, entries: SCUDHAMM_OKI2 },
];

// =========================================================================
// Arm Champs II (armchmp2, armchmp2o2, armchmp2o)
// =========================================================================

static ARMCHMP2_MAIN: &[RomEntry] = &[
    rom("4_ver_2.7.ic63", 0x000000, 0x020000, 0xe0cec032, F_SKIP1),
    rom("3_ver_2.7.ic62", 0x000001, 0x020000, 0x44186a37, F_SKIP1),
];
static ARMCHMP2O2_MAIN: &[RomEntry] = &[
    rom("ac-91106v2.6_4.ic63", 0x000000, 0x020000, 0xe0cec032, F_SKIP1),
    rom("ac-91106v2.6_3.ic62", 0x000001, 0x020000, 0x5de6da19, F_SKIP1),
];
static ARMCHMP2O_MAIN: &[RomEntry] = &[
    rom("ac91106_ver1.7_4.ic63", 0x000000, 0x020000, 0xaaa11bc7, F_SKIP1),
    rom("ac91106_ver1.7_3.ic62", 0x000001, 0x020000, 0xa7965879, F_SKIP1),
];
static ARMCHMP2_SCROLL0: &[RomEntry] =
    &[rom("mr91042-07-r66_6.ic95", 0x000000, 0x080000, 0xd1be8699, F_NONE)];
static ARMCHMP2_SCROLL1: &[RomEntry] =
    &[rom("ac91106_ver1.2_7.ic99", 0x000000, 0x020000, 0x09755aef, F_NONE)];
static ARMCHMP2_SPRITES: &[RomEntry] = &[
    rom("mr91042-01-r60_1.ic1", 0x000000, 0x080000, 0xfdfe6951, F_SKIP1),
    rom("mr91042-02-r61_2.ic2", 0x000001, 0x080000, 0x2e6c8b30, F_SKIP1),
    rom("mr91042-03-r62_3.ic5", 0x100000, 0x080000, 0x07ba6d3a, F_SKIP1),
    rom("mr91042-04-r63_4.ic6", 0x100001, 0x080000, 0xf37cb12c, F_SKIP1),
    rom("mr91042-05-r64_5.ic11", 0x200000, 0x080000, 0x7a3bb52d, F_SKIP1),
    rom("mr91042-06-r65_6.ic12", 0x200001, 0x080000, 0x5312a4f2, F_SKIP1),
];
static ARMCHMP2_OKI1: &[RomEntry] =
    &[rom("mr91042-08_2.ic57", 0x000000, 0x080000, 0xdc015f6c, F_NONE)];
static ARMCHMP2_OKI2: &[RomEntry] =
    &[rom("ac-91106v2.0_1.ic56", 0x000000, 0x080000, 0x0ff5cbcf, F_NONE)];
static ARMCHMP2O_OKI2: &[RomEntry] =
    &[rom("ac91106_ver1.2_1.ic56", 0x000000, 0x080000, 0x48208b69, F_NONE)];

static ARMCHMP2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: ARMCHMP2_MAIN },
    RomRegionDesc {
        name: "scroll0",
        total_size: 0x080000,
        fill_byte: 0,
        entries: ARMCHMP2_SCROLL0,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x020000,
        fill_byte: 0,
        entries: ARMCHMP2_SCROLL1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x300000,
        fill_byte: 0,
        entries: ARMCHMP2_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: ARMCHMP2_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: ARMCHMP2_OKI2 },
];

static ARMCHMP2O2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: ARMCHMP2O2_MAIN },
    RomRegionDesc {
        name: "scroll0",
        total_size: 0x080000,
        fill_byte: 0,
        entries: ARMCHMP2_SCROLL0,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x020000,
        fill_byte: 0,
        entries: ARMCHMP2_SCROLL1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x300000,
        fill_byte: 0,
        entries: ARMCHMP2_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: ARMCHMP2_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: ARMCHMP2_OKI2 },
];

static ARMCHMP2O_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: ARMCHMP2O_MAIN },
    RomRegionDesc {
        name: "scroll0",
        total_size: 0x080000,
        fill_byte: 0,
        entries: ARMCHMP2_SCROLL0,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x020000,
        fill_byte: 0,
        entries: ARMCHMP2_SCROLL1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x300000,
        fill_byte: 0,
        entries: ARMCHMP2_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x080000, fill_byte: 0, entries: ARMCHMP2_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x080000, fill_byte: 0, entries: ARMCHMP2O_OKI2 },
];

// =========================================================================
// Captain Flag (captflag) & Vs. Super Captain Flag (vscaptfl)
// =========================================================================

static CAPTFLAG_MAIN: &[RomEntry] = &[
    rom("cf-92128a_3_ver1.4.ic40", 0x000000, 0x020000, 0xe62af6ae, F_SKIP1),
    rom("cf-92128_4_ver1.4.ic46", 0x000001, 0x020000, 0xe773f87f, F_SKIP1),
];
static CAPTFLAG_SCROLL0: &[RomEntry] =
    &[rom("mr92027-11_w89.ic54", 0x000000, 0x080000, 0xd34cae3c, F_NONE)];
static CAPTFLAG_SCROLL1: &[RomEntry] =
    &[rom("cf-92128_6.ic55", 0x000000, 0x020000, 0x12debfc2, F_NONE)];
static CAPTFLAG_SPRITES: &[RomEntry] = &[
    rom("gp-9189_1.ic1", 0x000000, 0x080000, 0x03d69f0f, F_SKIP1),
    rom("gp-9189_2.ic2", 0x000001, 0x080000, 0xfbfba282, F_SKIP1),
    rom("mr92027-08_w85.ic5", 0x100000, 0x080000, 0x1e02abff, F_SKIP1),
    rom("mr92027-04_w86.ic6", 0x100001, 0x080000, 0x89dfe3e8, F_SKIP1),
    rom("gp-9189_5.ic11", 0x200000, 0x080000, 0xedc33285, F_SKIP1),
    rom("gp-9189_6.ic12", 0x200001, 0x080000, 0x99b8f6d8, F_SKIP1),
    rom("mr92027-07_w87.ic15", 0x300000, 0x080000, 0x07e49754, F_SKIP1),
    rom("mr92027-08_w88.ic16", 0x300001, 0x080000, 0xfb080dd6, F_SKIP1),
];
static CAPTFLAG_OKI1: &[RomEntry] =
    &[rom("mr92027-10_w27.ic19", 0x000000, 0x100000, 0x04bd729e, F_NONE)];
static CAPTFLAG_OKI2: &[RomEntry] =
    &[rom("mr92027-09_w26.ic18", 0x000000, 0x100000, 0x3aaa332a, F_NONE)];

static CAPTFLAG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: CAPTFLAG_MAIN },
    RomRegionDesc {
        name: "scroll0",
        total_size: 0x080000,
        fill_byte: 0,
        entries: CAPTFLAG_SCROLL0,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x020000,
        fill_byte: 0,
        entries: CAPTFLAG_SCROLL1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x400000,
        fill_byte: 0,
        entries: CAPTFLAG_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0, entries: CAPTFLAG_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0, entries: CAPTFLAG_OKI2 },
];

static VSCAPTFL_MAIN: &[RomEntry] = &[
    rom("vs.s.c.f-cf-92128-3_ver.1.3.ic40", 0x000000, 0x040000, 0xa52595af, F_SKIP1),
    rom("vs.s.c.f-cf-92128-4_ver.1.3.ic46", 0x000001, 0x040000, 0x1d015f55, F_SKIP1),
];
static VSCAPTFL_SCROLL0: &[RomEntry] =
    &[rom("mr92027_11.ic54", 0x000000, 0x080000, 0xd34cae3c, F_NONE)];
static VSCAPTFL_SCROLL1: &[RomEntry] =
    &[rom("vs-cf92128_6_ver1.0.ic55", 0x000000, 0x020000, 0x55c8db06, F_NONE)];
static VSCAPTFL_SPRITES: &[RomEntry] = &[
    rom("mr92027_01.ic1", 0x000000, 0x080000, 0x03d69f0f, F_SKIP1),
    rom("mr92027_02.ic2", 0x000001, 0x080000, 0xfbfba282, F_SKIP1),
    rom("mr92027_03.ic5", 0x100000, 0x080000, 0x1e02abff, F_SKIP1),
    rom("mr92027_04.ic6", 0x100001, 0x080000, 0x89dfe3e8, F_SKIP1),
    rom("mr92027_05.ic11", 0x200000, 0x080000, 0xedc33285, F_SKIP1),
    rom("mr92027_06.ic12", 0x200001, 0x080000, 0x99b8f6d8, F_SKIP1),
    rom("vs-gp9189_7_ver1.0.ic15", 0x300000, 0x080000, 0x63459f84, F_SKIP1),
    rom("vs-gp9189_8_ver1.0.ic16", 0x300001, 0x080000, 0xed40b351, F_SKIP1),
    rom("vs-gp9189_9_ver1.0.ic21", 0x400000, 0x080000, 0xeb20c7d4, F_SKIP1),
    rom("vs-gp9189_10_ver1.0.ic22", 0x400001, 0x080000, 0x5e24c3b0, F_SKIP1),
];
static VSCAPTFL_OKI1: &[RomEntry] =
    &[rom("vs-cf92128_2.ic19", 0x000000, 0x100000, 0x7629969c, F_NONE)];
static VSCAPTFL_OKI2: &[RomEntry] =
    &[rom("vs-cf92128_1.ic18", 0x000000, 0x100000, 0x50c99a47, F_NONE)];

static VSCAPTFL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: VSCAPTFL_MAIN },
    RomRegionDesc {
        name: "scroll0",
        total_size: 0x080000,
        fill_byte: 0,
        entries: VSCAPTFL_SCROLL0,
    },
    RomRegionDesc {
        name: "scroll1",
        total_size: 0x020000,
        fill_byte: 0,
        entries: VSCAPTFL_SCROLL1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x500000,
        fill_byte: 0,
        entries: VSCAPTFL_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0, entries: VSCAPTFL_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0, entries: VSCAPTFL_OKI2 },
];

/// All 8 static ROM set manifests for the `cischeat` multi-68000 driving/shooter family.
pub static CISCHEAT_ROM_SETS: &[RomSetDesc] = &[
    RomSetDesc {
        shortname: "bigrun",
        parent: None,
        bios: None,
        description: "Big Run (11th Rallye version, Europe?)",
        year: "1989",
        manufacturer: "Jaleco",
        driver_id: CISCHEAT_DRIVER_ID,
        screen: SCREEN_256X224,
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: true,
        regions: BIGRUN_REGIONS,
    },
    RomSetDesc {
        shortname: "bigrunu",
        parent: Some("bigrun"),
        bios: None,
        description: "Big Run (11th Rallye version, US?)",
        year: "1989",
        manufacturer: "Jaleco",
        driver_id: CISCHEAT_DRIVER_ID,
        screen: SCREEN_256X224,
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: true,
        regions: BIGRUNU_REGIONS,
    },
    RomSetDesc {
        shortname: "cischeat",
        parent: None,
        bios: None,
        description: "Cisco Heat",
        year: "1990",
        manufacturer: "Jaleco",
        driver_id: CISCHEAT_DRIVER_ID,
        screen: SCREEN_CISCHEAT,
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: true,
        regions: CISCHEAT_REGIONS,
    },
    RomSetDesc {
        shortname: "f1gpstar",
        parent: None,
        bios: None,
        description: "Grand Prix Star (ver 4.0)",
        year: "1992",
        manufacturer: "Jaleco",
        driver_id: CISCHEAT_DRIVER_ID,
        screen: SCREEN_256X224,
        players: 1,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: F1GPSTAR_REGIONS,
    },
    RomSetDesc {
        shortname: "f1gpstar3",
        parent: Some("f1gpstar"),
        bios: None,
        description: "Grand Prix Star (ver 3.0)",
        year: "1991",
        manufacturer: "Jaleco",
        driver_id: CISCHEAT_DRIVER_ID,
        screen: SCREEN_256X224,
        players: 1,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: F1GPSTAR3_REGIONS,
    },
    RomSetDesc {
        shortname: "f1gpstar2",
        parent: Some("f1gpstar"),
        bios: None,
        description: "Grand Prix Star (ver 2.0)",
        year: "1991",
        manufacturer: "Jaleco",
        driver_id: CISCHEAT_DRIVER_ID,
        screen: SCREEN_256X224,
        players: 1,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: F1GPSTAR2_REGIONS,
    },
    RomSetDesc {
        shortname: "wildplt",
        parent: None,
        bios: None,
        description: "Wild Pilot",
        year: "1992",
        manufacturer: "Jaleco",
        driver_id: CISCHEAT_DRIVER_ID,
        screen: SCREEN_256X224,
        players: 2,
        buttons: 3,
        uses_pointer: true,
        uses_analog: true,
        regions: WILDPLT_REGIONS,
    },
    RomSetDesc {
        shortname: "f1gpstr2",
        parent: None,
        bios: None,
        description: "F-1 Grand Prix Star II",
        year: "1993",
        manufacturer: "Jaleco",
        driver_id: CISCHEAT_DRIVER_ID,
        screen: SCREEN_256X224,
        players: 1,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: F1GPSTR2_REGIONS,
    },
];

/// All 7 static ROM set manifests for the `scudhamm` single-68000 board family.
pub static SCUDHAMM_ROM_SETS: &[RomSetDesc] = &[
    RomSetDesc {
        shortname: "armchmp2",
        parent: None,
        bios: None,
        description: "Arm Champs II (ver 2.7)",
        year: "1992",
        manufacturer: "Jaleco",
        driver_id: SCUDHAMM_DRIVER_ID,
        screen: SCREEN_SCUDHAMM,
        players: 1,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: ARMCHMP2_REGIONS,
    },
    RomSetDesc {
        shortname: "armchmp2o2",
        parent: Some("armchmp2"),
        bios: None,
        description: "Arm Champs II (ver 2.6)",
        year: "1992",
        manufacturer: "Jaleco",
        driver_id: SCUDHAMM_DRIVER_ID,
        screen: SCREEN_SCUDHAMM,
        players: 1,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: ARMCHMP2O2_REGIONS,
    },
    RomSetDesc {
        shortname: "armchmp2o",
        parent: Some("armchmp2"),
        bios: None,
        description: "Arm Champs II (ver 1.7)",
        year: "1992",
        manufacturer: "Jaleco",
        driver_id: SCUDHAMM_DRIVER_ID,
        screen: SCREEN_SCUDHAMM,
        players: 1,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: ARMCHMP2O_REGIONS,
    },
    RomSetDesc {
        shortname: "captflag",
        parent: None,
        bios: None,
        description: "Captain Flag (Japan)",
        year: "1993",
        manufacturer: "Jaleco",
        driver_id: SCUDHAMM_DRIVER_ID,
        screen: SCREEN_SCUDHAMM,
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: CAPTFLAG_REGIONS,
    },
    RomSetDesc {
        shortname: "vscaptfl",
        parent: None,
        bios: None,
        description: "Vs. Super Captain Flag (Japan)",
        year: "1993",
        manufacturer: "Jaleco",
        driver_id: SCUDHAMM_DRIVER_ID,
        screen: SCREEN_SCUDHAMM,
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: VSCAPTFL_REGIONS,
    },
    RomSetDesc {
        shortname: "scudhamm",
        parent: None,
        bios: None,
        description: "Scud Hammer (Japan, ver 1.4)",
        year: "1994",
        manufacturer: "Jaleco",
        driver_id: SCUDHAMM_DRIVER_ID,
        screen: SCREEN_SCUDHAMM,
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: true,
        regions: SCUDHAMM_REGIONS,
    },
    RomSetDesc {
        shortname: "scudhamma",
        parent: Some("scudhamm"),
        bios: None,
        description: "Scud Hammer (Japan, older version?)",
        year: "1994",
        manufacturer: "Jaleco",
        driver_id: SCUDHAMM_DRIVER_ID,
        screen: SCREEN_SCUDHAMM,
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: true,
        regions: SCUDHAMMA_REGIONS,
    },
];
