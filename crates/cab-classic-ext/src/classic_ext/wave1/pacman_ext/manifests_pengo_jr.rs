//! Static ROM set manifests for Sega Pengo (`pengo`, 10 sets) and Bally/Midway Jr. Pac-Man
//! (`jrpacman`, 2 sets), extracted from audited MAME `mame0289` (`pengo.cpp`, `jrpacman.cpp`,
//! `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::common::{RegionPlan, RomOp};

static JRPACMAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jr.pac-man_8d_11-9-83.8d",
        size: 0x2000,
        crc32: 0xE3FA972E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jr.pac-man_8e_11-9-83.8e",
        size: 0x2000,
        crc32: 0xEC889E94,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jr.pac-man_8h_11-9-83.8h",
        size: 0x2000,
        crc32: 0x35F1FC6E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jr.pac-man_8j_11-9-83.8j",
        size: 0x2000,
        crc32: 0x9737099E,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jr.pac-man_8k_11-9-83.8k",
        size: 0x2000,
        crc32: 0x5252DD97,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static JRPACMAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jr.pac-man_2c_11-9-83.2c",
        size: 0x2000,
        crc32: 0x0527FF9B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jr.pac-man_2e_11-9-83.2e",
        size: 0x2000,
        crc32: 0x73477193,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static JRPACMAN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a290-27axv-bxhd.9e",
        size: 0x100,
        crc32: 0x029D35C4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a290-27axv-cxhd.9f",
        size: 0x100,
        crc32: 0xEEE34A79,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a290-27axv-axhd.9p",
        size: 0x100,
        crc32: 0x9F6EA9D8,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static JRPACMAN_PLAN_PROMS_OPS: &[RomOp] = &[
    RomOp::NibLow { src_region: "raw_proms", src_off: 0x0, dst_off: 0x0, len: 0x100 },
    RomOp::NibHigh { src_region: "raw_proms", src_off: 0x100, dst_off: 0x0, len: 0x100 },
    RomOp::Copy { src_region: "raw_proms", src_off: 0x200, dst_off: 0x20, len: 0x100 },
];
static JRPACMAN_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a290-27axv-dxhd.7p",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a290-27axv-exhd.5s",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static JRPACMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JRPACMAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: JRPACMAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: JRPACMAN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: JRPACMAN_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `jrpacman`.
pub static JRPACMAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "jrpacman",
    parent: None,
    bios: None,
    description: "Jr. Pac-Man (11/9/83)",
    year: "1983",
    manufacturer: "Bally Midway",
    driver_id: "jrpacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: JRPACMAN_REGIONS,
};

static JRPACMANF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "fast_jr.8d",
        size: 0x2000,
        crc32: 0x461E8B57,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jr.pac-man_8e_11-9-83.8e",
        size: 0x2000,
        crc32: 0xEC889E94,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jr.pac-man_8h_11-9-83.8h",
        size: 0x2000,
        crc32: 0x35F1FC6E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jr.pac-man_8j_11-9-83.8j",
        size: 0x2000,
        crc32: 0x9737099E,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jr.pac-man_8k_11-9-83.8k",
        size: 0x2000,
        crc32: 0x5252DD97,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static JRPACMANF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jr.pac-man_2c_11-9-83.2c",
        size: 0x2000,
        crc32: 0x0527FF9B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jr.pac-man_2e_11-9-83.2e",
        size: 0x2000,
        crc32: 0x73477193,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static JRPACMANF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a290-27axv-bxhd.9e",
        size: 0x100,
        crc32: 0x029D35C4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a290-27axv-cxhd.9f",
        size: 0x100,
        crc32: 0xEEE34A79,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a290-27axv-axhd.9p",
        size: 0x100,
        crc32: 0x9F6EA9D8,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static JRPACMANF_PLAN_PROMS_OPS: &[RomOp] = &[
    RomOp::NibLow { src_region: "raw_proms", src_off: 0x0, dst_off: 0x0, len: 0x100 },
    RomOp::NibHigh { src_region: "raw_proms", src_off: 0x100, dst_off: 0x0, len: 0x100 },
    RomOp::Copy { src_region: "raw_proms", src_off: 0x200, dst_off: 0x20, len: 0x100 },
];
static JRPACMANF_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "a290-27axv-dxhd.7p",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a290-27axv-exhd.5s",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static JRPACMANF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JRPACMANF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: JRPACMANF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: JRPACMANF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: JRPACMANF_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `jrpacmanf`.
pub static JRPACMANF_DESC: RomSetDesc = RomSetDesc {
    shortname: "jrpacmanf",
    parent: Some("jrpacman"),
    bios: None,
    description: "Jr. Pac-Man (speedup hack)",
    year: "1983",
    manufacturer: "hack",
    driver_id: "jrpacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: JRPACMANF_REGIONS,
};

