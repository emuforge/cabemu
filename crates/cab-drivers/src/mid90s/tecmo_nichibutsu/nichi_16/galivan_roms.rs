//! Static ROM set manifests for the Nichibutsu Cosmo Police Galivan / UFO Robo Dangar /
//! Ninja Emaki (`galivan`) board family.
//!
//! Includes all 3 parent sets (`galivan`, `dangar`, `ninjemak`) and 11 clones
//! (`galivan2`, `galivan3`, `dangara`, `dangarj`, `dangarb`, `dangarbt`,
//! `ninjemat`, `youma`, `youma2`, `youmab`, `youmab2`) from audited MAME `mame0289`
//! (`galivan.cpp`, BSD-3-Clause).
#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::common::rom;
use super::galivan::DRIVER_ID;

const GALIVAN_SCREEN: ScreenSpec = ScreenSpec {
    width: 256,
    height: 224,
    refresh_hz: 6_000_000.0 / (384.0 * 263.0),
    orientation: Orientation::Rotate270,
};

// ---------------------------------------------------------------------------
// Cosmo Police Galivan (`galivan`, `galivan2`, `galivan3`)
// ---------------------------------------------------------------------------

static GALIVAN_MAIN: &[RomEntry] = &[
    rom("1.1b", 0x00000, 0x8000, 0x1E66_B3F8),
    rom("2.3b", 0x08000, 0x4000, 0xA459_64F1),
    rom("gv3.4b", 0x10000, 0x4000, 0x82F0_C5E6),
];

static GALIVAN2_MAIN: &[RomEntry] = &[
    rom("gv1.1b", 0x00000, 0x8000, 0x5E48_0BFC),
    rom("gv2.3b", 0x08000, 0x4000, 0x0D1B_3538),
    rom("gv3.4b", 0x10000, 0x4000, 0x82F0_C5E6),
];

static GALIVAN3_MAIN: &[RomEntry] = &[
    rom("e-1.1b", 0x00000, 0x8000, 0xD8CC_72B8),
    rom("e-2.3b", 0x08000, 0x4000, 0x9E5B_3157),
    rom("gv3.4b", 0x10000, 0x4000, 0x82F0_C5E6),
];

static GALIVAN_AUDIO: &[RomEntry] =
    &[rom("gv11.14b", 0x00000, 0x4000, 0x05F1_A0E3), rom("gv12.15b", 0x04000, 0x8000, 0x5B7A_0D6D)];

static GALIVAN_CHARS: &[RomEntry] = &[rom("gv4.13d", 0x00000, 0x4000, 0x1624_90B4)];

static GALIVAN_TILES: &[RomEntry] = &[
    rom("gv7.14f", 0x00000, 0x8000, 0xEAA1_A0DB),
    rom("gv8.15f", 0x08000, 0x8000, 0xF174_A41E),
    rom("gv9.17f", 0x10000, 0x8000, 0xEDC6_0F5D),
    rom("gv10.19f", 0x18000, 0x8000, 0x41F2_7FCA),
];

static GALIVAN_SPRITES: &[RomEntry] =
    &[rom("gv14.4f", 0x00000, 0x8000, 0x03E2_229F), rom("gv13.1f", 0x08000, 0x8000, 0xBCA9_E66B)];

static GALIVAN_BGTILES: &[RomEntry] =
    &[rom("gv6.19d", 0x00000, 0x4000, 0xDA38_168B), rom("gv5.17d", 0x04000, 0x4000, 0x2249_2D2A)];

static GALIVAN_PROMS: &[RomEntry] = &[
    rom("mb7114e.9f", 0x00000, 0x0100, 0xDE78_2B3E),
    rom("mb7114e.10f", 0x00100, 0x0100, 0x0AE2_A857),
    rom("mb7114e.11f", 0x00200, 0x0100, 0x7BA8_B9D1),
    rom("mb7114e.2d", 0x00300, 0x0100, 0x7546_6109),
];

static GALIVAN_SPRPAL: &[RomEntry] = &[rom("mb7114e.7f", 0x00000, 0x0100, 0x0653_8736)];

static GALIVAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x14000, fill_byte: 0, entries: GALIVAN_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: GALIVAN_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0, entries: GALIVAN_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: GALIVAN_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: GALIVAN_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: GALIVAN_BGTILES },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: GALIVAN_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: GALIVAN_SPRPAL,
    },
];

