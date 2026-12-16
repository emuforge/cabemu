//! Static ROM set manifests for the Jaleco Tetris Plus 2 (`tetrisp2`) 2D arcade board family.
//!
//! Covers all 17 pure-2D ROM sets (7 parents + 10 clones) from audited MAME `mame0289`
//! (`src/mame/jaleco/tetrisp2.cpp`, `BSD-3-Clause`):
//! - `tetrisp2` (`tetrisp2a`, `tetrisp2j`, `tetrisp2ja`)
//! - `nndmseal` (`nndmseal11`, `nndmseala`, `nndmsealb`, `nndmsealc`, `nndmseald`)
//! - `rockn` (`rockna`), `rockn2`, `rockn3`, `rockn4`
//! - `rocknms` (`rocknms10`)
//!
//! Note: `vjslap` / `vjdash` / `vjdasha` and `stepstag` / `step3` require an external
//! x86 PC with IDE HDD CHD images (`jaleco_vj_pc`) and have undumped ROMs/HDDs, so
//! they are outside this ROM-only 2D arcade driver family.
#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Board driver identifier for the Jaleco Tetris Plus 2 hardware family.
pub const DRIVER_ID: &str = "tetrisp2";

/// Hardware sub-variant within the `tetrisp2` 68000 board family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TetrisP2Variant {
    /// Tetris Plus 2 (World, V2.8 / V2.7): YMZ280B, byte-swapped NVRAM, protection bits.
    TetrisP2World,
    /// Tetris Plus 2 (Japan, V2.2 / V2.1): YMZ280B, Japanese language default.
    TetrisP2Japan,
    /// Nandemo Seal Iinkai: 384x240 flipped-X, OKI6295 banked sound, BG scroll offset -4.
    NndmSeal,
    /// Rock'n Tread 1: ROT270, 256x16 BG tilemap, YMZ280B single-bank (`0xC00000`), protect=1.
    Rockn1,
    /// Rock'n Tread 2: ROT270, 256x16 BG tilemap, YMZ280B 3-bank (`0x400000`), protect=2.
    Rockn2,
    /// Rock'n 3 / Rock'n 4: ROT270, 256x16 BG tilemap, YMZ280B 3-bank, protect=4.
    Rockn3,
    /// Rock'n MegaSession: dual 68000 + dual screens, YMZ280B single-bank, protect=3.
    RocknMs,
}

/// Returns the [`TetrisP2Variant`] for a given `tetrisp2` family shortname.
#[must_use]
pub fn variant_for(shortname: &str) -> TetrisP2Variant {
    match shortname {
        "tetrisp2j" | "tetrisp2ja" => TetrisP2Variant::TetrisP2Japan,
        "nndmseal" | "nndmseal11" | "nndmseala" | "nndmsealb" | "nndmsealc" | "nndmseald" => {
            TetrisP2Variant::NndmSeal
        }
        "rockn" | "rockna" => TetrisP2Variant::Rockn1,
        "rockn2" => TetrisP2Variant::Rockn2,
        "rockn3" | "rockn4" => TetrisP2Variant::Rockn3,
        "rocknms" | "rocknms10" => TetrisP2Variant::RocknMs,
        _ => TetrisP2Variant::TetrisP2World,
    }
}

const REFRESH_48MHZ_320: f64 = (48_000_000.0 / 8.0) / (384.0 * 263.0);
const REFRESH_NNDMSEAL: f64 = (42_954_545.0 / 6.0) / (455.0 * 262.0);

const SCREEN_TETRISP2: ScreenSpec = ScreenSpec {
    width: 320,
    height: 224,
    refresh_hz: REFRESH_48MHZ_320,
    orientation: Orientation::Horizontal,
};

const SCREEN_NNDMSEAL: ScreenSpec = ScreenSpec {
    width: 384,
    height: 240,
    refresh_hz: REFRESH_NNDMSEAL,
    orientation: Orientation::Horizontal,
};

const SCREEN_ROCKN: ScreenSpec = ScreenSpec {
    width: 320,
    height: 224,
    refresh_hz: REFRESH_48MHZ_320,
    orientation: Orientation::Rotate270,
};

const SCREEN_ROCKNMS: ScreenSpec = ScreenSpec {
    width: 320,
    height: 448,
    refresh_hz: REFRESH_48MHZ_320,
    orientation: Orientation::Horizontal,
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
const F_WORD32: RomFlags = RomFlags::GROUP_2_SKIP_2;
const F_BAD_SKIP1: RomFlags = RomFlags::SKIP_1.with(RomFlags::BAD_DUMP);
const F_BAD_WORD32: RomFlags = RomFlags::GROUP_2_SKIP_2.with(RomFlags::BAD_DUMP);
const F_BAD: RomFlags = RomFlags::BAD_DUMP;

// =========================================================================
// Tetris Plus 2 (World & Japan)
// =========================================================================

static TETRISP2_SPRITE: &[RomEntry] = &[
    rom("96019-01.9", 0x000000, 0x400000, 0x06f7dc64, F_WORD32),
    rom("96019-02.8", 0x000002, 0x400000, 0x3e613bed, F_WORD32),
];

static TETRISP2_BG: &[RomEntry] = &[rom("96019-06.13", 0x000000, 0x400000, 0x16f7093c, F_NONE)];
static TETRISP2_ROT: &[RomEntry] = &[rom("96019-04.6", 0x000000, 0x100000, 0xb849dec9, F_NONE)];
static TETRISP2_FG: &[RomEntry] = &[rom("tetp2-10.ic27", 0x000000, 0x080000, 0x34dd1bad, F_NONE)];
static TETRISP2_YMZ: &[RomEntry] = &[rom("96019-07.7", 0x000000, 0x400000, 0xa8a61954, F_NONE)];

static TETRISP2_MAIN: &[RomEntry] = &[
    rom("tet2_4_ver2.8.ic59", 0x000000, 0x080000, 0xe67f9c51, F_SKIP1),
    rom("tet2_1_ver2.8.ic65", 0x000001, 0x080000, 0x5020a4ed, F_SKIP1),
];

static TETRISP2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: TETRISP2_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x800000, fill_byte: 0, entries: TETRISP2_SPRITE },
    RomRegionDesc { name: "tiles_bg", total_size: 0x800000, fill_byte: 0, entries: TETRISP2_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x100000, fill_byte: 0, entries: TETRISP2_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x080000, fill_byte: 0, entries: TETRISP2_FG },
    RomRegionDesc { name: "ymz", total_size: 0x400000, fill_byte: 0, entries: TETRISP2_YMZ },
];