static JRPACMBL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jrpacpe-05.ic8",
        size: 0x1000,
        crc32: 0x98049DF4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jrpacpe-01.ic7",
        size: 0x1000,
        crc32: 0xB7A5CEF8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jrpacpe-06.ic6",
        size: 0x1000,
        crc32: 0xECF39785,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jrpacpe-02.ic5",
        size: 0x1000,
        crc32: 0xC090145C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jrpacpe-07.ic4",
        size: 0x1000,
        crc32: 0x659B9956,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jrpacpe-03.ic3",
        size: 0x1000,
        crc32: 0x0EBCFAC9,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jrpacpe-08.ic2",
        size: 0x1000,
        crc32: 0x0624FFD6,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jrpacpe-04.ic1",
        size: 0x1000,
        crc32: 0xD3A8448C,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];
static JRPACMBL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jrpacpe-09.ic92",
        size: 0x2000,
        crc32: 0x2128D9B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jrpacpe-10.ic105",
        size: 0x2000,
        crc32: 0x73477193,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static JRPACMBL_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jrprom.9e",
        size: 0x100,
        crc32: 0x029D35C4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jrprom.9f",
        size: 0x100,
        crc32: 0xEEE34A79,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jrprom.9p",
        size: 0x100,
        crc32: 0x9F6EA9D8,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static JRPACMBL_PLAN_PROMS_OPS: &[RomOp] = &[
    RomOp::NibLow { src_region: "raw_proms", src_off: 0x0, dst_off: 0x0, len: 0x100 },
    RomOp::NibHigh { src_region: "raw_proms", src_off: 0x100, dst_off: 0x0, len: 0x100 },
    RomOp::Copy { src_region: "raw_proms", src_off: 0x200, dst_off: 0x20, len: 0x100 },
];
static JRPACMBL_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "jrprom.7p",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jrprom.5s",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static JRPACMBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JRPACMBL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: JRPACMBL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: JRPACMBL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: JRPACMBL_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `jrpacmbl`.
pub static JRPACMBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "jrpacmbl",
    parent: Some("jrpacman"),
    bios: None,
    description: "Jr. Pac-Man (Pengo hardware, bootleg)",
    year: "1983",
    manufacturer: "bootleg",
    driver_id: "pengo",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: JRPACMBL_REGIONS,
};

static PENGO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-5128.ic8",
        size: 0x1000,
        crc32: 0x3DFEB20E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5129.ic7",
        size: 0x1000,
        crc32: 0x1DB341BD,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5130.ic15",
        size: 0x1000,
        crc32: 0x7C2842D5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5131a.ic14",
        size: 0x1000,
        crc32: 0x6E3C1F2F,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5132.ic21",
        size: 0x1000,
        crc32: 0x95F354FF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5133.ic20",
        size: 0x1000,
        crc32: 0x0FDB04B8,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5134.ic32",
        size: 0x1000,
        crc32: 0xE5920728,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5135a.ic31",
        size: 0x1000,
        crc32: 0x13DE47ED,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];
static PENGO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1640.ic92",
        size: 0x2000,
        crc32: 0xD7EEC6CD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1695.ic105",
        size: 0x2000,
        crc32: 0x5BFD26E9,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static PENGO_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x3000, len: 0x1000 },
];
static PENGO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.ic78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1634.ic88",
        size: 0x400,
        crc32: 0x766B139B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PENGO_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1635.ic51",
        size: 0x100,
        crc32: 0xC29DEA27,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1636.ic70",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PENGO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PENGO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PENGO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENGO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGO_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pengo`.
pub static PENGO_DESC: RomSetDesc = RomSetDesc {
    shortname: "pengo",
    parent: None,
    bios: None,
    description: "Pengo (World, not encrypted, rev A)",
    year: "1982",
    manufacturer: "Sega",
    driver_id: "pengo",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PENGO_REGIONS,
};

static PENGOA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ic8.2", size: 0x1000, crc32: 0xE4924B7B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic7.2",
        size: 0x1000,
        crc32: 0x72E7775D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic15.2",
        size: 0x1000,
        crc32: 0x7410EF1E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic14.2",
        size: 0x1000,
        crc32: 0x55B3F379,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1693b.ic21",
        size: 0x1000,
        crc32: 0xB72084EC,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic20.2",
        size: 0x1000,
        crc32: 0x770570CF,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5118b.ic32",
        size: 0x1000,
        crc32: 0xAF7B12C4,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic31.2",
        size: 0x1000,
        crc32: 0x669555C1,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];