static GALIVAN2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x14000, fill_byte: 0, entries: GALIVAN2_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: GALIVAN_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0, entries: GALIVAN_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: GALIVAN_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: GALIVAN_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: GALIVAN_BGTILES },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: GALIVAN_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: GALIVAN_SPRPAL,
    },
];

static GALIVAN3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x14000, fill_byte: 0, entries: GALIVAN3_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: GALIVAN_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0, entries: GALIVAN_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: GALIVAN_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: GALIVAN_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: GALIVAN_BGTILES },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: GALIVAN_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: GALIVAN_SPRPAL,
    },
];

// ---------------------------------------------------------------------------
// UFO Robo Dangar (`dangar`, `dangara`, `dangarj`, `dangarb`, `dangarbt`)
// ---------------------------------------------------------------------------

static DANGAR_MAIN: &[RomEntry] = &[
    rom("8.1b", 0x00000, 0x8000, 0xFE4A_3FD6),
    rom("9.3b", 0x08000, 0x4000, 0x809D_280F),
    rom("10.4b", 0x10000, 0x4000, 0x99A3_591B),
];

static DANGARA_MAIN: &[RomEntry] = &[
    rom("8.1b", 0x00000, 0x8000, 0xE526_38F2),
    rom("9.3b", 0x08000, 0x4000, 0x809D_280F),
    rom("10.4b", 0x10000, 0x4000, 0x99A3_591B),
];

static DANGARB_MAIN: &[RomEntry] = &[
    rom("16.1b", 0x00000, 0x8000, 0x743F_A2D4),
    rom("17.3b", 0x08000, 0x4000, 0x1CDC_60A5),
    rom("18.4b", 0x10000, 0x4000, 0xDB7F_6613),
];

static DANGARJ_MAIN: &[RomEntry] = &[
    rom("16.1b", 0x00000, 0x8000, 0x1E14_B0B4),
    rom("17.3b", 0x08000, 0x4000, 0x9BA9_2111),
    rom("18.4b", 0x10000, 0x4000, 0xDB7F_6613),
];

static DANGARBT_MAIN: &[RomEntry] = &[
    rom("8", 0x00000, 0x8000, 0x8136_FD10),
    rom("9", 0x08000, 0x4000, 0x3CE5_EC11),
    rom("dangar2.018", 0x10000, 0x4000, 0xDB7F_6613),
];

static DANGAR_AUDIO: &[RomEntry] =
    &[rom("13.b14", 0x00000, 0x4000, 0x3E04_1873), rom("14.b15", 0x04000, 0x8000, 0x488E_3463)];

static DANGAR_CHARS: &[RomEntry] = &[rom("5.13d", 0x00000, 0x4000, 0x40CB_378A)];
static DANGARB_CHARS: &[RomEntry] = &[rom("11.13d", 0x00000, 0x4000, 0xE804_FFE1)];

static DANGAR_TILES: &[RomEntry] = &[
    rom("1.14f", 0x00000, 0x8000, 0xD59E_D1F1),
    rom("2.15f", 0x08000, 0x8000, 0xDFDB_931C),
    rom("3.17f", 0x10000, 0x8000, 0x6954_E8C3),
    rom("4.19f", 0x18000, 0x8000, 0x4AF6_A8BF),
];

static DANGAR_SPRITES: &[RomEntry] =
    &[rom("12.f4", 0x00000, 0x8000, 0x5571_1884), rom("11.f1", 0x08000, 0x8000, 0x8CF1_1419)];

static DANGAR_BGTILES: &[RomEntry] =
    &[rom("7.19d", 0x00000, 0x4000, 0x6DBA_32CF), rom("6.17d", 0x04000, 0x4000, 0x6C89_9071)];

static DANGAR_PROMS: &[RomEntry] = &[
    rom("82s129.9f", 0x00000, 0x0100, 0xB29F_6A07),
    rom("82s129.10f", 0x00100, 0x0100, 0xC6DE_5ECB),
    rom("82s129.11f", 0x00200, 0x0100, 0xA5BB_D6DC),
    rom("82s129.2d", 0x00300, 0x0100, 0xA4AC_95A5),
];

static DANGAR_SPRPAL: &[RomEntry] = &[rom("82s129.7f", 0x00000, 0x0100, 0x29BC_6216)];
static DANGARJ_PROT: &[RomEntry] = &[rom("dg-3.ic7.2764", 0x0000, 0x2000, 0x84A5_6D26)];