static TETRISP2A_MAIN: &[RomEntry] = &[
    rom("tet2_4_ver2.7.ic59", 0x000000, 0x080000, 0x3070bfde, F_SKIP1),
    rom("tet2_1_ver2.7.ic65", 0x000001, 0x080000, 0xfe3eb1d2, F_SKIP1),
];

static TETRISP2A_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: TETRISP2A_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x800000, fill_byte: 0, entries: TETRISP2_SPRITE },
    RomRegionDesc { name: "tiles_bg", total_size: 0x800000, fill_byte: 0, entries: TETRISP2_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x100000, fill_byte: 0, entries: TETRISP2_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x080000, fill_byte: 0, entries: TETRISP2_FG },
    RomRegionDesc { name: "ymz", total_size: 0x400000, fill_byte: 0, entries: TETRISP2_YMZ },
];

static TETRISP2J_MAIN: &[RomEntry] = &[
    rom("tet2_4_ver2.2.ic59", 0x000000, 0x080000, 0x5bfa32c8, F_SKIP1),
    rom("tet2_1_ver2.2.ic65", 0x000001, 0x080000, 0x919116d0, F_SKIP1),
];

static TETRISP2J_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: TETRISP2J_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x800000, fill_byte: 0, entries: TETRISP2_SPRITE },
    RomRegionDesc { name: "tiles_bg", total_size: 0x400000, fill_byte: 0, entries: TETRISP2_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x100000, fill_byte: 0, entries: TETRISP2_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x080000, fill_byte: 0, entries: TETRISP2_FG },
    RomRegionDesc { name: "ymz", total_size: 0x400000, fill_byte: 0, entries: TETRISP2_YMZ },
];

static TETRISP2JA_MAIN: &[RomEntry] = &[
    rom("tet2_ic4_ver2.1.ic59", 0x000000, 0x080000, 0x5bfa32c8, F_SKIP1),
    rom("tet2_ic1_ver2.1.ic65", 0x000001, 0x080000, 0x5b5f8377, F_SKIP1),
];

static TETRISP2JA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: TETRISP2JA_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x800000, fill_byte: 0, entries: TETRISP2_SPRITE },
    RomRegionDesc { name: "tiles_bg", total_size: 0x400000, fill_byte: 0, entries: TETRISP2_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x100000, fill_byte: 0, entries: TETRISP2_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x080000, fill_byte: 0, entries: TETRISP2_FG },
    RomRegionDesc { name: "ymz", total_size: 0x400000, fill_byte: 0, entries: TETRISP2_YMZ },
];

// =========================================================================
// Nandemo Seal Iinkai (6 sets)
// =========================================================================

static EMPTY_ROMS: &[RomEntry] = &[];

static NNDMSEAL_MAIN: &[RomEntry] = &[
    rom("cawaii 1 ver1.3.1", 0x000000, 0x040000, 0xc48ea4d9, F_SKIP1),
    rom("cawaii 3 ver1.3.3", 0x000001, 0x040000, 0xa8b85eb6, F_SKIP1),
];
static NNDMSEAL_BG: &[RomEntry] = &[
    rom("mr97006-02.5", 0x000000, 0x200000, 0x4793f84e, F_NONE),
    rom("mr97001-01.6", 0x200000, 0x200000, 0xdd648e8a, F_NONE),
];
static NNDMSEAL_ROT: &[RomEntry] = &[rom("mr97006-01.2", 0x000000, 0x200000, 0x32283485, F_NONE)];
static NNDMSEAL_FG: &[RomEntry] = &[rom("mr97006-04.8", 0x000000, 0x100000, 0x6726a25b, F_NONE)];
static NNDMSEAL_OKI: &[RomEntry] = &[rom("mr96017-04.9", 0x000000, 0x200000, 0xc2e7b444, F_NONE)];

static NNDMSEAL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: NNDMSEAL_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x100000, fill_byte: 0, entries: EMPTY_ROMS },
    RomRegionDesc { name: "tiles_bg", total_size: 0x400000, fill_byte: 0, entries: NNDMSEAL_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x200000, fill_byte: 0, entries: NNDMSEAL_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x100000, fill_byte: 0, entries: NNDMSEAL_FG },
    RomRegionDesc { name: "oki", total_size: 0x200000, fill_byte: 0, entries: NNDMSEAL_OKI },
];

static NNDMSEAL11_MAIN: &[RomEntry] = &[
    rom("cawaii 1 ver1.1.1", 0x000000, 0x040000, 0x45acea25, F_SKIP1),
    rom("cawaii 3 ver1.1.3", 0x000001, 0x040000, 0x0754d96a, F_SKIP1),
];

static NNDMSEAL11_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: NNDMSEAL11_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x100000, fill_byte: 0, entries: EMPTY_ROMS },
    RomRegionDesc { name: "tiles_bg", total_size: 0x400000, fill_byte: 0, entries: NNDMSEAL_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x200000, fill_byte: 0, entries: NNDMSEAL_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x100000, fill_byte: 0, entries: NNDMSEAL_FG },
    RomRegionDesc { name: "oki", total_size: 0x200000, fill_byte: 0, entries: NNDMSEAL_OKI },
];

static NNDMSEALA_MAIN: &[RomEntry] = &[
    rom("1.ic1", 0x000000, 0x040000, 0x4eab8565, F_SKIP1),
    rom("3.ic3", 0x000001, 0x040000, 0x054ba50f, F_SKIP1),
];
static NNDMSEALA_BG: &[RomEntry] = &[rom("mr97032-02.ic5", 0x000000, 0x200000, 0x460f16bd, F_NONE)];
static NNDMSEALA_ROT: &[RomEntry] =
    &[rom("mr97032-01.ic2", 0x000000, 0x400000, 0x18c1a394, F_NONE)];