static PENGOA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1640.ic92",
        size: 0x2000,
        crc32: 0xD7EEC6CD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1695.ic105",
        size: 0x2000,
        crc32: 0x5BFD26E9,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static PENGOA_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x3000, len: 0x1000 },
];
static PENGOA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.ic78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1634.ic88",
        size: 0x400,
        crc32: 0x766B139B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PENGOA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1635.ic51",
        size: 0x100,
        crc32: 0xC29DEA27,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1636.ic70",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PENGOA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PENGOA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PENGOA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENGOA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGOA_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pengoa`.
pub static PENGOA_DESC: RomSetDesc = RomSetDesc {
    shortname: "pengoa",
    parent: Some("pengo"),
    bios: None,
    description: "Pengo (World, 315-5010 type, set 1)",
    year: "1982",
    manufacturer: "Sega",
    driver_id: "pengo",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PENGOA_REGIONS,
};

static PENGOB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "0_oct6-82.ic8",
        size: 0x1000,
        crc32: 0x43E45441,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1_oct11-82.ic7",
        size: 0x1000,
        crc32: 0x30A52A90,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2_oct11-82.ic15",
        size: 0x1000,
        crc32: 0x09783CC2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3_oct6-82.ic14",
        size: 0x1000,
        crc32: 0x452C80C9,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4_oct6-82.ic21",
        size: 0x1000,
        crc32: 0xB72084EC,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5_oct11-82.ic20",
        size: 0x1000,
        crc32: 0x770570CF,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6_oct11-82.ic32",
        size: 0x1000,
        crc32: 0xAF7B12C4,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7_oct11-82.ic31",
        size: 0x1000,
        crc32: 0x1350CA0E,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];
static PENGOB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1640.ic92",
        size: 0x2000,
        crc32: 0xD7EEC6CD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1695.ic105",
        size: 0x2000,
        crc32: 0x5BFD26E9,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static PENGOB_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x3000, len: 0x1000 },
];
static PENGOB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.ic78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1634.ic88",
        size: 0x400,
        crc32: 0x766B139B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PENGOB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1635.ic51",
        size: 0x100,
        crc32: 0xC29DEA27,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1636.ic70",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PENGOB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PENGOB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PENGOB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENGOB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGOB_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pengob`.
pub static PENGOB_DESC: RomSetDesc = RomSetDesc {
    shortname: "pengob",
    parent: Some("pengo"),
    bios: None,
    description: "Pengo (World, 315-5010 type, set 2)",
    year: "1982",
    manufacturer: "Sega",
    driver_id: "pengo",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PENGOB_REGIONS,
};

static PENGOC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1738.ic8",
        size: 0x1000,
        crc32: 0x68BA25EA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1739.ic7",
        size: 0x1000,
        crc32: 0x41E7B5B3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1740.ic15",
        size: 0x1000,
        crc32: 0x27F05F59,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1741.ic14",
        size: 0x1000,
        crc32: 0x27D93EC1,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1742.ic21",
        size: 0x1000,
        crc32: 0xB72084EC,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1743.ic20",
        size: 0x1000,
        crc32: 0x770570CF,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1744.ic32",
        size: 0x1000,
        crc32: 0xAF7B12C4,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1745.ic31",
        size: 0x1000,
        crc32: 0x507E18B9,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];
static PENGOC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1640.ic92",
        size: 0x2000,
        crc32: 0xD7EEC6CD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1695.ic105",
        size: 0x2000,
        crc32: 0x5BFD26E9,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static PENGOC_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x3000, len: 0x1000 },
];
static PENGOC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.ic78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1634.ic88",
        size: 0x400,
        crc32: 0x766B139B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PENGOC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1635.ic51",
        size: 0x100,
        crc32: 0xC29DEA27,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1636.ic70",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PENGOC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PENGOC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PENGOC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENGOC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGOC_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pengoc`.
pub static PENGOC_DESC: RomSetDesc = RomSetDesc {
    shortname: "pengoc",
    parent: Some("pengo"),
    bios: None,
    description: "Pengo (World, 315-5010 type, set 3)",
    year: "1982",
    manufacturer: "Sega",
    driver_id: "pengo",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PENGOC_REGIONS,
};

static PENGOJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-5120.ic8",
        size: 0x1000,
        crc32: 0xF01AFB60,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5121.ic7",
        size: 0x1000,
        crc32: 0x2EB38353,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5122.ic15",
        size: 0x1000,
        crc32: 0xC33400D7,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5123.ic14",
        size: 0x1000,
        crc32: 0x6A85C6A2,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5124.ic21",
        size: 0x1000,
        crc32: 0x95F354FF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5125.ic20",
        size: 0x1000,
        crc32: 0x1A42310F,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5126.ic32",
        size: 0x1000,
        crc32: 0xE5920728,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5127.ic31",
        size: 0x1000,
        crc32: 0xA7D3D1D6,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];
static PENGOJ_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1640.ic92",
        size: 0x2000,
        crc32: 0xD7EEC6CD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1695.ic105",
        size: 0x2000,
        crc32: 0x5BFD26E9,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static PENGOJ_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x3000, len: 0x1000 },
];
static PENGOJ_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.ic78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1634.ic88",
        size: 0x400,
        crc32: 0x766B139B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PENGOJ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1635.ic51",
        size: 0x100,
        crc32: 0xC29DEA27,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1636.ic70",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PENGOJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PENGOJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PENGOJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENGOJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGOJ_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pengoj`.
pub static PENGOJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "pengoj",
    parent: Some("pengo"),
    bios: None,
    description: "Pengo (Japan, not encrypted)",
    year: "1982",
    manufacturer: "Sega",
    driver_id: "pengo",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PENGOJ_REGIONS,
};

static PENGOJA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1689c.ic8",
        size: 0x1000,
        crc32: 0xF37066A8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1690b.ic7",
        size: 0x1000,
        crc32: 0xBAF48143,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1691b.ic15",
        size: 0x1000,
        crc32: 0xADF0EBA0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1692b.ic14",
        size: 0x1000,
        crc32: 0xA086D60F,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1693b.ic21",
        size: 0x1000,
        crc32: 0xB72084EC,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1694b.ic20",
        size: 0x1000,
        crc32: 0x94194A89,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5118b.ic32",
        size: 0x1000,
        crc32: 0xAF7B12C4,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5119c.ic31",
        size: 0x1000,
        crc32: 0x933950FE,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];
static PENGOJA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1640.ic92",
        size: 0x2000,
        crc32: 0xD7EEC6CD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1695.ic105",
        size: 0x2000,
        crc32: 0x5BFD26E9,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static PENGOJA_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x3000, len: 0x1000 },
];
static PENGOJA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.ic78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1634.ic88",
        size: 0x400,
        crc32: 0x766B139B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PENGOJA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1635.ic51",
        size: 0x100,
        crc32: 0xC29DEA27,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1636.ic70",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PENGOJA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PENGOJA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PENGOJA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENGOJA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGOJA_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pengoja`.
pub static PENGOJA_DESC: RomSetDesc = RomSetDesc {
    shortname: "pengoja",
    parent: Some("pengo"),
    bios: None,
    description: "Pengo (Japan, 315-5010 type, rev C)",
    year: "1982",
    manufacturer: "Sega",
    driver_id: "pengo",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PENGOJA_REGIONS,
};

static PENGOJB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1701a.ic8",
        size: 0x1000,
        crc32: 0x6AD6B227,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1702.ic7",
        size: 0x1000,
        crc32: 0xCEA1E8D1,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1703.ic15",
        size: 0x1000,
        crc32: 0xBC1CD590,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1704.ic14",
        size: 0x1000,
        crc32: 0x160F3836,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1705.ic21",
        size: 0x1000,
        crc32: 0x7824E3EF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1706.ic20",
        size: 0x1000,
        crc32: 0x377B9663,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1707.ic32",
        size: 0x1000,
        crc32: 0xBFDE44C1,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1708a.ic31",
        size: 0x1000,
        crc32: 0x64E8C30D,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];
static PENGOJB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1640.ic92",
        size: 0x2000,
        crc32: 0xD7EEC6CD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1695.ic105",
        size: 0x2000,
        crc32: 0x5BFD26E9,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static PENGOJB_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x3000, len: 0x1000 },
];
static PENGOJB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.ic78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1634.ic88",
        size: 0x400,
        crc32: 0x766B139B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PENGOJB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1635.ic51",
        size: 0x100,
        crc32: 0xC29DEA27,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1636.ic70",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PENGOJB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PENGOJB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PENGOJB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENGOJB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGOJB_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pengojb`.
pub static PENGOJB_DESC: RomSetDesc = RomSetDesc {
    shortname: "pengojb",
    parent: Some("pengo"),
    bios: None,
    description: "Pengo (Japan, 315-5007 type, rev A)",
    year: "1982",
    manufacturer: "Sega",
    driver_id: "pengo",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PENGOJB_REGIONS,
};