static DANGAR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x14000, fill_byte: 0, entries: DANGAR_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: DANGAR_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0, entries: DANGAR_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: DANGAR_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: DANGAR_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: DANGAR_BGTILES },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: DANGAR_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: DANGAR_SPRPAL,
    },
];

static DANGARA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x14000, fill_byte: 0, entries: DANGARA_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: DANGAR_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0, entries: DANGAR_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: DANGAR_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: DANGAR_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: DANGAR_BGTILES },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: DANGAR_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: DANGAR_SPRPAL,
    },
];

static DANGARB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x14000, fill_byte: 0, entries: DANGARB_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: DANGAR_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0, entries: DANGARB_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: DANGAR_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: DANGAR_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: DANGAR_BGTILES },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: DANGAR_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: DANGAR_SPRPAL,
    },
];

static DANGARJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x14000, fill_byte: 0, entries: DANGARJ_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: DANGAR_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0, entries: DANGARB_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: DANGAR_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: DANGAR_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: DANGAR_BGTILES },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: DANGAR_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: DANGAR_SPRPAL,
    },
    RomRegionDesc { name: "prot_chip", total_size: 0x02000, fill_byte: 0, entries: DANGARJ_PROT },
];

static DANGARBT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x14000, fill_byte: 0, entries: DANGARBT_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: DANGAR_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0, entries: DANGARB_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: DANGAR_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: DANGAR_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: DANGAR_BGTILES },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: DANGAR_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: DANGAR_SPRPAL,
    },
];

// ---------------------------------------------------------------------------
// Ninja Emaki / Youma Ninpou Chou (`ninjemak`, `ninjemat`, `youma`, `youma2`, `youmab`, `youmab2`)
// ---------------------------------------------------------------------------

static NINJEMAK_MAIN: &[RomEntry] = &[
    rom("ninjemak.1", 0x00000, 0x8000, 0x12B0_A619),
    rom("ninjemak.2", 0x08000, 0x4000, 0xD5B5_05D1),
    rom("ninjemak.3", 0x10000, 0x8000, 0x68C9_2BF6),
];

static NINJEMAT_MAIN: &[RomEntry] = &[
    rom("10.e19", 0x00000, 0x8000, 0x804E_7E4C),
    rom("9.e17", 0x08000, 0x4000, 0x55D8_F1A1),
    rom("8.e16", 0x10000, 0x4000, 0x8C57_82DA),
];

static YOUMA_MAIN: &[RomEntry] = &[
    rom("ync-1.bin", 0x00000, 0x8000, 0x0552_ADAB),
    rom("ync-2.bin", 0x08000, 0x4000, 0xF961_E5E6),
    rom("ync-3.bin", 0x10000, 0x8000, 0x9AD5_0A5E),
];

static YOUMA2_MAIN: &[RomEntry] = &[
    rom("1.1d", 0x00000, 0x8000, 0x171D_BE99),
    rom("2.3d", 0x08000, 0x4000, 0xE502_D62A),
    rom("3.4d", 0x10000, 0x8000, 0xCB84_745C),
];

static YOUMAB_MAIN: &[RomEntry] = &[
    rom("electric1.3u", 0x00000, 0x8000, 0xCC4F_DB92),
    rom("electric3.3r", 0x10000, 0x8000, 0xC1BC_7387),
];

static YOUMAB2_MAIN: &[RomEntry] =
    &[rom("1.1d", 0x00000, 0x8000, 0x692A_E497), rom("3.4d", 0x10000, 0x8000, 0xEBF6_1AFC)];

static YOUMAB_EXTRA: &[RomEntry] = &[rom("electric2.3t", 0x00000, 0x8000, 0x99AE_E3BC)];
static YOUMAB2_EXTRA: &[RomEntry] = &[rom("2.2d", 0x00000, 0x8000, 0x99AE_E3BC)];

static NINJEMAK_AUDIO: &[RomEntry] = &[
    rom("ninjemak.12", 0x00000, 0x4000, 0x3D1C_D329),
    rom("ninjemak.13", 0x04000, 0x8000, 0xAC3A_0B81),
];