static NNDMSEALA_FG: &[RomEntry] = &[rom("mr97032-03.ic8", 0x000000, 0x100000, 0x5678a378, F_NONE)];
static NNDMSEALA_OKI: &[RomEntry] =
    &[rom("mr97016-04.ic9", 0x000000, 0x200000, 0xf421232b, F_NONE)];

static NNDMSEALA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: NNDMSEALA_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x100000, fill_byte: 0, entries: EMPTY_ROMS },
    RomRegionDesc { name: "tiles_bg", total_size: 0x200000, fill_byte: 0, entries: NNDMSEALA_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x400000, fill_byte: 0, entries: NNDMSEALA_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x100000, fill_byte: 0, entries: NNDMSEALA_FG },
    RomRegionDesc { name: "oki", total_size: 0x200000, fill_byte: 0, entries: NNDMSEALA_OKI },
];

static NNDMSEALB_MAIN: &[RomEntry] = &[
    rom("1-ver1.1.ic1", 0x000000, 0x040000, 0xb0845ef3, F_SKIP1),
    rom("3-ver1.1.ic3", 0x000001, 0x040000, 0x405a51f6, F_SKIP1),
];
static NNDMSEALB_BG: &[RomEntry] = &[rom("mr98009-02.ic6", 0x000000, 0x200000, 0x94f1a8ba, F_NONE)];
static NNDMSEALB_ROT: &[RomEntry] =
    &[rom("mr98009-01.ic2", 0x000000, 0x400000, 0xb3451bd0, F_NONE)];
static NNDMSEALB_FG: &[RomEntry] =
    &[rom("mr98009-03.ic10", 0x000000, 0x100000, 0xf0574f06, F_NONE)];
static NNDMSEALB_OKI: &[RomEntry] =
    &[rom("mr97016-04.ic12", 0x000000, 0x200000, 0xf421232b, F_NONE)];

static NNDMSEALB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: NNDMSEALB_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x100000, fill_byte: 0, entries: EMPTY_ROMS },
    RomRegionDesc { name: "tiles_bg", total_size: 0x200000, fill_byte: 0, entries: NNDMSEALB_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x400000, fill_byte: 0, entries: NNDMSEALB_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x100000, fill_byte: 0, entries: NNDMSEALB_FG },
    RomRegionDesc { name: "oki", total_size: 0x200000, fill_byte: 0, entries: NNDMSEALB_OKI },
];

static NNDMSEALC_MAIN: &[RomEntry] = &[
    rom("ver1.0.ic1", 0x000000, 0x040000, 0xcd75ae3f, F_SKIP1),
    rom("ver1.0.ic3", 0x000001, 0x040000, 0x42a0eb1c, F_SKIP1),
];
static NNDMSEALC_BG: &[RomEntry] = &[rom("mr98058-02.ic7", 0x000000, 0x400000, 0x9d8401e3, F_NONE)];
static NNDMSEALC_ROT: &[RomEntry] =
    &[rom("mr98058-01.ic2", 0x000000, 0x400000, 0xa10848f0, F_NONE)];
static NNDMSEALC_FG: &[RomEntry] =
    &[rom("mr98058-03.ic10", 0x000000, 0x100000, 0x4696609b, F_NONE)];
static NNDMSEALC_OKI: &[RomEntry] =
    &[rom("mr97016-04.ic16", 0x000000, 0x200000, 0xf421232b, F_NONE)];

static NNDMSEALC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: NNDMSEALC_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x100000, fill_byte: 0, entries: EMPTY_ROMS },
    RomRegionDesc { name: "tiles_bg", total_size: 0x400000, fill_byte: 0, entries: NNDMSEALC_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x400000, fill_byte: 0, entries: NNDMSEALC_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x100000, fill_byte: 0, entries: NNDMSEALC_FG },
    RomRegionDesc { name: "oki", total_size: 0x200000, fill_byte: 0, entries: NNDMSEALC_OKI },
];

static NNDMSEALD_MAIN: &[RomEntry] = &[
    rom("nandemo.6.rom1.ver1.1.ic1", 0x000000, 0x040000, 0xe0d9bcf1, F_SKIP1),
    rom("nandemo.6.rom1.ver1.1.ic3", 0x000001, 0x040000, 0x9e67e597, F_SKIP1),
];
static NNDMSEALD_BG: &[RomEntry] = &[rom("mr97016-02.ic7", 0x000000, 0x200000, 0x15d4200c, F_NONE)];
static NNDMSEALD_ROT: &[RomEntry] = &[
    rom("mr97016-01.ic2", 0x000000, 0x200000, 0xb1edf0c8, F_NONE),
    rom("mr97016-05.ic4", 0x200000, 0x200000, 0xadabc618, F_NONE),
];
static NNDMSEALD_FG: &[RomEntry] =
    &[rom("mr97016-03.ic10", 0x000000, 0x100000, 0x496c1ea1, F_NONE)];

static NNDMSEALD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x080000, fill_byte: 0, entries: NNDMSEALD_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x100000, fill_byte: 0, entries: EMPTY_ROMS },
    RomRegionDesc { name: "tiles_bg", total_size: 0x400000, fill_byte: 0, entries: NNDMSEALD_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x400000, fill_byte: 0, entries: NNDMSEALD_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x100000, fill_byte: 0, entries: NNDMSEALD_FG },
    RomRegionDesc { name: "oki", total_size: 0x200000, fill_byte: 0, entries: NNDMSEALC_OKI },
];

// =========================================================================
// Rock'n Tread 1, 2, 3, 4 & MegaSession
// =========================================================================