static PENGOJBL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1", size: 0x2000, crc32: 0xE04064DB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2", size: 0x2000, crc32: 0x75752424, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "3", size: 0x2000, crc32: 0x9269931D, offset: 0x4000, flags: RomFlags::NONE },
    RomEntry { name: "4", size: 0x2000, crc32: 0x10E36E9E, offset: 0x6000, flags: RomFlags::NONE },
];
static PENGOJBL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5", size: 0x2000, crc32: 0x1232437B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "6", size: 0x2000, crc32: 0x5BFD26E9, offset: 0x2000, flags: RomFlags::NONE },
];
static PENGOJBL_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x3000, len: 0x1000 },
];
static PENGOJBL_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.ic78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1634.ic88",
        size: 0x400,
        crc32: 0x766B139B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PENGOJBL_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1635.ic51",
        size: 0x100,
        crc32: 0xC29DEA27,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1636.ic70",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PENGOJBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PENGOJBL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PENGOJBL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENGOJBL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGOJBL_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pengojbl`.
pub static PENGOJBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "pengojbl",
    parent: Some("pengo"),
    bios: None,
    description: "Pengo (Japan, bootleg)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "pengo",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PENGOJBL_REGIONS,
};

static PENTA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "008_pn01.bin",
        size: 0x1000,
        crc32: 0x22F328DF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "007_pn05.bin",
        size: 0x1000,
        crc32: 0x15BBC7D3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "015_pn02.bin",
        size: 0x1000,
        crc32: 0xDE82B74A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "014_pn06.bin",
        size: 0x1000,
        crc32: 0x160F3836,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "021_pn03.bin",
        size: 0x1000,
        crc32: 0x7824E3EF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "020_pn07.bin",
        size: 0x1000,
        crc32: 0x377B9663,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "032_pn04.bin",
        size: 0x1000,
        crc32: 0xBFDE44C1,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "031_pn08.bin",
        size: 0x1000,
        crc32: 0x64E8C30D,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];
static PENTA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "092_pn09.bin",
        size: 0x2000,
        crc32: 0x6AFEBA9D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "105_pn10.bin",
        size: 0x2000,
        crc32: 0x5BFD26E9,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static PENTA_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x3000, len: 0x1000 },
];
static PENTA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.ic78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1634.ic88",
        size: 0x400,
        crc32: 0x766B139B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PENTA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1635.ic51",
        size: 0x100,
        crc32: 0xC29DEA27,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1636.ic70",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PENTA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PENTA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PENTA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENTA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENTA_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `penta`.
pub static PENTA_DESC: RomSetDesc = RomSetDesc {
    shortname: "penta",
    parent: Some("pengo"),
    bios: None,
    description: "Penta (bootleg)",
    year: "1982",
    manufacturer: "bootleg (Grinbee Shouji)",
    driver_id: "pengo",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PENTA_REGIONS,
};

/// Static ROM region reassembly plans for special MAME directives.
pub static PENGO_JR_PLANS: &[RegionPlan] = &[
    RegionPlan {
        shortname: "jrpacman",
        region: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        ops: JRPACMAN_PLAN_PROMS_OPS,
    },
    RegionPlan {
        shortname: "jrpacmanf",
        region: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        ops: JRPACMANF_PLAN_PROMS_OPS,
    },
    RegionPlan {
        shortname: "jrpacmbl",
        region: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        ops: JRPACMBL_PLAN_PROMS_OPS,
    },
    RegionPlan {
        shortname: "pengo",
        region: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        ops: PENGO_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "pengoa",
        region: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        ops: PENGOA_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "pengob",
        region: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        ops: PENGOB_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "pengoc",
        region: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        ops: PENGOC_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "pengoj",
        region: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        ops: PENGOJ_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "pengoja",
        region: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        ops: PENGOJA_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "pengojb",
        region: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        ops: PENGOJB_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "pengojbl",
        region: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        ops: PENGOJBL_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "penta",
        region: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        ops: PENTA_PLAN_GFX1_OPS,
    },
];

/// All static ROM set descriptors in this manifest module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &JRPACMAN_DESC,
    &JRPACMANF_DESC,
    &JRPACMBL_DESC,
    &PENGO_DESC,
    &PENGOA_DESC,
    &PENGOB_DESC,
    &PENGOC_DESC,
    &PENGOJ_DESC,
    &PENGOJA_DESC,
    &PENGOJB_DESC,
    &PENGOJBL_DESC,
    &PENTA_DESC,
];