static NINJEMAT_AUDIO: &[RomEntry] =
    &[rom("16.e13", 0x00000, 0x4000, 0xDD7E_0BE2), rom("15.e15", 0x04000, 0x8000, 0x236C_9824)];

static NINJEMAK_CHARS: &[RomEntry] = &[rom("ninjemak.4", 0x00000, 0x8000, 0x8370_2C37)];
static NINJEMAT_CHARS: &[RomEntry] = &[rom("7.c7", 0x00000, 0x8000, 0xD13C_22DB)];
static YOUMA_CHARS: &[RomEntry] = &[rom("ync-4.bin", 0x00000, 0x8000, 0xA195_4F44)];
static YOUMA2_CHARS: &[RomEntry] = &[rom("4.7d", 0x00000, 0x8000, 0x40AE_FFD8)];

static NINJEMAK_TILES: &[RomEntry] = &[
    rom("ninjemak.8", 0x00000, 0x8000, 0x655F_0A58),
    rom("ninjemak.9", 0x08000, 0x8000, 0x934E_1703),
    rom("ninjemak.10", 0x10000, 0x8000, 0x955B_5C45),
    rom("ninjemak.11", 0x18000, 0x8000, 0xBBD2_E51C),
];

static NINJEMAT_TILES: &[RomEntry] = &[
    rom("4.a6", 0x00000, 0x8000, 0x655F_0A58),
    rom("3.a4", 0x08000, 0x8000, 0xB441_6F53),
    rom("2.a3", 0x10000, 0x8000, 0x955B_5C45),
    rom("1.a1", 0x18000, 0x8000, 0xBBD2_E51C),
];

static YOUMAB_TILES: &[RomEntry] = &[
    rom("electric8.1f", 0x00000, 0x8000, 0x655F_0A58),
    rom("electric9.1d", 0x08000, 0x8000, 0x77A9_64C1),
    rom("electric10.1b", 0x10000, 0x8000, 0x955B_5C45),
    rom("electric11.1a", 0x18000, 0x8000, 0xBBD2_E51C),
];

static NINJEMAK_SPRITES: &[RomEntry] = &[
    rom("ninjemak.16", 0x00000, 0x8000, 0x8DF9_3FED),
    rom("ninjemak.17", 0x08000, 0x8000, 0xA3EF_D0FC),
    rom("ninjemak.14", 0x10000, 0x8000, 0xBFF3_32D3),
    rom("ninjemak.15", 0x18000, 0x8000, 0x5643_0ED4),
];

static NINJEMAT_SPRITES: &[RomEntry] = &[
    rom("12.a4", 0x00000, 0x8000, 0x3CB4_1A2D),
    rom("11.a6", 0x08000, 0x8000, 0xE487_754C),
    rom("14.a1", 0x10000, 0x8000, 0xA354_129B),
    rom("13.a3", 0x18000, 0x8000, 0x7E52_ABD4),
];

static NINJEMAK_BGTILES: &[RomEntry] = &[
    rom("ninjemak.7", 0x00000, 0x4000, 0x80C2_0D36),
    rom("ninjemak.6", 0x04000, 0x4000, 0x1DA7_A651),
];

static NINJEMAT_BGTILES: &[RomEntry] =
    &[rom("5.c1", 0x00000, 0x4000, 0xE846_9D44), rom("6.c3", 0x04000, 0x4000, 0x163A_024E)];

static NINJEMAK_1414M4: &[RomEntry] = &[rom("ninjemak.5", 0x00000, 0x4000, 0x5F91_DD30)];
static YOUMA_1414M4: &[RomEntry] = &[rom("ync-5.bin", 0x00000, 0x4000, 0x993E_4AB2)];
static YOUMA2_1414M4: &[RomEntry] = &[rom("5.15d", 0x00000, 0x4000, 0x1B4F_64AA)];

static NINJEMAK_PROMS: &[RomEntry] = &[
    rom("ninjemak.pr1", 0x00000, 0x0100, 0x8A62_D4E4),
    rom("ninjemak.pr2", 0x00100, 0x0100, 0x2CCF_976F),
    rom("ninjemak.pr3", 0x00200, 0x0100, 0x16B2_A7A4),
    rom("yncp-2d.bin", 0x00300, 0x0100, 0x23BA_DE78),
];