static ROCKN_MAIN: &[RomEntry] = &[
    rom("rock_n_1_vj-98344_1.bin", 0x000001, 0x080000, 0x4cf79e58, F_SKIP1),
    rom("rock_n_1_vj-98344_4.bin", 0x000000, 0x080000, 0xcaa33f79, F_SKIP1),
];
static ROCKN_SPRITE: &[RomEntry] = &[
    rom("rock_n_1_vj-98344_8.bin", 0x000002, 0x200000, 0xfa3f6f9c, F_WORD32),
    rom("rock_n_1_vj-98344_9.bin", 0x000000, 0x200000, 0x3d12a688, F_WORD32),
];
static ROCKN_BG: &[RomEntry] =
    &[rom("rock_n_1_vj-98344_13.bin", 0x000000, 0x200000, 0x261b99a0, F_NONE)];
static ROCKN_ROT: &[RomEntry] =
    &[rom("rock_n_1_vj-98344_6.bin", 0x000000, 0x100000, 0x5551717f, F_NONE)];
static ROCKN_FG: &[RomEntry] =
    &[rom("rock_n_1_vj-98344_10.bin", 0x000000, 0x080000, 0x918663a8, F_NONE)];
static ROCKN_YMZ: &[RomEntry] = &[
    rom("sound00", 0x0000000, 0x0400000, 0xc354f753, F_NONE),
    rom("sound01", 0x0400000, 0x0400000, 0x5b42999e, F_NONE),
    rom("sound02", 0x0800000, 0x0400000, 0x8306f302, F_NONE),
    rom("sound03", 0x0c00000, 0x0400000, 0x3fda842c, F_NONE),
    rom("sound04", 0x1000000, 0x0400000, 0x86d4f289, F_NONE),
    rom("sound05", 0x1400000, 0x0400000, 0xf8dbf47d, F_NONE),
    rom("sound06", 0x1800000, 0x0400000, 0x525aff97, F_NONE),
    rom("sound07", 0x1c00000, 0x0400000, 0x5bd8bb95, F_NONE),
    rom("sound08", 0x2000000, 0x0400000, 0x304c1643, F_NONE),
    rom("sound09", 0x2400000, 0x0400000, 0x78c22c56, F_NONE),
    rom("sound10", 0x2800000, 0x0400000, 0xd5e8d8a5, F_NONE),
    rom("sound11", 0x2c00000, 0x0400000, 0x569ef4dd, F_NONE),
    rom("sound12", 0x3000000, 0x0400000, 0xaae8d59c, F_NONE),
    rom("sound13", 0x3400000, 0x0400000, 0x9ec1459b, F_NONE),
    rom("sound14", 0x3800000, 0x0400000, 0xb26f9a81, F_NONE),
];

static ROCKN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: ROCKN_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x400000, fill_byte: 0, entries: ROCKN_SPRITE },
    RomRegionDesc { name: "tiles_bg", total_size: 0x200000, fill_byte: 0, entries: ROCKN_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x100000, fill_byte: 0, entries: ROCKN_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x080000, fill_byte: 0, entries: ROCKN_FG },
    RomRegionDesc { name: "ymz", total_size: 0x6400000, fill_byte: 0xFF, entries: ROCKN_YMZ },
];

static ROCKNA_MAIN: &[RomEntry] = &[
    rom("rock_n_1_vj-98344_1", 0x000001, 0x080000, 0x6078fa48, F_SKIP1),
    rom("rock_n_1_vj-98344_4", 0x000000, 0x080000, 0xc8310bd0, F_SKIP1),
];

static ROCKNA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: ROCKNA_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x400000, fill_byte: 0, entries: ROCKN_SPRITE },
    RomRegionDesc { name: "tiles_bg", total_size: 0x200000, fill_byte: 0, entries: ROCKN_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x100000, fill_byte: 0, entries: ROCKN_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x080000, fill_byte: 0, entries: ROCKN_FG },
    RomRegionDesc { name: "ymz", total_size: 0x6400000, fill_byte: 0xFF, entries: ROCKN_YMZ },
];

static ROCKN2_MAIN: &[RomEntry] = &[
    rom("rock_n_2_vj-98344_1_v1.0", 0x000001, 0x080000, 0x854b5a45, F_SKIP1),
    rom("rock_n_2_vj-98344_4_v1.0", 0x000000, 0x080000, 0x4665bbd2, F_SKIP1),
];
static ROCKN2_SPRITE: &[RomEntry] = &[
    rom("rock_n_2_vj-98344_8_v1.0", 0x000002, 0x200000, 0x673ce2c2, F_WORD32),
    rom("rock_n_2_vj-98344_9_v1.0", 0x000000, 0x200000, 0x9d3968cf, F_WORD32),
];
static ROCKN2_BG: &[RomEntry] =
    &[rom("rock_n_2_vj-98344_13_v1.0", 0x000000, 0x200000, 0xe35c55b3, F_NONE)];
static ROCKN2_ROT: &[RomEntry] =
    &[rom("rock_n_2_vj-98344_6_v1.0", 0x000000, 0x200000, 0x241d7449, F_NONE)];
static ROCKN2_FG: &[RomEntry] =
    &[rom("rock_n_2_vj-98344_10_v1.0", 0x000000, 0x080000, 0xae74d5b3, F_NONE)];
static ROCKN2_YMZ: &[RomEntry] = &[
    rom("sound00", 0x0000000, 0x0400000, 0x4e9611a3, F_NONE),
    rom("sound01", 0x0400000, 0x0400000, 0xec600f13, F_NONE),
    rom("sound02", 0x0800000, 0x0400000, 0x8306f302, F_NONE),
    rom("sound03", 0x0c00000, 0x0400000, 0x3fda842c, F_NONE),
    rom("sound04", 0x1000000, 0x0400000, 0x86d4f289, F_NONE),
    rom("sound05", 0x1400000, 0x0400000, 0xf8dbf47d, F_NONE),
    rom("sound06", 0x1800000, 0x0400000, 0x06f7bd63, F_NONE),
    rom("sound07", 0x1c00000, 0x0400000, 0x22f042f6, F_NONE),
    rom("sound08", 0x2000000, 0x0400000, 0xdd294d8e, F_NONE),
    rom("sound09", 0x2400000, 0x0400000, 0x8fedee6e, F_NONE),
    rom("sound10", 0x2800000, 0x0400000, 0x01292f11, F_NONE),
    rom("sound11", 0x2c00000, 0x0400000, 0x20dc76ba, F_NONE),
    rom("sound12", 0x3000000, 0x0400000, 0x11fff0bc, F_NONE),
    rom("sound13", 0x3400000, 0x0400000, 0x2367dd18, F_NONE),
    rom("sound14", 0x3800000, 0x0400000, 0x75ced8c0, F_NONE),
    rom("sound15", 0x3c00000, 0x0400000, 0xaeaca380, F_NONE),
    rom("sound16", 0x4000000, 0x0400000, 0x21d50e32, F_NONE),
    rom("sound17", 0x4400000, 0x0400000, 0xde785a2a, F_NONE),
    rom("sound18", 0x4800000, 0x0400000, 0x18cabb1e, F_NONE),
    rom("sound19", 0x4c00000, 0x0400000, 0x33c89e53, F_NONE),
    rom("sound20", 0x5000000, 0x0400000, 0x89c1b088, F_NONE),
    rom("sound21", 0x5400000, 0x0400000, 0x13db74bd, F_NONE),
];

static ROCKN2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: ROCKN2_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x400000, fill_byte: 0, entries: ROCKN2_SPRITE },
    RomRegionDesc { name: "tiles_bg", total_size: 0x200000, fill_byte: 0, entries: ROCKN2_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x200000, fill_byte: 0, entries: ROCKN2_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x080000, fill_byte: 0, entries: ROCKN2_FG },
    RomRegionDesc { name: "ymz", total_size: 0x6400000, fill_byte: 0xFF, entries: ROCKN2_YMZ },
];

static ROCKN3_MAIN: &[RomEntry] = &[
    rom("rock_n_3_vj-98344_1_v1.0", 0x000001, 0x080000, 0xabc6ab4a, F_SKIP1),
    rom("rock_n_3_vj-98344_4_v1.0", 0x000000, 0x080000, 0x3ecba46e, F_SKIP1),
];
static ROCKN3_SPRITE: &[RomEntry] = &[
    rom("rock_n_3_vj-98344_8_v1.0", 0x000002, 0x200000, 0x468bf696, F_WORD32),
    rom("rock_n_3_vj-98344_9_v1.0", 0x000000, 0x200000, 0x8a61fc18, F_WORD32),
];
static ROCKN3_BG: &[RomEntry] =
    &[rom("rock_n_3_vj-98344_13_v1.0", 0x000000, 0x200000, 0xe01bf471, F_NONE)];
static ROCKN3_ROT: &[RomEntry] =
    &[rom("rock_n_3_vj-98344_6_v1.0", 0x000000, 0x200000, 0x4e146de5, F_NONE)];
static ROCKN3_FG: &[RomEntry] =
    &[rom("rock_n_3_vj-98344_10_v1.0", 0x000000, 0x080000, 0x8100039e, F_NONE)];
static ROCKN3_YMZ: &[RomEntry] = &[
    rom("mr99029-01.ic28", 0x0000000, 0x0400000, 0xe2f69042, F_NONE),
    rom("mr99029-02.ic1", 0x0400000, 0x0400000, 0xb328b18f, F_NONE),
    rom("mr99029-03.ic2", 0x0800000, 0x0400000, 0xf46438e3, F_NONE),
    rom("mr99029-04.ic3", 0x0c00000, 0x0400000, 0xb979e887, F_NONE),
    rom("mr99029-05.ic4", 0x1000000, 0x0400000, 0x0bb2c212, F_NONE),
    rom("mr99029-06.ic5", 0x1400000, 0x0400000, 0x3116e437, F_NONE),
    rom("mr99029-07.ic6", 0x1800000, 0x0400000, 0x26b37ef6, F_NONE),
    rom("mr99029-08.ic7", 0x1c00000, 0x0400000, 0x1dd3f4e3, F_NONE),
    rom("mr99029-09.ic8", 0x2000000, 0x0400000, 0xa1b03d67, F_NONE),
    rom("mr99029-10.ic10", 0x2400000, 0x0400000, 0x35107aac, F_NONE),
    rom("mr99029-11.ic11", 0x2800000, 0x0400000, 0x059ec592, F_NONE),
    rom("mr99029-12.ic12", 0x2c00000, 0x0400000, 0x84d4badb, F_NONE),
    rom("mr99029-13.ic13", 0x3000000, 0x0400000, 0x4527a9b7, F_NONE),
    rom("mr99029-14.ic14", 0x3400000, 0x0400000, 0xbfa4b7ce, F_NONE),
    rom("mr99029-15.ic15", 0x3800000, 0x0400000, 0xa2ccd2ce, F_NONE),
    rom("mr99029-16.ic16", 0x3c00000, 0x0400000, 0x95baf678, F_NONE),
    rom("mr99029-17.ic17", 0x4000000, 0x0400000, 0x5883c84b, F_NONE),
    rom("mr99029-18.ic19", 0x4400000, 0x0400000, 0xf92098ce, F_NONE),
    rom("mr99029-19.ic20", 0x4800000, 0x0400000, 0xdbb2c228, F_NONE),
    rom("mr99029-20.ic21", 0x4c00000, 0x0400000, 0x9efdae1c, F_NONE),
    rom("mr99029-21.ic22", 0x5000000, 0x0400000, 0x5f301b83, F_NONE),
];

static ROCKN3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: ROCKN3_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x400000, fill_byte: 0, entries: ROCKN3_SPRITE },
    RomRegionDesc { name: "tiles_bg", total_size: 0x200000, fill_byte: 0, entries: ROCKN3_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x200000, fill_byte: 0, entries: ROCKN3_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x080000, fill_byte: 0, entries: ROCKN3_FG },
    RomRegionDesc { name: "ymz", total_size: 0x6400000, fill_byte: 0xFF, entries: ROCKN3_YMZ },
];