static NINJEMAT_PROMS: &[RomEntry] = &[
    rom("7114.a9", 0x00000, 0x0100, 0x001A_762E),
    rom("7114.a10", 0x00100, 0x0100, 0x3055_6466),
    rom("7114.a11", 0x00200, 0x0100, 0x1FE3_D4FD),
    rom("7114.c2", 0x00300, 0x0100, 0x23BA_DE78),
];

static YOUMA_PROMS: &[RomEntry] = &[
    rom("yncp-6e.bin", 0x00000, 0x0100, 0xEA47_B91A),
    rom("yncp-7e.bin", 0x00100, 0x0100, 0xE94C_0FED),
    rom("yncp-8e.bin", 0x00200, 0x0100, 0xFFB4_B287),
    rom("yncp-2d.bin", 0x00300, 0x0100, 0x23BA_DE78),
];

static YOUMAB2_PROMS: &[RomEntry] = &[
    rom("pr.6e", 0x00000, 0x0100, 0xEA47_B91A),
    rom("pr.7e", 0x00100, 0x0100, 0x6D66_DA81),
    rom("pr.8e", 0x00200, 0x0100, 0xFFB4_B287),
    rom("pr.2e", 0x00300, 0x0100, 0x23BA_DE78),
];

static NINJEMAK_SPRPAL: &[RomEntry] = &[rom("yncp-7f.bin", 0x00000, 0x0100, 0x262D_0809)];
static NINJEMAT_SPRPAL: &[RomEntry] = &[rom("7114.a7", 0x00000, 0x0100, 0x6D17_BAB4)];

static NINJEMAK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0, entries: NINJEMAK_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: NINJEMAK_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x08000, fill_byte: 0, entries: NINJEMAK_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: NINJEMAK_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0, entries: NINJEMAK_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: NINJEMAK_BGTILES },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: NINJEMAK_1414M4 },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: NINJEMAK_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: NINJEMAK_SPRPAL,
    },
];

static NINJEMAT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0, entries: NINJEMAT_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: NINJEMAT_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x08000, fill_byte: 0, entries: NINJEMAT_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: NINJEMAT_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0, entries: NINJEMAT_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: NINJEMAT_BGTILES },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: NINJEMAT_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: NINJEMAT_SPRPAL,
    },
];

static YOUMA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0, entries: YOUMA_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: NINJEMAK_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x08000, fill_byte: 0, entries: YOUMA_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: NINJEMAK_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0, entries: NINJEMAK_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: NINJEMAK_BGTILES },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: YOUMA_1414M4 },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: YOUMA_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: NINJEMAK_SPRPAL,
    },
];

static YOUMA2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0, entries: YOUMA2_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: NINJEMAK_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x08000, fill_byte: 0, entries: YOUMA2_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: NINJEMAK_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0, entries: NINJEMAK_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: NINJEMAK_BGTILES },
    RomRegionDesc { name: "nb1414m4", total_size: 0x04000, fill_byte: 0, entries: YOUMA2_1414M4 },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: NINJEMAK_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: NINJEMAK_SPRPAL,
    },
];

static YOUMAB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0, entries: YOUMAB_MAIN },
    RomRegionDesc {
        name: "extra_banked_rom",
        total_size: 0x10000,
        fill_byte: 0,
        entries: YOUMAB_EXTRA,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: NINJEMAK_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x08000, fill_byte: 0, entries: YOUMA_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: YOUMAB_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0, entries: NINJEMAK_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: NINJEMAK_BGTILES },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: YOUMA_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: NINJEMAK_SPRPAL,
    },
];

static YOUMAB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0, entries: YOUMAB2_MAIN },
    RomRegionDesc {
        name: "extra_banked_rom",
        total_size: 0x10000,
        fill_byte: 0,
        entries: YOUMAB2_EXTRA,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: NINJEMAK_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x08000, fill_byte: 0, entries: YOUMA_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x20000, fill_byte: 0, entries: NINJEMAK_TILES },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0, entries: NINJEMAK_SPRITES },
    RomRegionDesc { name: "bgtiles", total_size: 0x08000, fill_byte: 0, entries: NINJEMAK_BGTILES },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0, entries: YOUMAB2_PROMS },
    RomRegionDesc {
        name: "sprpalbank_prom",
        total_size: 0x00100,
        fill_byte: 0,
        entries: NINJEMAK_SPRPAL,
    },
];

// ---------------------------------------------------------------------------
// Set descriptors (3 parents + 11 clones = 14 sets)
// ---------------------------------------------------------------------------

static GALIVAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "galivan",
    parent: None,
    bios: None,
    description: "Cosmo Police Galivan (12/26/1985)",
    year: "1985",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: GALIVAN_REGIONS,
};

static GALIVAN2_DESC: RomSetDesc = RomSetDesc {
    shortname: "galivan2",
    parent: Some("galivan"),
    bios: None,
    description: "Cosmo Police Galivan (12/16/1985)",
    year: "1985",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: GALIVAN2_REGIONS,
};

static GALIVAN3_DESC: RomSetDesc = RomSetDesc {
    shortname: "galivan3",
    parent: Some("galivan"),
    bios: None,
    description: "Cosmo Police Galivan (12/11/1985)",
    year: "1985",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: GALIVAN3_REGIONS,
};

static DANGAR_DESC: RomSetDesc = RomSetDesc {
    shortname: "dangar",
    parent: None,
    bios: None,
    description: "Ufo Robo Dangar (4/09/1987)",
    year: "1986",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DANGAR_REGIONS,
};

static DANGARA_DESC: RomSetDesc = RomSetDesc {
    shortname: "dangara",
    parent: Some("dangar"),
    bios: None,
    description: "Ufo Robo Dangar (12/1/1986)",
    year: "1986",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DANGARA_REGIONS,
};

static DANGARJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "dangarj",
    parent: Some("dangar"),
    bios: None,
    description: "Ufo Robo Dangar (9/26/1986, Japan)",
    year: "1986",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DANGARJ_REGIONS,
};

static DANGARB_DESC: RomSetDesc = RomSetDesc {
    shortname: "dangarb",
    parent: Some("dangar"),
    bios: None,
    description: "Ufo Robo Dangar (9/26/1986, bootleg set 1)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DANGARB_REGIONS,
};

static DANGARBT_DESC: RomSetDesc = RomSetDesc {
    shortname: "dangarbt",
    parent: Some("dangar"),
    bios: None,
    description: "Ufo Robo Dangar (9/26/1986, bootleg set 2)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DANGARBT_REGIONS,
};

static NINJEMAK_DESC: RomSetDesc = RomSetDesc {
    shortname: "ninjemak",
    parent: None,
    bios: None,
    description: "Ninja Emaki (US)",
    year: "1986",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: NINJEMAK_REGIONS,
};

static NINJEMAT_DESC: RomSetDesc = RomSetDesc {
    shortname: "ninjemat",
    parent: Some("ninjemak"),
    bios: None,
    description: "Ninja Emaki (Tecfri license)",
    year: "1986",
    manufacturer: "Nichibutsu (Tecfri license)",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: NINJEMAT_REGIONS,
};

static YOUMA_DESC: RomSetDesc = RomSetDesc {
    shortname: "youma",
    parent: Some("ninjemak"),
    bios: None,
    description: "Youma Ninpou Chou (Japan)",
    year: "1986",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: YOUMA_REGIONS,
};

static YOUMA2_DESC: RomSetDesc = RomSetDesc {
    shortname: "youma2",
    parent: Some("ninjemak"),
    bios: None,
    description: "Youma Ninpou Chou (Japan, alt)",
    year: "1986",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: YOUMA2_REGIONS,
};

static YOUMAB_DESC: RomSetDesc = RomSetDesc {
    shortname: "youmab",
    parent: Some("ninjemak"),
    bios: None,
    description: "Youma Ninpou Chou (Game Electronics bootleg, set 1)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: YOUMAB_REGIONS,
};

static YOUMAB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "youmab2",
    parent: Some("ninjemak"),
    bios: None,
    description: "Youma Ninpou Chou (Game Electronics bootleg, set 2)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: GALIVAN_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: YOUMAB2_REGIONS,
};

/// All static ROM set manifests for the `galivan` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &GALIVAN_DESC,
    &GALIVAN2_DESC,
    &GALIVAN3_DESC,
    &DANGAR_DESC,
    &DANGARA_DESC,
    &DANGARJ_DESC,
    &DANGARB_DESC,
    &DANGARBT_DESC,
    &NINJEMAK_DESC,
    &NINJEMAT_DESC,
    &YOUMA_DESC,
    &YOUMA2_DESC,
    &YOUMAB_DESC,
    &YOUMAB2_DESC,
];