static ROCKN4_MAIN: &[RomEntry] = &[
    rom("rock_n_4_vj-98344_1.bin", 0x000001, 0x080000, 0xc666caea, F_SKIP1),
    rom("rock_n_4_vj-98344_4.bin", 0x000000, 0x080000, 0xcc94e557, F_SKIP1),
];
static ROCKN4_SPRITE: &[RomEntry] = &[
    rom("rock_n_4_vj-98344_8.bin", 0x000002, 0x200000, 0x5eeae537, F_WORD32),
    rom("rock_n_4_vj-98344_9.bin", 0x000000, 0x200000, 0x3fedddc9, F_WORD32),
];
static ROCKN4_BG: &[RomEntry] =
    &[rom("rock_n_4_vj-98344_13.bin", 0x000000, 0x200000, 0xead41e79, F_NONE)];
static ROCKN4_ROT: &[RomEntry] =
    &[rom("rock_n_4_vj-98344_6.bin", 0x000000, 0x200000, 0xeb16fc67, F_NONE)];
static ROCKN4_FG: &[RomEntry] =
    &[rom("rock_n_4_vj-98344_10.bin", 0x000000, 0x100000, 0x37d50259, F_NONE)];
static ROCKN4_YMZ: &[RomEntry] = &[
    rom("sound00", 0x0000000, 0x0400000, 0x918ea8eb, F_NONE),
    rom("sound01", 0x0400000, 0x0400000, 0xc548e51e, F_NONE),
    rom("sound02", 0x0800000, 0x0400000, 0xffda0253, F_NONE),
    rom("sound03", 0x0c00000, 0x0400000, 0x1f813af5, F_NONE),
    rom("sound04", 0x1000000, 0x0400000, 0x035c4ff3, F_NONE),
    rom("sound05", 0x1400000, 0x0400000, 0x0f01f7b0, F_NONE),
    rom("sound06", 0x1800000, 0x0400000, 0x31574b1c, F_NONE),
    rom("sound07", 0x1c00000, 0x0400000, 0x388e2c91, F_NONE),
    rom("sound08", 0x2000000, 0x0400000, 0x6e7e3f23, F_NONE),
    rom("sound09", 0x2400000, 0x0400000, 0x39fa512f, F_NONE),
];

static ROCKN4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: ROCKN4_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x400000, fill_byte: 0, entries: ROCKN4_SPRITE },
    RomRegionDesc { name: "tiles_bg", total_size: 0x200000, fill_byte: 0, entries: ROCKN4_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x200000, fill_byte: 0, entries: ROCKN4_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x100000, fill_byte: 0, entries: ROCKN4_FG },
    RomRegionDesc { name: "ymz", total_size: 0x6400000, fill_byte: 0xFF, entries: ROCKN4_YMZ },
];

static ROCKNMS_MAIN: &[RomEntry] = &[
    rom("mast_prg1", 0x000001, 0x080000, 0xc36674f8, F_SKIP1),
    rom("mast_prg0", 0x000000, 0x080000, 0x69382065, F_SKIP1),
];
static ROCKNMS_SUB: &[RomEntry] = &[
    rom("slav_prg1", 0x000001, 0x080000, 0x769e2245, F_SKIP1),
    rom("slav_prg0", 0x000000, 0x080000, 0x55b8df65, F_SKIP1),
];
static ROCKNMS_SPRITE: &[RomEntry] = &[
    rom("mast_spr1", 0x000002, 0x400000, 0x520152dc, F_WORD32),
    rom("mast_spr0", 0x000000, 0x400000, 0x1caad02a, F_WORD32),
];
static ROCKNMS_BG: &[RomEntry] = &[rom("mast_back", 0x000000, 0x200000, 0x1ca30e3f, F_NONE)];
static ROCKNMS_ROT: &[RomEntry] = &[rom("mast_rot", 0x000000, 0x200000, 0x1f29b622, F_NONE)];
static ROCKNMS_FG: &[RomEntry] = &[rom("mast_front", 0x000000, 0x080000, 0xa4717579, F_NONE)];
static ROCKNMS_SUB_SPRITE: &[RomEntry] = &[
    rom("slav_spr1", 0x000002, 0x400000, 0x3f8124b0, F_WORD32),
    rom("slav_spr0", 0x000000, 0x400000, 0x48a7f5b1, F_WORD32),
];
static ROCKNMS_SUB_BG: &[RomEntry] = &[rom("slav_back", 0x000000, 0x200000, 0xf0a28e32, F_NONE)];
static ROCKNMS_SUB_ROT: &[RomEntry] = &[rom("slav_rot", 0x000000, 0x200000, 0x0bab21f4, F_NONE)];
static ROCKNMS_SUB_FG: &[RomEntry] = &[rom("slav_front", 0x000000, 0x080000, 0xb65734a7, F_NONE)];
static ROCKNMS_YMZ: &[RomEntry] = &[
    rom("sound00", 0x0000000, 0x0400000, 0x8bafae71, F_NONE),
    rom("sound01", 0x0400000, 0x0400000, 0xeec0589b, F_NONE),
    rom("sound02", 0x0800000, 0x0400000, 0x564aa972, F_NONE),
    rom("sound03", 0x0c00000, 0x0400000, 0x940302d0, F_NONE),
    rom("sound04", 0x1000000, 0x0400000, 0x766db7f8, F_NONE),
    rom("sound05", 0x1400000, 0x0400000, 0x3a3002f9, F_NONE),
    rom("sound06", 0x1800000, 0x0400000, 0x06b04df9, F_NONE),
    rom("sound07", 0x1c00000, 0x0400000, 0xda74305e, F_NONE),
    rom("sound08", 0x2000000, 0x0400000, 0xb5a0aa48, F_NONE),
    rom("sound09", 0x2400000, 0x0400000, 0x0fd4a088, F_NONE),
    rom("sound10", 0x2800000, 0x0400000, 0x33c89e53, F_NONE),
    rom("sound11", 0x2c00000, 0x0400000, 0xf9256a3f, F_NONE),
    rom("sound12", 0x3000000, 0x0400000, 0xb0a09f3e, F_NONE),
    rom("sound13", 0x3400000, 0x0400000, 0xd5cee673, F_NONE),
    rom("sound14", 0x3800000, 0x0400000, 0xb394aa8a, F_NONE),
    rom("sound15", 0x3c00000, 0x0400000, 0x6c791501, F_NONE),
    rom("sound16", 0x4000000, 0x0400000, 0xfe80159e, F_NONE),
    rom("sound17", 0x4400000, 0x0400000, 0x142c1159, F_NONE),
    rom("sound18", 0x4800000, 0x0400000, 0xcc595d85, F_NONE),
    rom("sound19", 0x4c00000, 0x0400000, 0x82b085a3, F_NONE),
    rom("sound20", 0x5000000, 0x0400000, 0xdd5e9680, F_NONE),
];

static ROCKNMS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: ROCKNMS_MAIN },
    RomRegionDesc { name: "sub", total_size: 0x100000, fill_byte: 0, entries: ROCKNMS_SUB },
    RomRegionDesc { name: "sprite", total_size: 0x800000, fill_byte: 0, entries: ROCKNMS_SPRITE },
    RomRegionDesc { name: "tiles_bg", total_size: 0x200000, fill_byte: 0, entries: ROCKNMS_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x200000, fill_byte: 0, entries: ROCKNMS_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x080000, fill_byte: 0, entries: ROCKNMS_FG },
    RomRegionDesc {
        name: "sub_sprite",
        total_size: 0x800000,
        fill_byte: 0,
        entries: ROCKNMS_SUB_SPRITE,
    },
    RomRegionDesc {
        name: "sub_tiles_bg",
        total_size: 0x200000,
        fill_byte: 0,
        entries: ROCKNMS_SUB_BG,
    },
    RomRegionDesc {
        name: "sub_tiles_rot",
        total_size: 0x200000,
        fill_byte: 0,
        entries: ROCKNMS_SUB_ROT,
    },
    RomRegionDesc {
        name: "sub_tiles_fg",
        total_size: 0x080000,
        fill_byte: 0,
        entries: ROCKNMS_SUB_FG,
    },
    RomRegionDesc { name: "ymz", total_size: 0x6400000, fill_byte: 0xFF, entries: ROCKNMS_YMZ },
];

static ROCKNMS10_MAIN: &[RomEntry] = &[
    rom("mast_prg1", 0x000001, 0x080000, 0xc36674f8, F_BAD_SKIP1),
    rom("mast_prg0", 0x000000, 0x080000, 0x69382065, F_BAD_SKIP1),
];
static ROCKNMS10_SUB: &[RomEntry] = &[
    rom("rtdxsub.vj-98344_7.1.ver1.0.ic65", 0x000001, 0x080000, 0x31aff145, F_SKIP1),
    rom("rtdxsub.vj-98344_7.4.ver1.0.ic59", 0x000000, 0x080000, 0x4382f0ac, F_SKIP1),
];
static ROCKNMS10_SPRITE: &[RomEntry] = &[
    rom("mast_spr1", 0x000002, 0x400000, 0x520152dc, F_BAD_WORD32),
    rom("mast_spr0", 0x000000, 0x400000, 0x1caad02a, F_BAD_WORD32),
];
static ROCKNMS10_BG: &[RomEntry] = &[rom("mast_back", 0x000000, 0x200000, 0x1ca30e3f, F_BAD)];
static ROCKNMS10_ROT: &[RomEntry] = &[rom("mast_rot", 0x000000, 0x200000, 0x1f29b622, F_BAD)];
static ROCKNMS10_FG: &[RomEntry] = &[rom("mast_front", 0x000000, 0x080000, 0xa4717579, F_BAD)];
static ROCKNMS10_SUB_SPRITE: &[RomEntry] = &[
    rom("slav_spr1", 0x000002, 0x400000, 0x35ff26d5, F_WORD32),
    rom("slav_spr0", 0x000000, 0x400000, 0x0ab5f497, F_WORD32),
];
static ROCKNMS10_SUB_BG: &[RomEntry] =
    &[rom("rtdxsub.vj-98344_7.13.ver1.0.ic10", 0x000000, 0x200000, 0xf0a28e32, F_NONE)];
static ROCKNMS10_SUB_ROT: &[RomEntry] =
    &[rom("rtdxsub.vj-98344_7.6.ver1.0.ic38", 0x000000, 0x200000, 0x886f33c0, F_NONE)];
static ROCKNMS10_SUB_FG: &[RomEntry] =
    &[rom("rtdxsub.vj-98344_7.10.ver1.0.ic19", 0x000000, 0x080000, 0xb65734a7, F_NONE)];

static ROCKNMS10_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0, entries: ROCKNMS10_MAIN },
    RomRegionDesc { name: "sub", total_size: 0x100000, fill_byte: 0, entries: ROCKNMS10_SUB },
    RomRegionDesc { name: "sprite", total_size: 0x800000, fill_byte: 0, entries: ROCKNMS10_SPRITE },
    RomRegionDesc { name: "tiles_bg", total_size: 0x200000, fill_byte: 0, entries: ROCKNMS10_BG },
    RomRegionDesc { name: "tiles_rot", total_size: 0x200000, fill_byte: 0, entries: ROCKNMS10_ROT },
    RomRegionDesc { name: "tiles_fg", total_size: 0x080000, fill_byte: 0, entries: ROCKNMS10_FG },
    RomRegionDesc {
        name: "sub_sprite",
        total_size: 0x800000,
        fill_byte: 0,
        entries: ROCKNMS10_SUB_SPRITE,
    },
    RomRegionDesc {
        name: "sub_tiles_bg",
        total_size: 0x200000,
        fill_byte: 0,
        entries: ROCKNMS10_SUB_BG,
    },
    RomRegionDesc {
        name: "sub_tiles_rot",
        total_size: 0x200000,
        fill_byte: 0,
        entries: ROCKNMS10_SUB_ROT,
    },
    RomRegionDesc {
        name: "sub_tiles_fg",
        total_size: 0x080000,
        fill_byte: 0,
        entries: ROCKNMS10_SUB_FG,
    },
    RomRegionDesc { name: "ymz", total_size: 0x6400000, fill_byte: 0xFF, entries: ROCKNMS_YMZ },
];

/// All 17 static ROM set manifests in the Jaleco Tetris Plus 2 board family.
pub static ROM_SETS: &[RomSetDesc] = &[
    RomSetDesc {
        shortname: "tetrisp2",
        parent: None,
        bios: None,
        description: "Tetris Plus 2 (World, V2.8)",
        year: "1997",
        manufacturer: "Jaleco / The Tetris Company",
        driver_id: DRIVER_ID,
        screen: SCREEN_TETRISP2,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: TETRISP2_REGIONS,
    },
    RomSetDesc {
        shortname: "tetrisp2a",
        parent: Some("tetrisp2"),
        bios: None,
        description: "Tetris Plus 2 (World, V2.7)",
        year: "1997",
        manufacturer: "Jaleco / The Tetris Company",
        driver_id: DRIVER_ID,
        screen: SCREEN_TETRISP2,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: TETRISP2A_REGIONS,
    },
    RomSetDesc {
        shortname: "tetrisp2j",
        parent: Some("tetrisp2"),
        bios: None,
        description: "Tetris Plus 2 (Japan, V2.2)",
        year: "1997",
        manufacturer: "Jaleco / The Tetris Company",
        driver_id: DRIVER_ID,
        screen: SCREEN_TETRISP2,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: TETRISP2J_REGIONS,
    },
    RomSetDesc {
        shortname: "tetrisp2ja",
        parent: Some("tetrisp2"),
        bios: None,
        description: "Tetris Plus 2 (Japan, V2.1)",
        year: "1997",
        manufacturer: "Jaleco / The Tetris Company",
        driver_id: DRIVER_ID,
        screen: SCREEN_TETRISP2,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: TETRISP2JA_REGIONS,
    },
    RomSetDesc {
        shortname: "nndmseal",
        parent: None,
        bios: None,
        description: "Nandemo Seal Iinkai (ver 1.3)",
        year: "1997",
        manufacturer: "I'Max / Jaleco",
        driver_id: DRIVER_ID,
        screen: SCREEN_NNDMSEAL,
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: NNDMSEAL_REGIONS,
    },
    RomSetDesc {
        shortname: "nndmseal11",
        parent: Some("nndmseal"),
        bios: None,
        description: "Nandemo Seal Iinkai (ver 1.1)",
        year: "1997",
        manufacturer: "I'Max / Jaleco",
        driver_id: DRIVER_ID,
        screen: SCREEN_NNDMSEAL,
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: NNDMSEAL11_REGIONS,
    },
    RomSetDesc {
        shortname: "nndmseala",
        parent: Some("nndmseal"),
        bios: None,
        description: "Nandemo Seal Iinkai (Astro Boy ver. 1.0?)",
        year: "1997",
        manufacturer: "I'Max / Jaleco",
        driver_id: DRIVER_ID,
        screen: SCREEN_NNDMSEAL,
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: NNDMSEALA_REGIONS,
    },
    RomSetDesc {
        shortname: "nndmsealb",
        parent: Some("nndmseal"),
        bios: None,
        description: "Nandemo Seal Iinkai (Astro Boy ver. 1.1)",
        year: "1997",
        manufacturer: "I'Max / Jaleco",
        driver_id: DRIVER_ID,
        screen: SCREEN_NNDMSEAL,
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: NNDMSEALB_REGIONS,
    },
    RomSetDesc {
        shortname: "nndmsealc",
        parent: Some("nndmseal"),
        bios: None,
        description: "Nandemo Seal Iinkai (alternate ver 1.0)",
        year: "1997",
        manufacturer: "I'Max / Jaleco",
        driver_id: DRIVER_ID,
        screen: SCREEN_NNDMSEAL,
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: NNDMSEALC_REGIONS,
    },
    RomSetDesc {
        shortname: "nndmseald",
        parent: Some("nndmseal"),
        bios: None,
        description: "Nandemo Seal Iinkai (Jungle Taitei ver 1.1)",
        year: "1997",
        manufacturer: "I'Max / Jaleco",
        driver_id: DRIVER_ID,
        screen: SCREEN_NNDMSEAL,
        players: 1,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: NNDMSEALD_REGIONS,
    },
    RomSetDesc {
        shortname: "rockn",
        parent: None,
        bios: None,
        description: "Rock'n Tread (Japan)",
        year: "1999",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID,
        screen: SCREEN_ROCKN,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: ROCKN_REGIONS,
    },
    RomSetDesc {
        shortname: "rockna",
        parent: Some("rockn"),
        bios: None,
        description: "Rock'n Tread (Japan, alternate)",
        year: "1999",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID,
        screen: SCREEN_ROCKN,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: ROCKNA_REGIONS,
    },
    RomSetDesc {
        shortname: "rockn2",
        parent: None,
        bios: None,
        description: "Rock'n Tread 2 (Japan)",
        year: "1999",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID,
        screen: SCREEN_ROCKN,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: ROCKN2_REGIONS,
    },
    RomSetDesc {
        shortname: "rockn3",
        parent: None,
        bios: None,
        description: "Rock'n 3 (Japan)",
        year: "1999",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID,
        screen: SCREEN_ROCKN,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: ROCKN3_REGIONS,
    },
    RomSetDesc {
        shortname: "rockn4",
        parent: None,
        bios: None,
        description: "Rock'n 4 (Japan, prototype)",
        year: "2000",
        manufacturer: "Jaleco / PCCWJ",
        driver_id: DRIVER_ID,
        screen: SCREEN_ROCKN,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: ROCKN4_REGIONS,
    },
    RomSetDesc {
        shortname: "rocknms",
        parent: None,
        bios: None,
        description: "Rock'n MegaSession (Japan)",
        year: "1999",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID,
        screen: SCREEN_ROCKNMS,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: ROCKNMS_REGIONS,
    },
    RomSetDesc {
        shortname: "rocknms10",
        parent: Some("rocknms"),
        bios: None,
        description: "Rock'n MegaSession (Japan, ver 1.0)",
        year: "1999",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID,
        screen: SCREEN_ROCKNMS,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: ROCKNMS10_REGIONS,
    },
];
