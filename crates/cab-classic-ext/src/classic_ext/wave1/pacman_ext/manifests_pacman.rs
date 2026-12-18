//! Static ROM set manifests for extended Pac-Man hardware (`pacman_ext`, 104 sets),
//! extracted from audited MAME `mame0289` (`pacman.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::common::{RegionPlan, RomOp};

static S_8BPM_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "8bpmp.bin",
    size: 0x4000,
    crc32: 0xB4F7EBA7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static S_8BPM_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2000, dst_off: 0x4000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3000, dst_off: 0x6000, len: 0x1000 },
];
static S_8BPM_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "8bpmc.bin",
    size: 0x4000,
    crc32: 0x1C894A6D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static S_8BPM_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x3000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x4000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x6000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x5000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x7000, len: 0x1000 },
];
static S_8BPM_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "8bpm.7f", size: 0x20, crc32: 0x4CF54241, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "8bpm.4a",
        size: 0x100,
        crc32: 0x618505A0,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static S_8BPM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: S_8BPM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: S_8BPM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: S_8BPM_REG_2_ENTRIES,
    },
];
/// ROM set descriptor for `8bpm`.
pub static S_8BPM_DESC: RomSetDesc = RomSetDesc {
    shortname: "8bpm",
    parent: Some("8ballact"),
    bios: None,
    description: "Eight Ball Action (Pac-Man conversion)",
    year: "1985",
    manufacturer: "Seatongrove UK, Ltd. (Magic Electronics USA license)",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: S_8BPM_REGIONS,
};

static ABSCAM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "as0.bin",
        size: 0x800,
        crc32: 0x0B102302,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as4.bin",
        size: 0x800,
        crc32: 0x3116A8EC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as1.bin",
        size: 0x800,
        crc32: 0xBC0281E0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as5.bin",
        size: 0x800,
        crc32: 0x428EE2E8,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as2.bin",
        size: 0x800,
        crc32: 0xE05D46AD,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as6.bin",
        size: 0x800,
        crc32: 0x3AE9A8CB,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as3.bin",
        size: 0x800,
        crc32: 0xB39EB940,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as7.bin",
        size: 0x800,
        crc32: 0x16CF1C67,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static ABSCAM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "as8.bin",
        size: 0x800,
        crc32: 0x61DAABE5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as10.bin",
        size: 0x800,
        crc32: 0x81D50C98,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as9.bin",
        size: 0x800,
        crc32: 0xA3BD1613,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as11.bin",
        size: 0x800,
        crc32: 0x9D802B68,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static ABSCAM_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "as4a.bin",
        size: 0x100,
        crc32: 0x1605B324,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static ABSCAM_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static ABSCAM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ABSCAM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ABSCAM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: ABSCAM_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: ABSCAM_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `abscam`.
pub static ABSCAM_DESC: RomSetDesc = RomSetDesc {
    shortname: "abscam",
    parent: Some("puckman"),
    bios: None,
    description: "Abscam",
    year: "1981",
    manufacturer: "GL (US Billiards license)",
    driver_id: "pacman_ext",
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
    regions: ABSCAM_REGIONS,
};

static ACITYA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "aca_u2.bin",
        size: 0x2000,
        crc32: 0x261C2FDC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "aca_u3.bin",
        size: 0x2000,
        crc32: 0x05FAB4CA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static ACITYA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "aca_5e.bin",
        size: 0x1000,
        crc32: 0x7F2DD2C9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "aca_5e.bin",
        size: 0x1000,
        crc32: 0x7F2DD2C9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static ACITYA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "aca_7f.bin",
        size: 0x20,
        crc32: 0x133BB744,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "aca_4a.bin",
        size: 0x100,
        crc32: 0x8E29208F,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static ACITYA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static ACITYA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ACITYA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ACITYA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: ACITYA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: ACITYA_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `acitya`.
pub static ACITYA_DESC: RomSetDesc = RomSetDesc {
    shortname: "acitya",
    parent: Some("bwcasino"),
    bios: None,
    description: "Atlantic City Action",
    year: "1983",
    manufacturer: "Epos Corporation",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: ACITYA_REGIONS,
};

static ALIBABA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6e", size: 0x1000, crc32: 0x38D701AA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "6f", size: 0x1000, crc32: 0x3D0E35F3, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "6h", size: 0x1000, crc32: 0x823BEE89, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "6k", size: 0x1000, crc32: 0x474D032F, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "6l", size: 0x1000, crc32: 0x5AB315C1, offset: 0x8000, flags: RomFlags::NONE },
    RomEntry { name: "6m", size: 0x800, crc32: 0x438D0357, offset: 0xA000, flags: RomFlags::NONE },
];
static ALIBABA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x800, crc32: 0x85BCB8F8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5h", size: 0x800, crc32: 0x38E50862, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x800, crc32: 0xB5715C86, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "5k", size: 0x800, crc32: 0x713086B3, offset: 0x1800, flags: RomFlags::NONE },
];
static ALIBABA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ab7.bin",
        size: 0x800,
        crc32: 0x52294EF5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab7.bin",
        size: 0x800,
        crc32: 0x52294EF5,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];
static ALIBABA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.e7",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.a4",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static ALIBABA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static ALIBABA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ALIBABA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ALIBABA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ALIBABA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: ALIBABA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: ALIBABA_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `alibaba`.
pub static ALIBABA_DESC: RomSetDesc = RomSetDesc {
    shortname: "alibaba",
    parent: None,
    bios: None,
    description: "Ali Baba and 40 Thieves",
    year: "1982",
    manufacturer: "Sega",
    driver_id: "pacman_ext",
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
    regions: ALIBABA_REGIONS,
};

static ALIBABAB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6e", size: 0x1000, crc32: 0x38D701AA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "6f", size: 0x1000, crc32: 0x3D0E35F3, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "6h", size: 0x1000, crc32: 0x823BEE89, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "6k", size: 0x1000, crc32: 0x474D032F, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry {
        name: "ab5.bin",
        size: 0x1000,
        crc32: 0xAE2F4AAC,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "6m", size: 0x800, crc32: 0x438D0357, offset: 0xA000, flags: RomFlags::NONE },
];
static ALIBABAB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x800, crc32: 0x85BCB8F8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5h", size: 0x800, crc32: 0x38E50862, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x800, crc32: 0xB5715C86, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "5k", size: 0x800, crc32: 0x713086B3, offset: 0x1800, flags: RomFlags::NONE },
];
static ALIBABAB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ab7.bin",
        size: 0x800,
        crc32: 0x52294EF5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab7.bin",
        size: 0x800,
        crc32: 0x52294EF5,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];
static ALIBABAB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.e7",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.a4",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static ALIBABAB_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static ALIBABAB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ALIBABAB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ALIBABAB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ALIBABAB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: ALIBABAB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: ALIBABAB_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `alibabab`.
pub static ALIBABAB_DESC: RomSetDesc = RomSetDesc {
    shortname: "alibabab",
    parent: Some("alibaba"),
    bios: None,
    description: "Mustafa and 40 Thieves (bootleg)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: ALIBABAB_REGIONS,
};

static BEASTFP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bf-u2.bin",
        size: 0x2000,
        crc32: 0x3AFC517B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf-u3.bin",
        size: 0x2000,
        crc32: 0x8DBD76D0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static BEASTFP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "beastf.5e",
        size: 0x1000,
        crc32: 0x5654DC34,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "beastf.5f",
        size: 0x1000,
        crc32: 0x1B30CA61,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static BEASTFP_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "beastf.ic4",
    size: 0x2C,
    crc32: 0xA6AB926D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BEASTFP_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7_f_the_glob.7f",
        size: 0x20,
        crc32: 0x1F617527,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4_a_the_glob.4a",
        size: 0x100,
        crc32: 0x28FAA769,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static BEASTFP_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static BEASTFP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: BEASTFP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BEASTFP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "epos_pal10h8",
        total_size: 0x2C,
        fill_byte: 0x00,
        entries: BEASTFP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: BEASTFP_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: BEASTFP_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `beastfp`.
pub static BEASTFP_DESC: RomSetDesc = RomSetDesc {
    shortname: "beastfp",
    parent: Some("theglobp"),
    bios: None,
    description: "Beastie Feastie (Pac-Man conversion, set 1)",
    year: "1984",
    manufacturer: "Epos Corporation",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BEASTFP_REGIONS,
};

static BEASTFPA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u2_beastie_feastie_pb02864.u2",
        size: 0x2000,
        crc32: 0x97A2041B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u3_beastie_feastie_pb02864.u3",
        size: 0x2000,
        crc32: 0xD379BBEB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static BEASTFPA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "beastf.5e",
        size: 0x1000,
        crc32: 0x5654DC34,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "beastf.5f",
        size: 0x1000,
        crc32: 0x1B30CA61,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static BEASTFPA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "beastf.ic4",
    size: 0x2C,
    crc32: 0xA6AB926D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static BEASTFPA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7_f_the_glob.7f",
        size: 0x20,
        crc32: 0x1F617527,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4_a_the_glob.4a",
        size: 0x100,
        crc32: 0x28FAA769,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static BEASTFPA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static BEASTFPA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: BEASTFPA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BEASTFPA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "epos_pal10h8",
        total_size: 0x2C,
        fill_byte: 0x00,
        entries: BEASTFPA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: BEASTFPA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: BEASTFPA_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `beastfpa`.
pub static BEASTFPA_DESC: RomSetDesc = RomSetDesc {
    shortname: "beastfpa",
    parent: Some("theglobp"),
    bios: None,
    description: "Beastie Feastie (Pac-Man conversion, set 2)",
    year: "1984",
    manufacturer: "Epos Corporation",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BEASTFPA_REGIONS,
};

static BIGBUCKS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p.rom", size: 0x4000, crc32: 0xEEA6C1C9, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "m.rom",
        size: 0x2000,
        crc32: 0xBB8F7363,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static BIGBUCKS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5e.cpu",
        size: 0x1000,
        crc32: 0x18442C37,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5e.cpu",
        size: 0x1000,
        crc32: 0x18442C37,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static BIGBUCKS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static BIGBUCKS_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static BIGBUCKS_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom1.rom",
        size: 0x8000,
        crc32: 0x90B7785F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom2.rom",
        size: 0x8000,
        crc32: 0x60172D77,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom3.rom",
        size: 0x8000,
        crc32: 0xA2207320,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom4.rom",
        size: 0x8000,
        crc32: 0x5A74C1F9,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom5.rom",
        size: 0x8000,
        crc32: 0x93BC1080,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom6.rom",
        size: 0x8000,
        crc32: 0xEEA2423F,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom7.rom",
        size: 0x8000,
        crc32: 0x96694055,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom8.rom",
        size: 0x8000,
        crc32: 0xE68EBF8E,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom9.rom",
        size: 0x8000,
        crc32: 0xFD20921D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom10.rom",
        size: 0x8000,
        crc32: 0x5091B951,
        offset: 0x48000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom11.rom",
        size: 0x8000,
        crc32: 0x705128DB,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom12.rom",
        size: 0x8000,
        crc32: 0x74C776E7,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
];
static BIGBUCKS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BIGBUCKS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BIGBUCKS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: BIGBUCKS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: BIGBUCKS_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: BIGBUCKS_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `bigbucks`.
pub static BIGBUCKS_DESC: RomSetDesc = RomSetDesc {
    shortname: "bigbucks",
    parent: None,
    bios: None,
    description: "Big Bucks",
    year: "1986",
    manufacturer: "Dynasoft Inc.",
    driver_id: "pacman_ext",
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
    regions: BIGBUCKS_REGIONS,
};

static BIRDIY_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a6.6a", size: 0x1000, crc32: 0x3A58F8AD, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "c6.6c",
        size: 0x1000,
        crc32: 0xFEC61EA2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a4.4a",
        size: 0x1000,
        crc32: 0x3392783B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c4.4c",
        size: 0x1000,
        crc32: 0x2391D83D,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static BIRDIY_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "c1.1c", size: 0x1000, crc32: 0x8F6BF54F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "c3.3c",
        size: 0x1000,
        crc32: 0x10B55440,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static BIRDIY_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "n82s123n.10n",
        size: 0x20,
        crc32: 0xFF344446,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n82s129n.9m",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static BIRDIY_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "n82s129n.4k",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n82s129n.6l",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static BIRDIY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BIRDIY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BIRDIY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: BIRDIY_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: BIRDIY_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `birdiy`.
pub static BIRDIY_DESC: RomSetDesc = RomSetDesc {
    shortname: "birdiy",
    parent: None,
    bios: None,
    description: "Birdiy",
    year: "1983",
    manufacturer: "Mama Top",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BIRDIY_REGIONS,
};

static BWCASINO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u_2_boardwalk_casino_pp09144.u2",
        size: 0x2000,
        crc32: 0xE2EEA868,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u_3_boardwalk_casino_pp09144.u3",
        size: 0x2000,
        crc32: 0xA935571E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static BWCASINO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5_e_boardwalk_casino_pp09144.5e",
        size: 0x1000,
        crc32: 0xE334C01E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5_e_boardwalk_casino_pp09144.5e",
        size: 0x1000,
        crc32: 0xE334C01E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static BWCASINO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7_f_b.w.c.7f",
        size: 0x20,
        crc32: 0x133BB744,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4_a_b.w.c.4a",
        size: 0x100,
        crc32: 0x8E29208F,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static BWCASINO_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static BWCASINO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: BWCASINO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BWCASINO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: BWCASINO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: BWCASINO_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `bwcasino`.
pub static BWCASINO_DESC: RomSetDesc = RomSetDesc {
    shortname: "bwcasino",
    parent: None,
    bios: None,
    description: "Boardwalk Casino",
    year: "1983",
    manufacturer: "Epos Corporation",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: BWCASINO_REGIONS,
};

static CANDORY_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ppokoj1.bin",
        size: 0x1000,
        crc32: 0xFFA3C004,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppokoj2.bin",
        size: 0x1000,
        crc32: 0x4A496866,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppokoj3.bin",
        size: 0x1000,
        crc32: 0x17DA6CA3,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppokoj4.bin",
        size: 0x1000,
        crc32: 0x9D39A565,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko5.bin",
        size: 0x1000,
        crc32: 0x54CA3D7D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko6.bin",
        size: 0x1000,
        crc32: 0x3055C7E0,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko7.bin",
        size: 0x1000,
        crc32: 0x3CBE47CA,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppokoj8.bin",
        size: 0x1000,
        crc32: 0x04B63FC6,
        offset: 0xB000,
        flags: RomFlags::NONE,
    },
];
static CANDORY_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "candory.v2",
        size: 0x1000,
        crc32: 0x7D16BDFF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "candory.v1",
        size: 0x1000,
        crc32: 0xE08AC188,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static CANDORY_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CANDORY_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CANDORY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CANDORY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CANDORY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CANDORY_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CANDORY_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `candory`.
pub static CANDORY_DESC: RomSetDesc = RomSetDesc {
    shortname: "candory",
    parent: Some("ponpoko"),
    bios: None,
    description: "Candory (Ponpoko bootleg with Mario)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: CANDORY_REGIONS,
};

static CANNONBP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "n1-6e", size: 0x800, crc32: 0xC68878C7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "n2-6k",
        size: 0x800,
        crc32: 0xFF3951A5,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n3-6f",
        size: 0x800,
        crc32: 0x2329079D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n4-6m",
        size: 0x800,
        crc32: 0xFCC57ECB,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n5-6h",
        size: 0x800,
        crc32: 0x52846C9D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n6-6n",
        size: 0x800,
        crc32: 0x59E890DD,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];
static CANNONBP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "z1-5e", size: 0x800, crc32: 0x125779E0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "z3-5h",
        size: 0x800,
        crc32: 0x78F866C0,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z2-5f",
        size: 0x800,
        crc32: 0xFBD2C99D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z4-5j",
        size: 0x800,
        crc32: 0x8734C904,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static CANNONBP_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "colorprom_1",
        size: 0x20,
        crc32: 0x08F8AE7E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "colorprom_2",
        size: 0x100,
        crc32: 0x359A15DC,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CANNONBP_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CANNONBP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CANNONBP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CANNONBP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CANNONBP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CANNONBP_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `cannonbp`.
pub static CANNONBP_DESC: RomSetDesc = RomSetDesc {
    shortname: "cannonbp",
    parent: None,
    bios: None,
    description: "Cannon Ball (Pac-Man Hardware)",
    year: "1985",
    manufacturer: "Novomatic",
    driver_id: "pacman_ext",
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
    regions: CANNONBP_REGIONS,
};

static CLUBPACM_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prg.6f",
    size: 0x8000,
    crc32: 0x9BAA78A2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CLUBPACM_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static CLUBPACM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "12.5e", size: 0x800, crc32: 0x93933D1D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "14.5h",
        size: 0x800,
        crc32: 0x7409FBEC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.5f",
        size: 0x800,
        crc32: 0x22B0188A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.5j",
        size: 0x800,
        crc32: 0x50C7477D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static CLUBPACM_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "n82s123n.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m7611.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CLUBPACM_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "m7611.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m7611.3m",
        size: 0x100,
        crc32: 0x0E307106,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CLUBPACM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: CLUBPACM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CLUBPACM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CLUBPACM_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CLUBPACM_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `clubpacm`.
pub static CLUBPACM_DESC: RomSetDesc = RomSetDesc {
    shortname: "clubpacm",
    parent: None,
    bios: None,
    description: "Pacman Club / Club Lambada (Argentina)",
    year: "1989",
    manufacturer: "hack (Miky SRL)",
    driver_id: "pacman_ext",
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
    regions: CLUBPACM_REGIONS,
};

static CLUBPACMA_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "new_club.bin",
    size: 0x8000,
    crc32: 0x6D79D3F2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CLUBPACMA_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static CLUBPACMA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "12.5e", size: 0x800, crc32: 0x93933D1D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "14.5h",
        size: 0x800,
        crc32: 0x7409FBEC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.5f",
        size: 0x800,
        crc32: 0x22B0188A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.5j",
        size: 0x800,
        crc32: 0x50C7477D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static CLUBPACMA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "n82s123n.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m7611.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CLUBPACMA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "m7611.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m7611.3m",
        size: 0x100,
        crc32: 0x0E307106,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CLUBPACMA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: CLUBPACMA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CLUBPACMA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CLUBPACMA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CLUBPACMA_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `clubpacma`.
pub static CLUBPACMA_DESC: RomSetDesc = RomSetDesc {
    shortname: "clubpacma",
    parent: Some("clubpacm"),
    bios: None,
    description: "Pacman Club (Argentina)",
    year: "1990",
    manufacturer: "hack (Miky SRL)",
    driver_id: "pacman_ext",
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
    regions: CLUBPACMA_REGIONS,
};

static CRUSH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "crushkrl.6e",
        size: 0x1000,
        crc32: 0xA8DD8F54,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crushkrl.6f",
        size: 0x1000,
        crc32: 0x91387299,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crushkrl.6h",
        size: 0x1000,
        crc32: 0xD4455F27,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crushkrl.6j",
        size: 0x1000,
        crc32: 0xD59FC251,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static CRUSH_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maketrax.5e",
        size: 0x1000,
        crc32: 0x91BAD2DA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maketrax.5f",
        size: 0x1000,
        crc32: 0xAEA79F55,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static CRUSH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2s140.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CRUSH_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CRUSH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CRUSH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CRUSH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CRUSH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CRUSH_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `crush`.
pub static CRUSH_DESC: RomSetDesc = RomSetDesc {
    shortname: "crush",
    parent: None,
    bios: None,
    description: "Crush Roller (set 1)",
    year: "1981",
    manufacturer: "Alpha Denshi Co. / Kural Samno Electric, Ltd.",
    driver_id: "pacman_ext",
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
    regions: CRUSH_REGIONS,
};

static CRUSH2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "tp1", size: 0x800, crc32: 0xF276592E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "tp5a", size: 0x800, crc32: 0x3D302ABE, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "tp2", size: 0x800, crc32: 0x25F42E70, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "tp6", size: 0x800, crc32: 0x98279CBE, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "tp3", size: 0x800, crc32: 0x8377B4CB, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "tp7", size: 0x800, crc32: 0xD8E76C8C, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "tp4", size: 0x800, crc32: 0x90B28FA3, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "tp8", size: 0x800, crc32: 0x10854E1B, offset: 0x3800, flags: RomFlags::NONE },
];
static CRUSH2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "tpa", size: 0x800, crc32: 0xC7617198, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "tpc", size: 0x800, crc32: 0xE129D76A, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "tpb", size: 0x800, crc32: 0xD1899F05, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "tpd", size: 0x800, crc32: 0xD35D1CAF, offset: 0x1800, flags: RomFlags::NONE },
];
static CRUSH2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2s140.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CRUSH2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CRUSH2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CRUSH2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CRUSH2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CRUSH2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CRUSH2_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `crush2`.
pub static CRUSH2_DESC: RomSetDesc = RomSetDesc {
    shortname: "crush2",
    parent: Some("crush"),
    bios: None,
    description: "Crush Roller (set 2)",
    year: "1981",
    manufacturer: "Alpha Denshi Co. / Kural Esco Electric, Ltd.",
    driver_id: "pacman_ext",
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
    regions: CRUSH2_REGIONS,
};

static CRUSH3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.6e", size: 0x1000, crc32: 0x50A1A776, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.6f",
        size: 0x1000,
        crc32: 0x5B03C1F8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.6h",
        size: 0x1000,
        crc32: 0xAE5B39FB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.6j",
        size: 0x1000,
        crc32: 0xDDF63743,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static CRUSH3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5.5e", size: 0x1000, crc32: 0xB1C86CD7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6.5f",
        size: 0x1000,
        crc32: 0xB5C14376,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static CRUSH3_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0xFF344446,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CRUSH3_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CRUSH3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CRUSH3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CRUSH3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CRUSH3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CRUSH3_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `crush3`.
pub static CRUSH3_DESC: RomSetDesc = RomSetDesc {
    shortname: "crush3",
    parent: Some("crush"),
    bios: None,
    description: "Crush Roller (set 3)",
    year: "1981",
    manufacturer: "Alpha Denshi Co. / Kural Electric, Ltd.",
    driver_id: "pacman_ext",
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
    regions: CRUSH3_REGIONS,
};

static CRUSH4_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "unkmol.4e",
        size: 0x800,
        crc32: 0x49150DDF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "unkmol.6e",
        size: 0x800,
        crc32: 0x21F47E17,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "unkmol.4f",
        size: 0x800,
        crc32: 0x9B6DD592,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "unkmol.6f",
        size: 0x800,
        crc32: 0x755C1452,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "unkmol.4h",
        size: 0x800,
        crc32: 0xED30A312,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "unkmol.6h",
        size: 0x800,
        crc32: 0xFE4BB0EB,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "unkmol.4j",
        size: 0x800,
        crc32: 0x072B91C9,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "unkmol.6j",
        size: 0x800,
        crc32: 0x66FBA07D,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static CRUSH4_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "unkmol.5e",
        size: 0x800,
        crc32: 0x338880A0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "unkmol.5h",
        size: 0x800,
        crc32: 0x4CE9C81F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "unkmol.5f",
        size: 0x800,
        crc32: 0x752E3780,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "unkmol.5j",
        size: 0x800,
        crc32: 0x6E00D2AC,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static CRUSH4_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2s140.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CRUSH4_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CRUSH4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CRUSH4_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CRUSH4_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CRUSH4_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CRUSH4_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `crush4`.
pub static CRUSH4_DESC: RomSetDesc = RomSetDesc {
    shortname: "crush4",
    parent: Some("crush"),
    bios: None,
    description: "Crush Roller (set 4)",
    year: "1981",
    manufacturer: "Alpha Denshi Co. / Kural Electric, Ltd.",
    driver_id: "pacman_ext",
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
    regions: CRUSH4_REGIONS,
};

static CRUSH5_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "crtwt.2",
    size: 0x10000,
    crc32: 0xADBD21F7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CRUSH5_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x8000, len: 0x8000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x8000, dst_off: 0x0, len: 0x8000 },
];
static CRUSH5_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "crtwt.1",
    size: 0x4000,
    crc32: 0x4250A9EA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CRUSH5_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x2000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2800, dst_off: 0x3000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x2800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3800, dst_off: 0x3800, len: 0x800 },
];
static CRUSH5_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.bin",
        size: 0x100,
        crc32: 0x2BC5D339,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CRUSH5_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CRUSH5_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CRUSH5_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: CRUSH5_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CRUSH5_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CRUSH5_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `crush5`.
pub static CRUSH5_DESC: RomSetDesc = RomSetDesc {
    shortname: "crush5",
    parent: Some("crush"),
    bios: None,
    description: "Crush Roller (set 5)",
    year: "1981",
    manufacturer: "Alpha Denshi Co. / Kural TWT",
    driver_id: "pacman_ext",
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
    regions: CRUSH5_REGIONS,
};

static CRUSHBL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cr1.bin",
        size: 0x1000,
        crc32: 0xE2E84CD1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cr2.bin",
        size: 0x1000,
        crc32: 0xEC020E6F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cr3.bin",
        size: 0x1000,
        crc32: 0xD4455F27,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cr4.bin",
        size: 0x1000,
        crc32: 0x9936AE06,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static CRUSHBL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maketrax.5e",
        size: 0x1000,
        crc32: 0x91BAD2DA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maketrax.5f",
        size: 0x1000,
        crc32: 0xAEA79F55,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static CRUSHBL_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2s140.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CRUSHBL_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CRUSHBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CRUSHBL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CRUSHBL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CRUSHBL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CRUSHBL_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `crushbl`.
pub static CRUSHBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "crushbl",
    parent: Some("crush"),
    bios: None,
    description: "Crush Roller (bootleg, set 1)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: CRUSHBL_REGIONS,
};

static CRUSHBL2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cr5.7d",
        size: 0x1000,
        crc32: 0x4954D51D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cr6.7e",
        size: 0x1000,
        crc32: 0x27EB4299,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cr7.7h",
        size: 0x1000,
        crc32: 0xD297108E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cr8.7j",
        size: 0x1000,
        crc32: 0xBCC40EAF,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static CRUSHBL2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "cr1.5e", size: 0x800, crc32: 0xC7617198, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "cr3.5h",
        size: 0x800,
        crc32: 0xC15B6967,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cr2.5f",
        size: 0x800,
        crc32: 0xD5BC5CB8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cr4.5j",
        size: 0x800,
        crc32: 0xD35D1CAF,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static CRUSHBL2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "74s288.8a",
        size: 0x20,
        crc32: 0xFF344446,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2s140.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CRUSHBL2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CRUSHBL2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CRUSHBL2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CRUSHBL2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CRUSHBL2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CRUSHBL2_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `crushbl2`.
pub static CRUSHBL2_DESC: RomSetDesc = RomSetDesc {
    shortname: "crushbl2",
    parent: Some("crush"),
    bios: None,
    description: "Crush Roller (bootleg, set 2)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: CRUSHBL2_REGIONS,
};

static CRUSHBL3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cre.bin",
        size: 0x1000,
        crc32: 0xE1ECC4DA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crf.bin",
        size: 0x1000,
        crc32: 0xB5193960,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crg.bin",
        size: 0x1000,
        crc32: 0x964B9F24,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crh.bin",
        size: 0x1000,
        crc32: 0xDFD2380E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static CRUSHBL3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "cr1.5e", size: 0x800, crc32: 0xC7617198, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "cr3.5h",
        size: 0x800,
        crc32: 0xC15B6967,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cr2.5f",
        size: 0x800,
        crc32: 0xD5BC5CB8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cr4.5j",
        size: 0x800,
        crc32: 0xD35D1CAF,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static CRUSHBL3_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "74s288.8a",
        size: 0x20,
        crc32: 0xFF344446,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2s140.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CRUSHBL3_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CRUSHBL3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CRUSHBL3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CRUSHBL3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CRUSHBL3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CRUSHBL3_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `crushbl3`.
pub static CRUSHBL3_DESC: RomSetDesc = RomSetDesc {
    shortname: "crushbl3",
    parent: Some("crush"),
    bios: None,
    description: "Crush Roller (bootleg, set 3)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: CRUSHBL3_REGIONS,
};

static CRUSHRLF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pin1cc_6e.bin",
        size: 0x800,
        crc32: 0x65E469CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pin5cc_6k.bin",
        size: 0x800,
        crc32: 0x15F0415B,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pin2cc_6f.bin",
        size: 0x800,
        crc32: 0x653F726D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pin6cc_6m.bin",
        size: 0x800,
        crc32: 0x4536EA5B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pin3cc_6h.bin",
        size: 0x800,
        crc32: 0x55E15863,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pin7cc_6n.bin",
        size: 0x800,
        crc32: 0x409111EC,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pin4cc_6j.bin",
        size: 0x800,
        crc32: 0x4FC4B582,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pin8cc_6p.bin",
        size: 0x800,
        crc32: 0x0D97A047,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static CRUSHRLF_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x400, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x400, dst_off: 0x0, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x800, dst_off: 0xC00, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0xC00, dst_off: 0x800, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1000, dst_off: 0x1400, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1400, dst_off: 0x1000, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1800, dst_off: 0x1C00, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1C00, dst_off: 0x1800, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2000, dst_off: 0x2400, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2400, dst_off: 0x2000, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2800, dst_off: 0x2C00, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2C00, dst_off: 0x2800, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3000, dst_off: 0x3400, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3400, dst_off: 0x3000, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3800, dst_off: 0x3C00, len: 0x400 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3C00, dst_off: 0x3800, len: 0x400 },
];
static CRUSHRLF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pin9cc_5e.bin",
        size: 0x800,
        crc32: 0xB6551507,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pin11cc_5h.bin",
        size: 0x800,
        crc32: 0xE129D76A,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pin10cc_5f.bin",
        size: 0x800,
        crc32: 0xD106DA36,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pin12cc_5j.bin",
        size: 0x800,
        crc32: 0xD35D1CAF,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static CRUSHRLF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2s140.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CRUSHRLF_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static CRUSHRLF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: CRUSHRLF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CRUSHRLF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CRUSHRLF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CRUSHRLF_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `crushrlf`.
pub static CRUSHRLF_DESC: RomSetDesc = RomSetDesc {
    shortname: "crushrlf",
    parent: Some("crush"),
    bios: None,
    description: "Crush Roller (Famare SA PCB)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: CRUSHRLF_REGIONS,
};

static CRUSHS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "11105-0.0j",
        size: 0x1000,
        crc32: 0xDD425429,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11105-1.1j",
        size: 0x1000,
        crc32: 0xF9D89EEF,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11105-2.2j",
        size: 0x1000,
        crc32: 0x40C23A27,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11105-3.3j",
        size: 0x1000,
        crc32: 0x5802644F,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static CRUSHS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "11105-4.4j",
        size: 0x1000,
        crc32: 0x91BAD2DA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11105-5.5j",
        size: 0x1000,
        crc32: 0xB5C14376,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static CRUSHS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "74s288.8a",
        size: 0x20,
        crc32: 0xFF344446,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "24s10.6b",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static CRUSHS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CRUSHS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CRUSHS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CRUSHS_REG_2_ENTRIES,
    },
];
/// ROM set descriptor for `crushs`.
pub static CRUSHS_DESC: RomSetDesc = RomSetDesc {
    shortname: "crushs",
    parent: Some("crush"),
    bios: None,
    description: "Crush Roller (bootleg, set 4)",
    year: "1981",
    manufacturer: "bootleg (Sidam)",
    driver_id: "pacman_ext",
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
    regions: CRUSHS_REGIONS,
};

static DREMSHPR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "red_1.50",
        size: 0x1000,
        crc32: 0x830C6361,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "red_2.51",
        size: 0x1000,
        crc32: 0xD22551CC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "red_3.52",
        size: 0x1000,
        crc32: 0x0713A34A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "red_4.53",
        size: 0x1000,
        crc32: 0xF38BCAAA,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "red_5.39",
        size: 0x1000,
        crc32: 0x6A382267,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "red_6.40",
        size: 0x1000,
        crc32: 0x4CF8B121,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "red_7.41",
        size: 0x1000,
        crc32: 0xBD4FC4BA,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static DREMSHPR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "red-20.18",
        size: 0x1000,
        crc32: 0x2D6698DC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "red-21.19",
        size: 0x1000,
        crc32: 0x38C9CE9B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static DREMSHPR_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6331-1.6",
        size: 0x20,
        crc32: 0xCE1D9503,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6301-1.37",
        size: 0x100,
        crc32: 0x39D6FB5C,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static DREMSHPR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: DREMSHPR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: DREMSHPR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: DREMSHPR_REG_2_ENTRIES,
    },
];
/// ROM set descriptor for `dremshpr`.
pub static DREMSHPR_DESC: RomSetDesc = RomSetDesc {
    shortname: "dremshpr",
    parent: None,
    bios: None,
    description: "Dream Shopper",
    year: "1982",
    manufacturer: "Sanritsu",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: DREMSHPR_REGIONS,
};

static DRIVFRCP_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "drivforc.1",
    size: 0x4000,
    crc32: 0x10B59D27,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DRIVFRCP_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2000, dst_off: 0x4000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3000, dst_off: 0x6000, len: 0x1000 },
];
static DRIVFRCP_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "drivforc.2",
    size: 0x4000,
    crc32: 0x56331CB5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DRIVFRCP_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x3000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x4000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x6000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x5000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x7000, len: 0x1000 },
];
static DRIVFRCP_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "drivforc.pr1",
        size: 0x20,
        crc32: 0x045AA47F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "drivforc.pr2",
        size: 0x100,
        crc32: 0x9E6D2F1D,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static DRIVFRCP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: DRIVFRCP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: DRIVFRCP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: DRIVFRCP_REG_2_ENTRIES,
    },
];
/// ROM set descriptor for `drivfrcp`.
pub static DRIVFRCP_DESC: RomSetDesc = RomSetDesc {
    shortname: "drivfrcp",
    parent: None,
    bios: None,
    description: "Driving Force (Pac-Man conversion)",
    year: "1984",
    manufacturer: "Shinkai Inc. (Magic Electronics Inc. license)",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DRIVFRCP_REGIONS,
};

static EEEKKP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u_2_eeekk_pg03094.u2",
        size: 0x2000,
        crc32: 0x701E37F2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u_3_eeekk_pg03094.u3",
        size: 0x2000,
        crc32: 0xBCF524AE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static EEEKKP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5_e_eeekk_pg03094.5e",
        size: 0x1000,
        crc32: 0x780183A8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5_f_eeekk_pg03094.5f",
        size: 0x1000,
        crc32: 0x418526E4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static EEEKKP_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeekk.ic4",
    size: 0x2C,
    crc32: 0xF588BA4E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static EEEKKP_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7_f_eeekk.7f",
        size: 0x20,
        crc32: 0xC64C8A53,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4_a_eeekk.4a",
        size: 0x100,
        crc32: 0xA5044DED,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static EEEKKP_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static EEEKKP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EEEKKP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: EEEKKP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "epos_pal10h8",
        total_size: 0x2C,
        fill_byte: 0x00,
        entries: EEEKKP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: EEEKKP_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: EEEKKP_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `eeekkp`.
pub static EEEKKP_DESC: RomSetDesc = RomSetDesc {
    shortname: "eeekkp",
    parent: Some("eeekk"),
    bios: None,
    description: "Eeekk! (Pac-Man conversion)",
    year: "1984",
    manufacturer: "Epos Corporation",
    driver_id: "pacman_ext",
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
    regions: EEEKKP_REGIONS,
};

static EGGOR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x800, crc32: 0x818ED154, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5.bin",
        size: 0x800,
        crc32: 0xA4B21D93,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.bin",
        size: 0x800,
        crc32: 0x5D7A23ED,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x800,
        crc32: 0xE9DBCA8D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x800,
        crc32: 0x4318AB85,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x800,
        crc32: 0x03214D7F,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x800,
        crc32: 0xDC805BE4,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x800,
        crc32: 0xF9AE204B,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static EGGOR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9.bin", size: 0x800, crc32: 0x96AD8626, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "11.bin",
        size: 0x800,
        crc32: 0xCC324017,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x800,
        crc32: 0x7C97F513,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x800,
        crc32: 0x2E930602,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static EGGOR_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static EGGOR_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static EGGOR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: EGGOR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: EGGOR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: EGGOR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: EGGOR_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `eggor`.
pub static EGGOR_DESC: RomSetDesc = RomSetDesc {
    shortname: "eggor",
    parent: None,
    bios: None,
    description: "Eggor",
    year: "1983",
    manufacturer: "Telko",
    driver_id: "pacman_ext",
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
    regions: EGGOR_REGIONS,
};

static EYES_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "d7", size: 0x1000, crc32: 0x3B09AC89, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "e7", size: 0x1000, crc32: 0x97096855, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "f7", size: 0x1000, crc32: 0x731E294E, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "h7", size: 0x1000, crc32: 0x22F7A719, offset: 0x3000, flags: RomFlags::NONE },
];
static EYES_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "d5", size: 0x1000, crc32: 0xD6AF0030, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "e5", size: 0x1000, crc32: 0xA42B5201, offset: 0x1000, flags: RomFlags::NONE },
];
static EYES_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.4a",
        size: 0x100,
        crc32: 0xD8D78829,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static EYES_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static EYES_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: EYES_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: EYES_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: EYES_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: EYES_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `eyes`.
pub static EYES_DESC: RomSetDesc = RomSetDesc {
    shortname: "eyes",
    parent: None,
    bios: None,
    description: "Eyes (US, set 1)",
    year: "1982",
    manufacturer: "Techstar (Rock-Ola license)",
    driver_id: "pacman_ext",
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
    regions: EYES_REGIONS,
};

static EYES2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g38201.7d",
        size: 0x1000,
        crc32: 0x2CDA7185,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g38202.7e",
        size: 0x1000,
        crc32: 0xB9FE4F59,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g38203.7f",
        size: 0x1000,
        crc32: 0xD618BA66,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g38204.7h",
        size: 0x1000,
        crc32: 0xCF038276,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static EYES2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g38205.5d",
        size: 0x1000,
        crc32: 0x03B1B4C7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g38206.5e",
        size: 0x1000,
        crc32: 0xA42B5201,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static EYES2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.4a",
        size: 0x100,
        crc32: 0xD8D78829,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static EYES2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static EYES2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: EYES2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: EYES2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: EYES2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: EYES2_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `eyes2`.
pub static EYES2_DESC: RomSetDesc = RomSetDesc {
    shortname: "eyes2",
    parent: Some("eyes"),
    bios: None,
    description: "Eyes (US, set 2)",
    year: "1982",
    manufacturer: "Techstar (Rock-Ola license)",
    driver_id: "pacman_ext",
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
    regions: EYES2_REGIONS,
};

static EYESB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x800, crc32: 0x339D279A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5.bin",
        size: 0x800,
        crc32: 0x1B68A61D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.bin",
        size: 0x800,
        crc32: 0xD4F9AAF8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x800,
        crc32: 0x6B41BB80,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x800,
        crc32: 0x748E0E48,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x800,
        crc32: 0x7B7F4A74,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x800,
        crc32: 0x367A3884,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x800,
        crc32: 0x2BAAADAE,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static EYESB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9.bin", size: 0x800, crc32: 0x342C0653, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "12.bin",
        size: 0x800,
        crc32: 0x99AF4B30,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x800,
        crc32: 0xB247B82C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x800,
        crc32: 0xAAA7A537,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static EYESB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7051.bin",
        size: 0x20,
        crc32: 0x2C3CC909,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7051-3.bin",
        size: 0x100,
        crc32: 0xD8D78829,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static EYESB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7051-2.bin",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static EYESB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: EYESB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: EYESB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: EYESB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: EYESB_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `eyesb`.
pub static EYESB_DESC: RomSetDesc = RomSetDesc {
    shortname: "eyesb",
    parent: Some("eyes"),
    bios: None,
    description: "Eyes (bootleg, set 1)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: EYESB_REGIONS,
};

static EYESZAC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.7e", size: 0x1000, crc32: 0xE555B265, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.7f",
        size: 0x1000,
        crc32: 0xD6D73EB5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.7h",
        size: 0x1000,
        crc32: 0x604C940C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.7i",
        size: 0x1000,
        crc32: 0xACC9CD8B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static EYESZAC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5.5d", size: 0x1000, crc32: 0xD6AF0030, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6.5f",
        size: 0x1000,
        crc32: 0xA42B5201,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static EYESZAC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.4a",
        size: 0x100,
        crc32: 0xD8D78829,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static EYESZAC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static EYESZAC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: EYESZAC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: EYESZAC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: EYESZAC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: EYESZAC_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `eyeszac`.
pub static EYESZAC_DESC: RomSetDesc = RomSetDesc {
    shortname: "eyeszac",
    parent: Some("eyes"),
    bios: None,
    description: "Eyes (Italy)",
    year: "1982",
    manufacturer: "Techstar (Zaccaria license)",
    driver_id: "pacman_ext",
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
    regions: EYESZAC_REGIONS,
};

static EYESZACB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "zacb_11.bin",
        size: 0x800,
        crc32: 0x69C1602A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zacb_1.bin",
        size: 0x800,
        crc32: 0xA4A9D7A0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zacb_5.bin",
        size: 0x800,
        crc32: 0xC32B3F73,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zacb_2.bin",
        size: 0x800,
        crc32: 0x195B9473,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zacb_6.bin",
        size: 0x800,
        crc32: 0x292886CB,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zacb_3.bin",
        size: 0x800,
        crc32: 0xFF94B015,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zacb_7.bin",
        size: 0x800,
        crc32: 0x9271C58C,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zacb_4.bin",
        size: 0x800,
        crc32: 0x965CF32B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zacb_8.bin",
        size: 0x800,
        crc32: 0xC254E92E,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static EYESZACB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "x.bin", size: 0x800, crc32: 0x59DCE22E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "c.bin",
        size: 0x800,
        crc32: 0xAAA7A537,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b.bin",
        size: 0x800,
        crc32: 0x1969792B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p.bin",
        size: 0x800,
        crc32: 0x99AF4B30,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static EYESZACB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.4a",
        size: 0x100,
        crc32: 0xD8D78829,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static EYESZACB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static EYESZACB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: EYESZACB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: EYESZACB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: EYESZACB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: EYESZACB_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `eyeszacb`.
pub static EYESZACB_DESC: RomSetDesc = RomSetDesc {
    shortname: "eyeszacb",
    parent: Some("eyes"),
    bios: None,
    description: "Eyes (bootleg, set 2, decrypted)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: EYESZACB_REGIONS,
};

static GORKANS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gorkans8.rom",
        size: 0x800,
        crc32: 0x55100B18,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gorkans4.rom",
        size: 0x800,
        crc32: 0xB5C604BF,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gorkans7.rom",
        size: 0x800,
        crc32: 0xB8C6DEF4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gorkans3.rom",
        size: 0x800,
        crc32: 0x4602C840,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gorkans6.rom",
        size: 0x800,
        crc32: 0x21412A62,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gorkans2.rom",
        size: 0x800,
        crc32: 0xA013310B,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gorkans5.rom",
        size: 0x800,
        crc32: 0x122969B2,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gorkans1.rom",
        size: 0x800,
        crc32: 0xF2524B11,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static GORKANS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gorkgfx4.rom",
        size: 0x800,
        crc32: 0x39CD0DBC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gorkgfx2.rom",
        size: 0x800,
        crc32: 0x33D52535,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gorkgfx3.rom",
        size: 0x800,
        crc32: 0x4B6B7970,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gorkgfx1.rom",
        size: 0x800,
        crc32: 0xED70BB3C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static GORKANS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gorkprom.4",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gorkprom.1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static GORKANS_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gorkprom.3",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gorkprom.2",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static GORKANS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GORKANS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GORKANS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: GORKANS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: GORKANS_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `gorkans`.
pub static GORKANS_DESC: RomSetDesc = RomSetDesc {
    shortname: "gorkans",
    parent: Some("mrtnt"),
    bios: None,
    description: "Gorkans",
    year: "1983",
    manufacturer: "Techstar",
    driver_id: "pacman_ext",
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
    regions: GORKANS_REGIONS,
};

static JUMPSHOT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6e", size: 0x1000, crc32: 0xF00DEF9A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "6f", size: 0x1000, crc32: 0xF70DEAE2, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "6h", size: 0x1000, crc32: 0x894D6F68, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "6j", size: 0x1000, crc32: 0xF15A108A, offset: 0x3000, flags: RomFlags::NONE },
];
static JUMPSHOT_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x1000, crc32: 0xD9FA90F5, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x1000, crc32: 0x2EC711C1, offset: 0x1000, flags: RomFlags::NONE },
];
static JUMPSHOT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "prom.7f", size: 0x20, crc32: 0x872B42F3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "prom.4a",
        size: 0x100,
        crc32: 0x0399F39F,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static JUMPSHOT_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static JUMPSHOT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JUMPSHOT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: JUMPSHOT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: JUMPSHOT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: JUMPSHOT_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `jumpshot`.
pub static JUMPSHOT_DESC: RomSetDesc = RomSetDesc {
    shortname: "jumpshot",
    parent: None,
    bios: None,
    description: "Jump Shot",
    year: "1985",
    manufacturer: "Bally Midway",
    driver_id: "pacman_ext",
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
    regions: JUMPSHOT_REGIONS,
};

static JUMPSHOTP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "js6e.bin",
        size: 0x1000,
        crc32: 0xACC5E15E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "js6f.bin",
        size: 0x1000,
        crc32: 0x62B48BA4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "js6h.bin",
        size: 0x1000,
        crc32: 0x7C9B5E30,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "js6j.bin",
        size: 0x1000,
        crc32: 0x9F0C39F6,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static JUMPSHOTP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x1000, crc32: 0xD9FA90F5, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x1000, crc32: 0x2EC711C1, offset: 0x1000, flags: RomFlags::NONE },
];
static JUMPSHOTP_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "prom.7f", size: 0x20, crc32: 0x872B42F3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "prom.4a",
        size: 0x100,
        crc32: 0x0399F39F,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static JUMPSHOTP_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static JUMPSHOTP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JUMPSHOTP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: JUMPSHOTP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: JUMPSHOTP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: JUMPSHOTP_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `jumpshotp`.
pub static JUMPSHOTP_DESC: RomSetDesc = RomSetDesc {
    shortname: "jumpshotp",
    parent: Some("jumpshot"),
    bios: None,
    description: "Jump Shot Engineering Sample",
    year: "1985",
    manufacturer: "Bally Midway",
    driver_id: "pacman_ext",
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
    regions: JUMPSHOTP_REGIONS,
};

static KOROSUKE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "kr.6e", size: 0x1000, crc32: 0x69F6E2DA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "kr.6f",
        size: 0x1000,
        crc32: 0xABF34D23,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kr.6h",
        size: 0x1000,
        crc32: 0x76A2E2E2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kr.6j",
        size: 0x1000,
        crc32: 0x33E0E3BB,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static KOROSUKE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "kr.5e", size: 0x1000, crc32: 0xE0380BE8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "kr.5f",
        size: 0x1000,
        crc32: 0x63FEC9EE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static KOROSUKE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2s140.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static KOROSUKE_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static KOROSUKE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: KOROSUKE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: KOROSUKE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: KOROSUKE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: KOROSUKE_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `korosuke`.
pub static KOROSUKE_DESC: RomSetDesc = RomSetDesc {
    shortname: "korosuke",
    parent: Some("crush"),
    bios: None,
    description: "Korosuke Roller (Japan)",
    year: "1981",
    manufacturer: "Alpha Denshi Co. / Kural Electric, Ltd.",
    driver_id: "pacman_ext",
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
    regions: KOROSUKE_REGIONS,
};

static LIZWIZ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6e.cpu",
        size: 0x1000,
        crc32: 0x32BC1990,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6f.cpu",
        size: 0x1000,
        crc32: 0xEF24B414,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6h.cpu",
        size: 0x1000,
        crc32: 0x30BED83D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6j.cpu",
        size: 0x1000,
        crc32: 0xDD09BAEB,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wiza",
        size: 0x1000,
        crc32: 0xF6DEA3A6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wizb",
        size: 0x1000,
        crc32: 0xF27FB5A8,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];
static LIZWIZ_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5e.cpu",
        size: 0x1000,
        crc32: 0x45059E73,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5f.cpu",
        size: 0x1000,
        crc32: 0xD2469717,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static LIZWIZ_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7f.cpu", size: 0x20, crc32: 0x7549A947, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "4a.cpu",
        size: 0x100,
        crc32: 0x5FDCA536,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static LIZWIZ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static LIZWIZ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: LIZWIZ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: LIZWIZ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: LIZWIZ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: LIZWIZ_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `lizwiz`.
pub static LIZWIZ_DESC: RomSetDesc = RomSetDesc {
    shortname: "lizwiz",
    parent: None,
    bios: None,
    description: "Lizard Wizard",
    year: "1985",
    manufacturer: "Techstar (Sunn license)",
    driver_id: "pacman_ext",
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
    regions: LIZWIZ_REGIONS,
};

static MAKETRAX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maketrax.6e",
        size: 0x1000,
        crc32: 0x0150FB4A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maketrax.6f",
        size: 0x1000,
        crc32: 0x77531691,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maketrax.6h",
        size: 0x1000,
        crc32: 0xA2CDC51E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maketrax.6j",
        size: 0x1000,
        crc32: 0x0B4B5E0A,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static MAKETRAX_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maketrax.5e",
        size: 0x1000,
        crc32: 0x91BAD2DA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maketrax.5f",
        size: 0x1000,
        crc32: 0xAEA79F55,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static MAKETRAX_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2s140.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MAKETRAX_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MAKETRAX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MAKETRAX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MAKETRAX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MAKETRAX_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MAKETRAX_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `maketrax`.
pub static MAKETRAX_DESC: RomSetDesc = RomSetDesc {
    shortname: "maketrax",
    parent: Some("crush"),
    bios: None,
    description: "Make Trax (US set 1)",
    year: "1981",
    manufacturer: "Alpha Denshi Co. / Kural (Williams license)",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MAKETRAX_REGIONS,
};

static MAKETRXB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maketrax.6e",
        size: 0x1000,
        crc32: 0x0150FB4A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maketrax.6f",
        size: 0x1000,
        crc32: 0x77531691,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maketrxb.6h",
        size: 0x1000,
        crc32: 0x6AD342C9,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maketrxb.6j",
        size: 0x1000,
        crc32: 0xBE27F729,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static MAKETRXB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "maketrax.5e",
        size: 0x1000,
        crc32: 0x91BAD2DA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maketrax.5f",
        size: 0x1000,
        crc32: 0xAEA79F55,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static MAKETRXB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2s140.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MAKETRXB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MAKETRXB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MAKETRXB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MAKETRXB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MAKETRXB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MAKETRXB_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `maketrxb`.
pub static MAKETRXB_DESC: RomSetDesc = RomSetDesc {
    shortname: "maketrxb",
    parent: Some("crush"),
    bios: None,
    description: "Make Trax (US set 2)",
    year: "1981",
    manufacturer: "Alpha Denshi Co. / Kural (Williams license)",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MAKETRXB_REGIONS,
};

static MBRUSH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mbrush.6e",
        size: 0x1000,
        crc32: 0x750FBFF7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mbrush.6f",
        size: 0x1000,
        crc32: 0x27EB4299,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mbrush.6h",
        size: 0x1000,
        crc32: 0xD297108E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mbrush.6j",
        size: 0x1000,
        crc32: 0x6FD719D0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static MBRUSH_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "tpa", size: 0x800, crc32: 0xC7617198, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mbrush.5h",
        size: 0x800,
        crc32: 0xC15B6967,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mbrush.5f",
        size: 0x800,
        crc32: 0xD5BC5CB8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "tpd", size: 0x800, crc32: 0xD35D1CAF, offset: 0x1800, flags: RomFlags::NONE },
];
static MBRUSH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2s140.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MBRUSH_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MBRUSH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MBRUSH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MBRUSH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MBRUSH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MBRUSH_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mbrush`.
pub static MBRUSH_DESC: RomSetDesc = RomSetDesc {
    shortname: "mbrush",
    parent: Some("crush"),
    bios: None,
    description: "Magic Brush (bootleg of Crush Roller)",
    year: "1981",
    manufacturer: "bootleg (Olympia)",
    driver_id: "pacman_ext",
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
    regions: MBRUSH_REGIONS,
};

static MRTNT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "tnt.1", size: 0x1000, crc32: 0x0E836586, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "tnt.2",
        size: 0x1000,
        crc32: 0x779C4C5B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tnt.3",
        size: 0x1000,
        crc32: 0xAD6FC688,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tnt.4",
        size: 0x1000,
        crc32: 0xD77557B3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static MRTNT_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "tnt.5", size: 0x1000, crc32: 0x3038CC0E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "tnt.6",
        size: 0x1000,
        crc32: 0x97634D8B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static MRTNT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MRTNT_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MRTNT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MRTNT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MRTNT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MRTNT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MRTNT_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mrtnt`.
pub static MRTNT_DESC: RomSetDesc = RomSetDesc {
    shortname: "mrtnt",
    parent: None,
    bios: None,
    description: "Mr. TNT",
    year: "1983",
    manufacturer: "Techstar (Telko license)",
    driver_id: "pacman_ext",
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
    regions: MRTNT_REGIONS,
};

static MSCHAMP_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "9fg.bin",
    size: 0x10000,
    crc32: 0x04DBA113,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSCHAMP_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "8e.bin",
    size: 0x2000,
    crc32: 0x17435F53,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSCHAMP_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSCHAMP_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSCHAMP_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSCHAMP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSCHAMP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSCHAMP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSCHAMP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSCHAMP_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mschamp`.
pub static MSCHAMP_DESC: RomSetDesc = RomSetDesc {
    shortname: "mschamp",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pacman Champion Edition / Zola-Puc Gal",
    year: "1992",
    manufacturer: "hack",
    driver_id: "pacman_ext",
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
    regions: MSCHAMP_REGIONS,
};

static MSCHAMPS_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pm4.bin",
    size: 0x10000,
    crc32: 0x7D6B6303,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSCHAMPS_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pm5.bin",
    size: 0x2000,
    crc32: 0x7FE6B9E2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSCHAMPS_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSCHAMPS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSCHAMPS_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSCHAMPS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSCHAMPS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSCHAMPS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSCHAMPS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSCHAMPS_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mschamps`.
pub static MSCHAMPS_DESC: RomSetDesc = RomSetDesc {
    shortname: "mschamps",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pacman Champion Edition / Super Zola-Puc Gal",
    year: "1995",
    manufacturer: "hack",
    driver_id: "pacman_ext",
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
    regions: MSCHAMPS_REGIONS,
};

static MSPACII_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p3.6e", size: 0x1000, crc32: 0xDF673B57, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p4.6f",
        size: 0x1000,
        crc32: 0x7591F606,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p5.6h",
        size: 0x1000,
        crc32: 0xC8EF1A7F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p6.6j",
        size: 0x1000,
        crc32: 0xD498F435,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p7.s1",
        size: 0x1000,
        crc32: 0xFBBC3D2E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p8.s2",
        size: 0x1000,
        crc32: 0xABA3096D,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];
static MSPACII_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p1.5e", size: 0x1000, crc32: 0x04333722, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p2.5f",
        size: 0x1000,
        crc32: 0x615AF909,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static MSPACII_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACII_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACII_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACII_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACII_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACII_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACII_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacii`.
pub static MSPACII_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacii",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man II (Orca bootleg, set 1)",
    year: "1981",
    manufacturer: "bootleg (Orca)",
    driver_id: "pacman_ext",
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
    regions: MSPACII_REGIONS,
};

static MSPACII2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p3.bin",
        size: 0x1000,
        crc32: 0xDF673B57,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p4.bin",
        size: 0x1000,
        crc32: 0x7591F606,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p5.bin",
        size: 0x1000,
        crc32: 0xC8EF1A7F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p6.bin",
        size: 0x1000,
        crc32: 0xD498F435,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p2.bin",
        size: 0x1000,
        crc32: 0xFBBC3D2E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p1.bin",
        size: 0x1000,
        crc32: 0xAA3887C5,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];
static MSPACII2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p7.bin",
        size: 0x1000,
        crc32: 0x04333722,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p8.bin",
        size: 0x1000,
        crc32: 0x615AF909,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static MSPACII2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACII2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACII2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACII2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACII2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACII2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACII2_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacii2`.
pub static MSPACII2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacii2",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man II (Orca bootleg, set 2)",
    year: "1981",
    manufacturer: "bootleg (Orca)",
    driver_id: "pacman_ext",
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
    regions: MSPACII2_REGIONS,
};

static MSPACKPLS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom-h.bin",
        size: 0x2000,
        crc32: 0x88C89824,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom-f.bin",
        size: 0x2000,
        crc32: 0x19620D5D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom-e.bin",
        size: 0x2000,
        crc32: 0x59CB7EA0,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static MSPACKPLS_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x800, dst_off: 0x8800, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1000, dst_off: 0x3000, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1800, dst_off: 0x9800, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2000, dst_off: 0x2000, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2800, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3000, dst_off: 0x9000, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3800, dst_off: 0x1800, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4800, dst_off: 0x2800, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x5000, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x5800, dst_off: 0x3800, len: 0x800 },
];
static MSPACKPLS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x1000, crc32: 0x5C281D01, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x1000, crc32: 0x615AF909, offset: 0x1000, flags: RomFlags::NONE },
];
static MSPACKPLS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACKPLS_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACKPLS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: MSPACKPLS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACKPLS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACKPLS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACKPLS_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspackpls`.
pub static MSPACKPLS_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspackpls",
    parent: Some("mspacman"),
    bios: None,
    description: "Miss Packman Plus",
    year: "1981",
    manufacturer: "hack",
    driver_id: "pacman_ext",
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
    regions: MSPACKPLS_REGIONS,
};

static MSPACMAB3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p1.6ef",
        size: 0x1000,
        crc32: 0x50B38941,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p2.7ef",
        size: 0x1000,
        crc32: 0x195883B8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p3.bin",
        size: 0x1000,
        crc32: 0x124A4507,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p4.bin",
        size: 0x1000,
        crc32: 0x08AC65DA,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d5.6fh",
        size: 0x1000,
        crc32: 0x50B29F09,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d6.6j",
        size: 0x800,
        crc32: 0x33B09ED9,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];
static MSPACMAB3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "d7.5de", size: 0x800, crc32: 0xB5D8C872, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "d9.5fh",
        size: 0x800,
        crc32: 0x9B2B936C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d8.5ef",
        size: 0x800,
        crc32: 0xA70A6AC4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d10.5j",
        size: 0x800,
        crc32: 0x53368498,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static MSPACMAB3_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6331.8h", size: 0x20, crc32: 0x2FC650BD, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6301.4a",
        size: 0x200,
        crc32: 0x720528B4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMAB3_PLAN_PROMS_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_proms", src_off: 0x0, dst_off: 0x0, len: 0x20 },
    RomOp::Copy { src_region: "raw_proms", src_off: 0x20, dst_off: 0x20, len: 0x100 },
];
static MSPACMAB3_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "63s141.1k",
        size: 0x200,
        crc32: 0x459D2618,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "63s141.3k",
        size: 0x200,
        crc32: 0xFCC24D5D,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static MSPACMAB3_PLAN_NAMCO_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_namco", src_off: 0x0, dst_off: 0x0, len: 0x100 },
    RomOp::Copy { src_region: "raw_namco", src_off: 0x200, dst_off: 0x100, len: 0x100 },
];
static MSPACMAB3_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s141.i14",
    size: 0x200,
    crc32: 0x8D43D0A6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMAB3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMAB3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMAB3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: MSPACMAB3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_namco",
        total_size: 0x400,
        fill_byte: 0x00,
        entries: MSPACMAB3_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gdp02_prom",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMAB3_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmab3`.
pub static MSPACMAB3_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmab3",
    parent: Some("puckman"),
    bios: None,
    description: "Ms. Pac-Man (bootleg, set 3)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: MSPACMAB3_REGIONS,
};

static MSPACMAB5_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "d1.d7", size: 0x1000, crc32: 0x50B38941, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "d2.e7",
        size: 0x1000,
        crc32: 0x713AF282,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d3.g7",
        size: 0x1000,
        crc32: 0x124A4507,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d4.j7",
        size: 0x1000,
        crc32: 0x08AC65DA,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d5.g6",
        size: 0x1000,
        crc32: 0x50B29F09,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d6.j6",
        size: 0x800,
        crc32: 0x33B09ED9,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];
static MSPACMAB5_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "d7.d5", size: 0x800, crc32: 0xB5D8C872, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "d9.g5",
        size: 0x800,
        crc32: 0x9B2B936C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d8.e5",
        size: 0x800,
        crc32: 0xA70A6AC4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d10.j5",
        size: 0x800,
        crc32: 0x53368498,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static MSPACMAB5_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6331.8h", size: 0x20, crc32: 0x2FC650BD, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6301.4a",
        size: 0x100,
        crc32: 0x08C9447B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMAB5_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "63s141.1k",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "63s141.3k",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACMAB5_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMAB5_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMAB5_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMAB5_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMAB5_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmab5`.
pub static MSPACMAB5_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmab5",
    parent: Some("puckman"),
    bios: None,
    description: "Ms. Pac-Man (bootleg, set 5)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: MSPACMAB5_REGIONS,
};

static MSPACMAB6_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.7c", size: 0x1000, crc32: 0xD16B31B7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2_faspac.7d",
        size: 0x1000,
        crc32: 0xA8D6C227,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.7e",
        size: 0x1000,
        crc32: 0x1821EE0B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.7f",
        size: 0x1000,
        crc32: 0x66E68887,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.7h",
        size: 0x1000,
        crc32: 0x8C3E6DE6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.7k",
        size: 0x1000,
        crc32: 0x368CB165,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];
static MSPACMAB6_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7.5e", size: 0x1000, crc32: 0x0A91FE67, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "8.5f",
        size: 0x1000,
        crc32: 0x112B5ED2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static MSPACMAB6_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMAB6_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.8h",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mb7052.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMAB6_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mb7052.1k",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mb7052.3k",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACMAB6_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMAB6_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMAB6_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMAB6_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMAB6_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmab6`.
pub static MSPACMAB6_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmab6",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (bootleg, set 6)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: MSPACMAB6_REGIONS,
};

static MSPACMANBCC_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "comecocos.bin",
    size: 0x8000,
    crc32: 0x220ECCAE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBCC_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBCC_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "10.e5",
    size: 0x8000,
    crc32: 0xF2C5DA43,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBCC_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBCC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBCC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBCC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBCC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBCC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBCC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBCC_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanbcc`.
pub static MSPACMANBCC_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanbcc",
    parent: Some("mspacman"),
    bios: None,
    description: "Come-Cocos (Ms. Pac-Man) ('Made in Greece' Tecnausa bootleg)",
    year: "1991",
    manufacturer: "bootleg (Tecnausa)",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBCC_REGIONS,
};

static MSPACMANBCO_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cs.11",
    size: 0x8000,
    crc32: 0x1BA81F43,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBCO_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBCO_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c13.13",
    size: 0x8000,
    crc32: 0xF2C5DA43,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBCO_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBCO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBCO_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBCO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBCO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBCO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBCO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBCO_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanbco`.
pub static MSPACMANBCO_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanbco",
    parent: Some("mspacman"),
    bios: None,
    description: "Come-Cocos (Ms. Pac-Man) (Cocamatic bootleg)",
    year: "1992",
    manufacturer: "bootleg (Cocamatic)",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBCO_REGIONS,
};

static MSPACMANBG_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "9.g5",
    size: 0x8000,
    crc32: 0x97C64918,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBG_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBG_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "10.e5",
    size: 0x8000,
    crc32: 0xF2C5DA43,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBG_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBG_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBG_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBG_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanbg`.
pub static MSPACMANBG_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanbg",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man ('Made in Greece' bootleg, set 1)",
    year: "198?",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBG_REGIONS,
};

static MSPACMANBG2_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "11-prg.bin",
    size: 0x8000,
    crc32: 0xE11D4132,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBG2_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBG2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "13-chr.bin",
    size: 0x4000,
    crc32: 0x8EE4A3B0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBG2_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBG2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANBG2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANBG2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBG2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MSPACMANBG2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBG2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBG2_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanbg2`.
pub static MSPACMANBG2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanbg2",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man ('Made in Greece' bootleg, set 2)",
    year: "1997",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBG2_REGIONS,
};

static MSPACMANBGC_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "9cl.g5",
    size: 0x8000,
    crc32: 0xA846BD10,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBGC_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBGC_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "10.e5",
    size: 0x8000,
    crc32: 0xF2C5DA43,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBGC_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBGC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBGC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBGC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBGC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBGC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBGC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBGC_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanbgc`.
pub static MSPACMANBGC_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanbgc",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man ('Made in Greece' Enavi bootleg)",
    year: "1992",
    manufacturer: "bootleg (Enavi)",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBGC_REGIONS,
};

static MSPACMANBGD_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "27256.01",
    size: 0x8000,
    crc32: 0x5BCC195E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBGD_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBGD_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "10.e5",
    size: 0x8000,
    crc32: 0xF2C5DA43,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBGD_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBGD_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBGD_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBGD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBGD_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBGD_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBGD_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBGD_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanbgd`.
pub static MSPACMANBGD_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanbgd",
    parent: Some("mspacman"),
    bios: None,
    description: "Miss Pukman ('Made in Greece' Datamat bootleg)",
    year: "1992",
    manufacturer: "bootleg (Datamat)",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBGD_REGIONS,
};

static MSPACMANBGF_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic11.bin",
    size: 0x8000,
    crc32: 0x6573A470,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBGF_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBGF_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic13.bin",
    size: 0x4000,
    crc32: 0x8EE4A3B0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBGF_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBGF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANBGF_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANBGF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBGF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MSPACMANBGF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBGF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBGF_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanbgf`.
pub static MSPACMANBGF_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanbgf",
    parent: Some("mspacman"),
    bios: None,
    description: "Mr Pac-Turbo ('Made in Greece' Fermin bootleg)",
    year: "1988",
    manufacturer: "bootleg (Fermin)",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBGF_REGIONS,
};

static MSPACMANBHE_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "11.g5",
    size: 0x8000,
    crc32: 0xB256540F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBHE_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBHE_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "13.e5",
    size: 0x4000,
    crc32: 0x8EE4A3B0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBHE_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBHE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBHE_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBHE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBHE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MSPACMANBHE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBHE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBHE_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanbhe`.
pub static MSPACMANBHE_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanbhe",
    parent: Some("mspacman"),
    bios: None,
    description: "Come-Cocos (Ms. Pac-Man) ('Made in Greece' Herle SA bootleg)",
    year: "1991",
    manufacturer: "bootleg (Herle SA)",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBHE_REGIONS,
};

static MSPACMANBI_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "2.bin",
    size: 0x8000,
    crc32: 0x03905A76,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static MSPACMANBI_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
    RomOp::Fill { dst_off: 0x18B5, len: 0x1, val: 0x4E },
    RomOp::Fill { dst_off: 0x197D, len: 0x1, val: 0xDA },
    RomOp::Fill { dst_off: 0x1A61, len: 0x1, val: 0x21 },
    RomOp::Fill { dst_off: 0xAC0D, len: 0x1, val: 0xEB },
];
static MSPACMANBI_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.bin",
    size: 0x4000,
    crc32: 0x8EE4A3B0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBI_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBI_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANBI_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANBI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBI_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MSPACMANBI_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBI_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBI_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanbi`.
pub static MSPACMANBI_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanbi",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (Impeuropex bootleg)",
    year: "1993",
    manufacturer: "bootleg (Impeuropex)",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBI_REGIONS,
};

static MSPACMANBLT_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "triunvi.1.bin",
    size: 0x8000,
    crc32: 0xD9DA2917,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBLT_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBLT_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "triunvi.2.bin",
    size: 0x2000,
    crc32: 0xE6446F49,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBLT_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBLT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBLT_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBLT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBLT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMANBLT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBLT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBLT_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanblt`.
pub static MSPACMANBLT_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanblt",
    parent: Some("mspacman"),
    bios: None,
    description: "Come-Cocos (Ms. Pac-Man) ('Made in Greece' Triunvi bootleg, set 1)",
    year: "1992",
    manufacturer: "bootleg (Triunvi)",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBLT_REGIONS,
};

static MSPACMANBLT2_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "11.bin",
    size: 0x8000,
    crc32: 0x763C2ABB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBLT2_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBLT2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "13.bin",
    size: 0x8000,
    crc32: 0xF2C5DA43,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBLT2_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBLT2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANBLT2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANBLT2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBLT2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBLT2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBLT2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBLT2_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanblt2`.
pub static MSPACMANBLT2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanblt2",
    parent: Some("mspacman"),
    bios: None,
    description: "Come-Cocos (Ms. Pac-Man) ('Made in Greece' Triunvi bootleg, set 2)",
    year: "1992",
    manufacturer: "bootleg (Triunvi)",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBLT2_REGIONS,
};

static MSPACMANBLT3_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "11.bin",
    size: 0x8000,
    crc32: 0x3E2FB093,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBLT3_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBLT3_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "13.bin",
    size: 0x8000,
    crc32: 0xF2C5DA43,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBLT3_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBLT3_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANBLT3_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANBLT3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBLT3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBLT3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBLT3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBLT3_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanblt3`.
pub static MSPACMANBLT3_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanblt3",
    parent: Some("mspacman"),
    bios: None,
    description: "Come-Cocos (Ms. Pac-Man) ('Made in Greece' Triunvi bootleg, set 3)",
    year: "1992",
    manufacturer: "bootleg (Triunvi)",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBLT3_REGIONS,
};

static MSPACMANBLT4_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "11.g5",
    size: 0x8000,
    crc32: 0x24EDC6B7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBLT4_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBLT4_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rc.e5",
    size: 0x8000,
    crc32: 0xF2C5DA43,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBLT4_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBLT4_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANBLT4_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-1.a9",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-2.c9",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANBLT4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBLT4_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANBLT4_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBLT4_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBLT4_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanblt4`.
pub static MSPACMANBLT4_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanblt4",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man ('Made in Greece' Triunvi bootleg)",
    year: "1991",
    manufacturer: "bootleg (Triunvi)",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBLT4_REGIONS,
};

static MSPACMANBPL_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "playmark.ic12",
    size: 0x10000,
    crc32: 0x31E24CA4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBPL_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x8000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x8000, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0xC000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACMANBPL_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "playmark.ic13",
    size: 0x10000,
    crc32: 0x3944EA2D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANBPL_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x2000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x0, len: 0x2000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x4000, dst_off: 0x0, len: 0x2000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x6000, dst_off: 0x0, len: 0x2000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x8000, dst_off: 0x0, len: 0x2000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0xA000, dst_off: 0x0, len: 0x2000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0xC000, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0xC800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0xD000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0xD800, dst_off: 0x1800, len: 0x800 },
];
static MSPACMANBPL_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.h7",
        size: 0x20,
        crc32: 0x3545E7E9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-3.d1",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBPL_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACMANBPL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMANBPL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMANBPL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANBPL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANBPL_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanbpl`.
pub static MSPACMANBPL_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanbpl",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (Playmark bootleg)",
    year: "1993",
    manufacturer: "bootleg (Playmark)",
    driver_id: "pacman_ext",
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
    regions: MSPACMANBPL_REGIONS,
};

static MSPACMANCR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.6e",
        size: 0x1000,
        crc32: 0xC1E6AB10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6f",
        size: 0x1000,
        crc32: 0x1A6FB2D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6h",
        size: 0x1000,
        crc32: 0xBCDD1BEB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6j",
        size: 0x1000,
        crc32: 0x817D94E3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "u5", size: 0x800, crc32: 0xF45FBBCD, offset: 0x8000, flags: RomFlags::NONE },
    RomEntry { name: "u6", size: 0x1000, crc32: 0xA90E7000, offset: 0x9000, flags: RomFlags::NONE },
    RomEntry {
        name: "3.u7",
        size: 0x1000,
        crc32: 0xBD972C0C,
        offset: 0xB000,
        flags: RomFlags::NONE,
    },
];
static MSPACMANCR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5.5e", size: 0x1000, crc32: 0xC45D4857, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x1000, crc32: 0x615AF909, offset: 0x1000, flags: RomFlags::NONE },
];
static MSPACMANCR_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mb7051.7f",
        size: 0x20,
        crc32: 0xFF344446,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMANCR_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACMANCR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: MSPACMANCR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMANCR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANCR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANCR_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmancr`.
pub static MSPACMANCR_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmancr",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (bootleg on Crush Roller Hardware)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: MSPACMANCR_REGIONS,
};

static MSPACMANHNC_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6f.bin",
    size: 0x8000,
    crc32: 0xDB164116,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACMANHNC_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "bigeprom", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "bigeprom", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "bigeprom", src_off: 0x6000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "bigeprom", src_off: 0x7000, dst_off: 0x3000, len: 0x1000 },
    RomOp::Copy { src_region: "bigeprom", src_off: 0x1000, dst_off: 0x8000, len: 0x1000 },
    RomOp::Copy { src_region: "bigeprom", src_off: 0x3000, dst_off: 0x9000, len: 0x800 },
];
static MSPACMANHNC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e.bin", size: 0x800, crc32: 0x93933D1D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5h.bin",
        size: 0x800,
        crc32: 0x7409FBEC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5f.bin",
        size: 0x800,
        crc32: 0x22B0188A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5j.bin",
        size: 0x800,
        crc32: 0x50C7477D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static MSPACMANHNC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123-cpu.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-vid.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANHNC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-vid.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s129-vid.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMANHNC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "bigeprom",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACMANHNC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMANHNC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANHNC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANHNC_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmanhnc`.
pub static MSPACMANHNC_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanhnc",
    parent: Some("mspacman"),
    bios: None,
    description: "Super Ms. Pac-Man (turbo hack, NVC284/NVC285 hardware)",
    year: "1986",
    manufacturer: "hack",
    driver_id: "pacman_ext",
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
    regions: MSPACMANHNC_REGIONS,
};

static MSPACMBE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "boot1", size: 0x1000, crc32: 0xD16B31B7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x1000,
        crc32: 0x04E6C486,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boot3",
        size: 0x1000,
        crc32: 0x1821EE0B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boot4",
        size: 0x1000,
        crc32: 0x165A9DD8,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boot5",
        size: 0x1000,
        crc32: 0x8C3E6DE6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x1000,
        crc32: 0x206A9623,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];
static MSPACMBE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x1000, crc32: 0x5C281D01, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x1000, crc32: 0x615AF909, offset: 0x1000, flags: RomFlags::NONE },
];
static MSPACMBE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACMBE_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACMBE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMBE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMBE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMBE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMBE_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmbe`.
pub static MSPACMBE_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmbe",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (bootleg, encrypted)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: MSPACMBE_REGIONS,
};

static MSPACMBN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1_sub.bin",
        size: 0x1000,
        crc32: 0x0839A86E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2_sub.bin",
        size: 0x1000,
        crc32: 0xF40B1CE9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3_sub.bin",
        size: 0x1000,
        crc32: 0x40257A62,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4_sub.bin",
        size: 0x1000,
        crc32: 0x269E0BDB,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5_sub.bin",
        size: 0x1000,
        crc32: 0x370B55A4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6_sub.bin",
        size: 0x1000,
        crc32: 0xD0C0F66B,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];
static MSPACMBN_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x2000, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x200, dst_off: 0x200, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x400, dst_off: 0x2400, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x600, dst_off: 0x600, len: 0xA00 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1000, dst_off: 0x3000, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1200, dst_off: 0x1200, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1400, dst_off: 0x3400, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1600, dst_off: 0x1600, len: 0xA00 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2000, dst_off: 0x0, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2200, dst_off: 0x2200, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2400, dst_off: 0x400, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2600, dst_off: 0x2600, len: 0xA00 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3000, dst_off: 0x1000, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3200, dst_off: 0x3200, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3400, dst_off: 0x1400, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3600, dst_off: 0x3600, len: 0xA00 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x9000, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4200, dst_off: 0x8200, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4400, dst_off: 0x9400, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4600, dst_off: 0x8600, len: 0xA00 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x5000, dst_off: 0x8000, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x5200, dst_off: 0x9200, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x5400, dst_off: 0x8400, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x5600, dst_off: 0x9600, len: 0xA00 },
    RomOp::SelfCopy { src_off: 0x2000, dst_off: 0xA000, len: 0x2000 },
];
static MSPACMBN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7.bin", size: 0x800, crc32: 0x93933D1D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "8.bin",
        size: 0x800,
        crc32: 0x7409FBEC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.bin",
        size: 0x800,
        crc32: 0x22B0188A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x800,
        crc32: 0x50C7477D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static MSPACMBN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMBN_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];
static MSPACMBN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: MSPACMBN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMBN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMBN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMBN_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspacmbn`.
pub static MSPACMBN_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmbn",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (Novatronic bootleg)",
    year: "1981",
    manufacturer: "bootleg (Novatronic)",
    driver_id: "pacman_ext",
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
    regions: MSPACMBN_REGIONS,
};

static MSPACTWIN_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "m27256.bin",
    size: 0x8000,
    crc32: 0x77A99184,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACTWIN_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACTWIN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "4__2716.5d",
        size: 0x800,
        crc32: 0x483C1D1C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2__2716.5g",
        size: 0x800,
        crc32: 0xC08D73A2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3__2516.5f",
        size: 0x800,
        crc32: 0x22B0188A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1__2516.5j",
        size: 0x800,
        crc32: 0x0A8C46A0,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static MSPACTWIN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mb7051.8h",
        size: 0x20,
        crc32: 0xFF344446,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.4a",
        size: 0x100,
        crc32: 0xA8202D0D,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACTWIN_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mb7052.1k",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.3k",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACTWIN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACTWIN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACTWIN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACTWIN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACTWIN_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspactwin`.
pub static MSPACTWIN_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspactwin",
    parent: None,
    bios: None,
    description: "Ms Pac Man Twin (Argentina, set 1)",
    year: "1992",
    manufacturer: "hack (Susilu)",
    driver_id: "pacman_ext",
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
    regions: MSPACTWIN_REGIONS,
};

static MSPACTWINA_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6_db.u4",
    size: 0x8000,
    crc32: 0xA0FB55BA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MSPACTWINA_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static MSPACTWINA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.5e", size: 0x800, crc32: 0x483C1D1C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "3.5h", size: 0x800, crc32: 0x703912F5, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "2.5f",
        size: 0x800,
        crc32: 0x22B0188A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.5j",
        size: 0x800,
        crc32: 0x0A8C46A0,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static MSPACTWINA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mb7051.8h",
        size: 0x20,
        crc32: 0xFF344446,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.4a",
        size: 0x100,
        crc32: 0xA8202D0D,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static MSPACTWINA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mb7052.1k",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.3k",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static MSPACTWINA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: MSPACTWINA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACTWINA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACTWINA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACTWINA_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `mspactwina`.
pub static MSPACTWINA_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspactwina",
    parent: Some("mspactwin"),
    bios: None,
    description: "Ms Pac Man Twin (Argentina, set 2)",
    year: "1992",
    manufacturer: "hack (Susilu)",
    driver_id: "pacman_ext",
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
    regions: MSPACTWINA_REGIONS,
};

static NMOUSE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "naumouse.d7",
        size: 0x800,
        crc32: 0xE447ECFA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.d6",
        size: 0x800,
        crc32: 0x2E6F13D9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.e7",
        size: 0x800,
        crc32: 0x44A80F97,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.e6",
        size: 0x800,
        crc32: 0x9C7A46BD,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.h7",
        size: 0x800,
        crc32: 0x5BC94C5D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.h6",
        size: 0x800,
        crc32: 0x1AF29E22,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.j7",
        size: 0x800,
        crc32: 0xCC3BE185,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.j6",
        size: 0x800,
        crc32: 0x66B3E5DC,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static NMOUSE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "naumouse.d5",
        size: 0x800,
        crc32: 0x2EA7CC3F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.h5",
        size: 0x800,
        crc32: 0x0511FCEA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.e5",
        size: 0x800,
        crc32: 0xF5A627CD,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.j5",
        size: 0x800,
        crc32: 0x65F2580E,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static NMOUSE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.a4",
        size: 0x100,
        crc32: 0xD8772167,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static NMOUSE_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static NMOUSE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NMOUSE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: NMOUSE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: NMOUSE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: NMOUSE_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `nmouse`.
pub static NMOUSE_DESC: RomSetDesc = RomSetDesc {
    shortname: "nmouse",
    parent: None,
    bios: None,
    description: "Naughty Mouse (set 1)",
    year: "1981",
    manufacturer: "Amenip (Palcom Queen River)",
    driver_id: "pacman_ext",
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
    regions: NMOUSE_REGIONS,
};

static NMOUSEB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "naumouse.d7",
        size: 0x800,
        crc32: 0xE447ECFA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.d6",
        size: 0x800,
        crc32: 0x2E6F13D9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.e7",
        size: 0x800,
        crc32: 0x44A80F97,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.e6",
        size: 0x800,
        crc32: 0x9C7A46BD,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "snatch2.bin",
        size: 0x800,
        crc32: 0x405AA389,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "snatch6.bin",
        size: 0x800,
        crc32: 0xF58E7DF4,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "snatch3.bin",
        size: 0x800,
        crc32: 0x06FB18EC,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "snatch7.bin",
        size: 0x800,
        crc32: 0xD187B82B,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static NMOUSEB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "naumouse.d5",
        size: 0x800,
        crc32: 0x2EA7CC3F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.h5",
        size: 0x800,
        crc32: 0x0511FCEA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.e5",
        size: 0x800,
        crc32: 0xF5A627CD,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "snatch11.bin",
        size: 0x800,
        crc32: 0x330230A5,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static NMOUSEB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "naumouse.a4",
        size: 0x100,
        crc32: 0xD8772167,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static NMOUSEB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static NMOUSEB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NMOUSEB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: NMOUSEB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: NMOUSEB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: NMOUSEB_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `nmouseb`.
pub static NMOUSEB_DESC: RomSetDesc = RomSetDesc {
    shortname: "nmouseb",
    parent: Some("nmouse"),
    bios: None,
    description: "Naughty Mouse (set 2)",
    year: "1981",
    manufacturer: "Amenip Nova Games Ltd.",
    driver_id: "pacman_ext",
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
    regions: NMOUSEB_REGIONS,
};

static NUMCRASH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "nc-1.6e",
        size: 0x800,
        crc32: 0xC85A79BA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nc-5.6k",
        size: 0x800,
        crc32: 0x20E6C64D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nc-2.6f",
        size: 0x800,
        crc32: 0xA9D50002,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nc-6.6m",
        size: 0x800,
        crc32: 0x7B8DE692,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nc-3.6h",
        size: 0x800,
        crc32: 0xE47F7CF3,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nc-4.6j",
        size: 0x800,
        crc32: 0xD9DEE8CD,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nc-7.6n",
        size: 0x1000,
        crc32: 0x440C67E4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nc-8.6p",
        size: 0x1000,
        crc32: 0x7DABB3E5,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];
static NUMCRASH_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "nc-9.5e",
        size: 0x800,
        crc32: 0x6A30B507,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nc-11.5h",
        size: 0x800,
        crc32: 0x5F54D8E6,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nc-10.5f",
        size: 0x800,
        crc32: 0xBDD352DB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nc-12.5j",
        size: 0x800,
        crc32: 0xB104A8A9,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static NUMCRASH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7051p1.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7052.4a",
        size: 0x100,
        crc32: 0x2BC5D339,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static NUMCRASH_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7611p3.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7611p2.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static NUMCRASH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NUMCRASH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: NUMCRASH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: NUMCRASH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: NUMCRASH_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `numcrash`.
pub static NUMCRASH_DESC: RomSetDesc = RomSetDesc {
    shortname: "numcrash",
    parent: None,
    bios: None,
    description: "Number Crash",
    year: "1983",
    manufacturer: "Hanshin Goraku / Peni",
    driver_id: "pacman_ext",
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
    regions: NUMCRASH_REGIONS,
};

static PACGAL2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pmg1.bin",
        size: 0x800,
        crc32: 0x8167FFFC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pmg5.bin",
        size: 0x800,
        crc32: 0x618BD9B3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pmg2.bin",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pmg6.bin",
        size: 0x800,
        crc32: 0x4F91D245,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pmg3.bin",
        size: 0x800,
        crc32: 0xD0F20748,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pmg7.bin",
        size: 0x800,
        crc32: 0xA948CE83,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pmg4.bin",
        size: 0x800,
        crc32: 0x4C842DA6,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pmg8.bin",
        size: 0x800,
        crc32: 0x022764DC,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u5.bin",
        size: 0x800,
        crc32: 0xF45FBBCD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u6a.bin",
        size: 0x1000,
        crc32: 0x3FDCB271,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u7a.bin",
        size: 0x1000,
        crc32: 0x5FAFEC7C,
        offset: 0xB000,
        flags: RomFlags::NONE,
    },
];
static PACGAL2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pmg9.bin",
        size: 0x800,
        crc32: 0x93933D1D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pmg11.bin",
        size: 0x800,
        crc32: 0x7409FBEC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pmg10.bin",
        size: 0x800,
        crc32: 0x22B0188A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pmg12.bin",
        size: 0x800,
        crc32: 0x50C7477D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static PACGAL2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PACGAL2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PACGAL2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: PACGAL2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACGAL2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACGAL2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACGAL2_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pacgal2`.
pub static PACGAL2_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacgal2",
    parent: Some("mspacman"),
    bios: None,
    description: "Pac-Gal (set 2)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: PACGAL2_REGIONS,
};

static PACMANSP_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1.bin",
    size: 0x8000,
    crc32: 0xF2404B4D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PACMANSP_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x4000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x4000 },
];
static PACMANSP_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "2.bin",
    size: 0x2000,
    crc32: 0x7A75B696,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PACMANSP_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x800, dst_off: 0x1000, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1800, dst_off: 0x1800, len: 0x800 },
];
static PACMANSP_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PACMANSP_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PACMANSP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: PACMANSP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANSP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACMANSP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACMANSP_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pacmansp`.
pub static PACMANSP_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmansp",
    parent: Some("puckman"),
    bios: None,
    description: "Puck Man (Spanish, 'Made in Greece' bootleg)",
    year: "198?",
    manufacturer: "bootleg (Video Game SA)",
    driver_id: "pacman_ext",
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
    regions: PACMANSP_REGIONS,
};

static PACPLUS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacplus.6e",
        size: 0x1000,
        crc32: 0xD611EF68,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacplus.6f",
        size: 0x1000,
        crc32: 0xC7207556,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacplus.6h",
        size: 0x1000,
        crc32: 0xAE379430,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacplus.6j",
        size: 0x1000,
        crc32: 0x5A6DFF7B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static PACPLUS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacplus.5e",
        size: 0x1000,
        crc32: 0x022C35DA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacplus.5f",
        size: 0x1000,
        crc32: 0x4DE65CDD,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static PACPLUS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacplus.7f",
        size: 0x20,
        crc32: 0x063DD53A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacplus.4a",
        size: 0x100,
        crc32: 0xE271A166,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PACPLUS_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PACPLUS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACPLUS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACPLUS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACPLUS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACPLUS_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pacplus`.
pub static PACPLUS_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacplus",
    parent: None,
    bios: None,
    description: "Pac-Man Plus",
    year: "1982",
    manufacturer: "Namco (Midway license)",
    driver_id: "pacman_ext",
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
    regions: PACPLUS_REGIONS,
};

static PAINTER_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pain1.6e",
        size: 0x1000,
        crc32: 0xFB2EB6DC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pain2.6f",
        size: 0x1000,
        crc32: 0x39F92FB0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pain3.6h",
        size: 0x1000,
        crc32: 0xF80435B1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pain4-pennello2.6j",
        size: 0x1000,
        crc32: 0x0CB678DC,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static PAINTER_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pain5.5e",
        size: 0x1000,
        crc32: 0xBD819AFC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pain6.5f",
        size: 0x1000,
        crc32: 0x014E5ED3,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
];
static PAINTER_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mb7051.7f",
        size: 0x20,
        crc32: 0xFF344446,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n82s129n.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PAINTER_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mb7052.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mb7052.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PAINTER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PAINTER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PAINTER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PAINTER_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PAINTER_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `painter`.
pub static PAINTER_DESC: RomSetDesc = RomSetDesc {
    shortname: "painter",
    parent: Some("crush"),
    bios: None,
    description: "Painter (hack of Crush Roller)",
    year: "1984",
    manufacturer: "hack (Monshine Ent. Co.)",
    driver_id: "pacman_ext",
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
    regions: PAINTER_REGIONS,
};

static PAINTRLR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "paintrlr.1",
        size: 0x800,
        crc32: 0x556D20B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "paintrlr.5",
        size: 0x800,
        crc32: 0x4598A965,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "paintrlr.2",
        size: 0x800,
        crc32: 0x2DA29C81,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "paintrlr.6",
        size: 0x800,
        crc32: 0x1F561C54,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "paintrlr.3",
        size: 0x800,
        crc32: 0xE695B785,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "paintrlr.7",
        size: 0x800,
        crc32: 0x00E6EEC0,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "paintrlr.4",
        size: 0x800,
        crc32: 0x0FD5884B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "paintrlr.8",
        size: 0x800,
        crc32: 0x4900114A,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static PAINTRLR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "tpa", size: 0x800, crc32: 0xC7617198, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mbrush.5h",
        size: 0x800,
        crc32: 0xC15B6967,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mbrush.5f",
        size: 0x800,
        crc32: 0xD5BC5CB8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "tpd", size: 0x800, crc32: 0xD35D1CAF, offset: 0x1800, flags: RomFlags::NONE },
];
static PAINTRLR_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2s140.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PAINTRLR_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PAINTRLR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PAINTRLR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PAINTRLR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PAINTRLR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PAINTRLR_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `paintrlr`.
pub static PAINTRLR_DESC: RomSetDesc = RomSetDesc {
    shortname: "paintrlr",
    parent: Some("crush"),
    bios: None,
    description: "Paint Roller (bootleg of Crush Roller)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: PAINTRLR_REGIONS,
};

static PENGOJPM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pengo5.bin",
        size: 0x1000,
        crc32: 0x7458F816,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengo1.bin",
        size: 0x1000,
        crc32: 0x1519D59B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengo2.bin",
        size: 0x1000,
        crc32: 0x1B90C32C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengo3.bin",
        size: 0x1000,
        crc32: 0xAFF4FBA1,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengo4.bin",
        size: 0x1000,
        crc32: 0x1628EB6D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PENGOJPM_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x800, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x800, dst_off: 0x0, len: 0x800 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1000, dst_off: 0x4000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2000, dst_off: 0x5000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3000, dst_off: 0x6000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x7000, len: 0x1000 },
];
static PENGOJPM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pengoa.bin",
        size: 0x800,
        crc32: 0xAD88978A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengoc.bin",
        size: 0x800,
        crc32: 0xCB208B9F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengob.bin",
        size: 0x800,
        crc32: 0xBAE319A3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengod.bin",
        size: 0x800,
        crc32: 0x5A5190E8,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static PENGOJPM_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr1634.88",
        size: 0x400,
        crc32: 0x766B139B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PENGOJPM_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PENGOJPM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x5000,
        fill_byte: 0x00,
        entries: PENGOJPM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PENGOJPM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENGOJPM_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGOJPM_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pengojpm`.
pub static PENGOJPM_DESC: RomSetDesc = RomSetDesc {
    shortname: "pengojpm",
    parent: Some("pengo"),
    bios: None,
    description: "Pengo (bootleg on Pac-Man hardware, set 1)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: PENGOJPM_REGIONS,
};

static PENGOMC1_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pengomc_01.a5",
        size: 0x1000,
        crc32: 0xEA415EDE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc_02.a4",
        size: 0x1000,
        crc32: 0xDFE9640E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc_03.a3",
        size: 0x1000,
        crc32: 0x0AC08AE4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc_04.a2",
        size: 0x1000,
        crc32: 0x1717A7D9,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc_05.a1",
        size: 0x1000,
        crc32: 0xCB6EB19C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PENGOMC1_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x4000, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x200, dst_off: 0x200, len: 0xE00 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1000, dst_off: 0x0, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1200, dst_off: 0x4200, len: 0xE00 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2000, dst_off: 0x5000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3000, dst_off: 0x6000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x7000, len: 0x1000 },
];
static PENGOMC1_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pengomc_09.e6",
        size: 0x800,
        crc32: 0xAD88978A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc_11.h6",
        size: 0x800,
        crc32: 0xCB208B9F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc_10.f6",
        size: 0x800,
        crc32: 0xBAE319A3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc_12.k6",
        size: 0x800,
        crc32: 0x5A5190E8,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static PENGOMC1_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.8h",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.4a",
        size: 0x100,
        crc32: 0xEF283BE2,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static PENGOMC1_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129.1m",
        size: 0x100,
        crc32: 0x3CB61034,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.3m",
        size: 0x100,
        crc32: 0x822FE878,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PENGOMC1_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s135.a6",
    size: 0x100,
    crc32: 0xB3628535,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PENGOMC1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x5000,
        fill_byte: 0x00,
        entries: PENGOMC1_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PENGOMC1_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENGOMC1_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGOMC1_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "nvs",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGOMC1_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `pengomc1`.
pub static PENGOMC1_DESC: RomSetDesc = RomSetDesc {
    shortname: "pengomc1",
    parent: Some("pengo"),
    bios: None,
    description: "Pengo (Marti Colls bootleg on Pac-Man hardware, set 1)",
    year: "1982",
    manufacturer: "bootleg (Marti Colls)",
    driver_id: "pacman_ext",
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
    regions: PENGOMC1_REGIONS,
};

static PENGOMC2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pengomc2_02.bin",
        size: 0x1000,
        crc32: 0x41DCCC7C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc2_01.bin",
        size: 0x1000,
        crc32: 0x4EBC5A8B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc2_03.bin",
        size: 0x1000,
        crc32: 0x1B90C32C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc2_04.bin",
        size: 0x1000,
        crc32: 0xAFF4FBA1,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc2_05.bin",
        size: 0x1000,
        crc32: 0x1628EB6D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static PENGOMC2_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x200, dst_off: 0x4200, len: 0xE00 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1000, dst_off: 0x4000, len: 0x200 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1200, dst_off: 0x200, len: 0xE00 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2000, dst_off: 0x5000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3000, dst_off: 0x6000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x7000, len: 0x1000 },
];
static PENGOMC2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pengomc_09.bin",
        size: 0x800,
        crc32: 0xAD88978A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc_11.bin",
        size: 0x800,
        crc32: 0xCB208B9F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc_10.bin",
        size: 0x800,
        crc32: 0xBAE319A3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengomc_12.bin",
        size: 0x800,
        crc32: 0x5A5190E8,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static PENGOMC2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pr1634.88",
        size: 0x400,
        crc32: 0x766B139B,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static PENGOMC2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];
static PENGOMC2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x5000,
        fill_byte: 0x00,
        entries: PENGOMC2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PENGOMC2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENGOMC2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGOMC2_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pengomc2`.
pub static PENGOMC2_DESC: RomSetDesc = RomSetDesc {
    shortname: "pengomc2",
    parent: Some("pengo"),
    bios: None,
    description: "Pengo (Marti Colls bootleg on Pac-Man hardware, set 2)",
    year: "1982",
    manufacturer: "bootleg (Marti Colls)",
    driver_id: "pacman_ext",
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
    regions: PENGOMC2_REGIONS,
};

static PENGOPAC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pengopac.0",
        size: 0x800,
        crc32: 0x56F1718B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengopac.1",
        size: 0x800,
        crc32: 0x013D450E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengopac.4",
        size: 0x1000,
        crc32: 0x1519D59B,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengopac.5",
        size: 0x1000,
        crc32: 0x1B90C32C,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengopac.6",
        size: 0x2000,
        crc32: 0x8D2994EE,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];
static PENGOPAC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pengopac.5e",
        size: 0x800,
        crc32: 0xAD88978A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengopac.5f",
        size: 0x800,
        crc32: 0xCB208B9F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengopac.5h",
        size: 0x800,
        crc32: 0xBAE319A3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengopac.5j",
        size: 0x800,
        crc32: 0x5A5190E8,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static PENGOPAC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pengopac.4a",
        size: 0x100,
        crc32: 0xEF283BE2,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PENGOPAC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PENGOPAC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PENGOPAC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PENGOPAC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PENGOPAC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PENGOPAC_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pengopac`.
pub static PENGOPAC_DESC: RomSetDesc = RomSetDesc {
    shortname: "pengopac",
    parent: Some("pengo"),
    bios: None,
    description: "Pengo (bootleg on Pac-Man hardware, set 2)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman_ext",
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
    regions: PENGOPAC_REGIONS,
};

static PINGUINOS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pg0_2732.bin",
        size: 0x1000,
        crc32: 0x1A79436C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pg4_2732.bin",
        size: 0x1000,
        crc32: 0x6210C06F,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pg5_2732.bin",
        size: 0x1000,
        crc32: 0x7C83D678,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pg6_2732.bin",
        size: 0x1000,
        crc32: 0xAE646D36,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pg7_2732.bin",
        size: 0x1000,
        crc32: 0x1628EB6D,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];
static PINGUINOS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pg9_mb8516.e6",
        size: 0x800,
        crc32: 0xAD88978A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pg11.h6",
        size: 0x800,
        crc32: 0xCEE7CB9A,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pg10_mb8516.f6",
        size: 0x800,
        crc32: 0xBAE319A3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pg12_2716.j6",
        size: 0x800,
        crc32: 0x5A5190E8,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static PINGUINOS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1633.78",
        size: 0x20,
        crc32: 0x3A5844EC,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pengopac.4a",
        size: 0x100,
        crc32: 0xEF283BE2,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static PINGUINOS_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];
static PINGUINOS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PINGUINOS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PINGUINOS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x420,
        fill_byte: 0x00,
        entries: PINGUINOS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PINGUINOS_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `pinguinos`.
pub static PINGUINOS_DESC: RomSetDesc = RomSetDesc {
    shortname: "pinguinos",
    parent: Some("pengo"),
    bios: None,
    description: "Pinguinos (Spanish bootleg on Pac-Man hardware)",
    year: "1982",
    manufacturer: "bootleg (Aincar)",
    driver_id: "pacman_ext",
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
    regions: PINGUINOS_REGIONS,
};

static PIRANHA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pir1.7e",
        size: 0x800,
        crc32: 0x69A3E6EA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir5.6e",
        size: 0x800,
        crc32: 0x245E753F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir2.7f",
        size: 0x800,
        crc32: 0x62CB6954,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir6.6f",
        size: 0x800,
        crc32: 0xCB0700BC,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir3.7h",
        size: 0x800,
        crc32: 0x843FBFE5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir7.6h",
        size: 0x800,
        crc32: 0x73084D5E,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir4.7j",
        size: 0x800,
        crc32: 0x4CDF6704,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir8.6j",
        size: 0x800,
        crc32: 0xB86FEDB3,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static PIRANHA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pir9.5e",
        size: 0x800,
        crc32: 0x0F19EB28,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir11.5h",
        size: 0x800,
        crc32: 0x5F8BDABE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir10.5f",
        size: 0x800,
        crc32: 0xD19399FB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir12.5j",
        size: 0x800,
        crc32: 0xCFB4403D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static PIRANHA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "piranha.4a",
        size: 0x100,
        crc32: 0x08C9447B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PIRANHA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PIRANHA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PIRANHA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PIRANHA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PIRANHA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PIRANHA_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `piranha`.
pub static PIRANHA_DESC: RomSetDesc = RomSetDesc {
    shortname: "piranha",
    parent: Some("puckman"),
    bios: None,
    description: "Piranha",
    year: "1981",
    manufacturer: "GL (US Billiards license)",
    driver_id: "pacman_ext",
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
    regions: PIRANHA_REGIONS,
};

static PIRANHAO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p1.7e", size: 0x800, crc32: 0xC6CE1BFC, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p5.6e",
        size: 0x800,
        crc32: 0xA2655A33,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir2.7f",
        size: 0x800,
        crc32: 0x62CB6954,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir6.6f",
        size: 0x800,
        crc32: 0xCB0700BC,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir3.7h",
        size: 0x800,
        crc32: 0x843FBFE5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pir7.6h",
        size: 0x800,
        crc32: 0x73084D5E,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p4.7j",
        size: 0x800,
        crc32: 0x9363A4D1,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p8.6j",
        size: 0x800,
        crc32: 0x2769979C,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static PIRANHAO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p9.5e", size: 0x800, crc32: 0x94EB7563, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p11.5h",
        size: 0x800,
        crc32: 0xA3606973,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p10.5f",
        size: 0x800,
        crc32: 0x84165A2C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p12.5j",
        size: 0x800,
        crc32: 0x2699BA9E,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static PIRANHAO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "piranha.4a",
        size: 0x100,
        crc32: 0x08C9447B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PIRANHAO_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PIRANHAO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PIRANHAO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PIRANHAO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PIRANHAO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PIRANHAO_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `piranhao`.
pub static PIRANHAO_DESC: RomSetDesc = RomSetDesc {
    shortname: "piranhao",
    parent: Some("puckman"),
    bios: None,
    description: "Piranha (older)",
    year: "1981",
    manufacturer: "GL (US Billiards license)",
    driver_id: "pacman_ext",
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
    regions: PIRANHAO_REGIONS,
};

static PONPOKO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ppokoj1.bin",
        size: 0x1000,
        crc32: 0xFFA3C004,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppokoj2.bin",
        size: 0x1000,
        crc32: 0x4A496866,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppokoj3.bin",
        size: 0x1000,
        crc32: 0x17DA6CA3,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppokoj4.bin",
        size: 0x1000,
        crc32: 0x9D39A565,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko5.bin",
        size: 0x1000,
        crc32: 0x54CA3D7D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko6.bin",
        size: 0x1000,
        crc32: 0x3055C7E0,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko7.bin",
        size: 0x1000,
        crc32: 0x3CBE47CA,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppokoj8.bin",
        size: 0x1000,
        crc32: 0x04B63FC6,
        offset: 0xB000,
        flags: RomFlags::NONE,
    },
];
static PONPOKO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ppoko9.bin",
        size: 0x1000,
        crc32: 0xB73E1A06,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko10.bin",
        size: 0x1000,
        crc32: 0x62069B5D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static PONPOKO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PONPOKO_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PONPOKO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PONPOKO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PONPOKO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PONPOKO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PONPOKO_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `ponpoko`.
pub static PONPOKO_DESC: RomSetDesc = RomSetDesc {
    shortname: "ponpoko",
    parent: None,
    bios: None,
    description: "Ponpoko",
    year: "1982",
    manufacturer: "Sigma Enterprises Inc.",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PONPOKO_REGIONS,
};

static PONPOKOV_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ppoko1.bin",
        size: 0x1000,
        crc32: 0x49077667,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko2.bin",
        size: 0x1000,
        crc32: 0x5101781A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko3.bin",
        size: 0x1000,
        crc32: 0xD790ED22,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko4.bin",
        size: 0x1000,
        crc32: 0x4E449069,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko5.bin",
        size: 0x1000,
        crc32: 0x54CA3D7D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko6.bin",
        size: 0x1000,
        crc32: 0x3055C7E0,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko7.bin",
        size: 0x1000,
        crc32: 0x3CBE47CA,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko8.bin",
        size: 0x1000,
        crc32: 0xB39BE27D,
        offset: 0xB000,
        flags: RomFlags::NONE,
    },
];
static PONPOKOV_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ppoko9.bin",
        size: 0x1000,
        crc32: 0xB73E1A06,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppoko10.bin",
        size: 0x1000,
        crc32: 0x62069B5D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static PONPOKOV_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static PONPOKOV_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static PONPOKOV_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PONPOKOV_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PONPOKOV_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PONPOKOV_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PONPOKOV_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `ponpokov`.
pub static PONPOKOV_DESC: RomSetDesc = RomSetDesc {
    shortname: "ponpokov",
    parent: Some("ponpoko"),
    bios: None,
    description: "Ponpoko (Venture Line)",
    year: "1982",
    manufacturer: "Sigma Enterprises Inc. (Venture Line license)",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PONPOKOV_REGIONS,
};

static PORKY_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "pp", size: 0x4000, crc32: 0x00592624, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "ps", size: 0x4000, crc32: 0x2EFB9861, offset: 0x4000, flags: RomFlags::NONE },
];
static PORKY_PLAN_MAINCPU_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x2000, dst_off: 0x4000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x3000, dst_off: 0x6000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x4000, dst_off: 0x8000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x5000, dst_off: 0xA000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x6000, dst_off: 0xC000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_maincpu", src_off: 0x7000, dst_off: 0xE000, len: 0x1000 },
];
static PORKY_REG_1_ENTRIES: &[RomEntry] =
    &[RomEntry { name: "pc", size: 0x4000, crc32: 0xA20E3D39, offset: 0x0, flags: RomFlags::NONE }];
static PORKY_PLAN_GFX1_OPS: &[RomOp] = &[
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x0, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x2000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x1000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x3000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x0, dst_off: 0x4000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x1000, dst_off: 0x6000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x2000, dst_off: 0x5000, len: 0x1000 },
    RomOp::Copy { src_region: "raw_gfx1", src_off: 0x3000, dst_off: 0x7000, len: 0x1000 },
];
static PORKY_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7f", size: 0x20, crc32: 0x98BCE7CC, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "4a", size: 0x100, crc32: 0x30FE0266, offset: 0x20, flags: RomFlags::NONE },
];
static PORKY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "raw_maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: PORKY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "raw_gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: PORKY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PORKY_REG_2_ENTRIES,
    },
];
/// ROM set descriptor for `porky`.
pub static PORKY_DESC: RomSetDesc = RomSetDesc {
    shortname: "porky",
    parent: None,
    bios: None,
    description: "Porky",
    year: "1985",
    manufacturer: "Shinkai Inc. (Magic Electronics Inc. license)",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PORKY_REGIONS,
};

static ROCKTRV2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.aux", size: 0x4000, crc32: 0xD182947B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.aux",
        size: 0x2000,
        crc32: 0x27A7461D,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];
static ROCKTRV2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5e.cpu",
        size: 0x1000,
        crc32: 0x0A6CC43B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5e.cpu",
        size: 0x1000,
        crc32: 0x0A6CC43B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static ROCKTRV2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7f.cpu", size: 0x20, crc32: 0x7549A947, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "4a.cpu",
        size: 0x100,
        crc32: 0xDDD5D88E,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static ROCKTRV2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static ROCKTRV2_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "3.aux", size: 0x4000, crc32: 0x5B117CA6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "4.aux",
        size: 0x4000,
        crc32: 0x81BFD4C3,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.aux",
        size: 0x4000,
        crc32: 0xE976423C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.aux",
        size: 0x4000,
        crc32: 0x425946BF,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.aux",
        size: 0x4000,
        crc32: 0x7056FC8F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.aux",
        size: 0x4000,
        crc32: 0x8B86464F,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.aux",
        size: 0x4000,
        crc32: 0x17D8EBA4,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.aux",
        size: 0x4000,
        crc32: 0x398C8EB4,
        offset: 0x1C000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.aux",
        size: 0x4000,
        crc32: 0x7F376424,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.aux",
        size: 0x4000,
        crc32: 0x8D5BBF81,
        offset: 0x24000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "13.aux",
        size: 0x4000,
        crc32: 0x99FE2C21,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.aux",
        size: 0x4000,
        crc32: 0xDF4CF5E7,
        offset: 0x2C000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.aux",
        size: 0x4000,
        crc32: 0x2A32DE26,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.aux",
        size: 0x4000,
        crc32: 0xFCD42187,
        offset: 0x34000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.aux",
        size: 0x4000,
        crc32: 0x24D5C388,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "18.aux",
        size: 0x4000,
        crc32: 0xFEB195FD,
        offset: 0x3C000,
        flags: RomFlags::NONE,
    },
];
static ROCKTRV2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROCKTRV2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ROCKTRV2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: ROCKTRV2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: ROCKTRV2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROCKTRV2_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `rocktrv2`.
pub static ROCKTRV2_DESC: RomSetDesc = RomSetDesc {
    shortname: "rocktrv2",
    parent: None,
    bios: None,
    description: "MTV Rock-N-Roll Trivia (Part 2)",
    year: "1986",
    manufacturer: "Triumph Software Inc.",
    driver_id: "pacman_ext",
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
    regions: ROCKTRV2_REGIONS,
};

static SHOOTBUL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sb6e.cpu",
        size: 0x1000,
        crc32: 0x25DAA5E9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sb6f.cpu",
        size: 0x1000,
        crc32: 0x92144044,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sb6h.cpu",
        size: 0x1000,
        crc32: 0x43B7F99D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sb6j.cpu",
        size: 0x1000,
        crc32: 0xBC4D3BBF,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static SHOOTBUL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sb5e.cpu",
        size: 0x1000,
        crc32: 0x07C6C5AA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sb5f.cpu",
        size: 0x1000,
        crc32: 0xEAEC6837,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static SHOOTBUL_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7f.rom", size: 0x20, crc32: 0xEC578B98, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "4a.rom",
        size: 0x100,
        crc32: 0x81A6B30F,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static SHOOTBUL_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static SHOOTBUL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SHOOTBUL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SHOOTBUL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: SHOOTBUL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: SHOOTBUL_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `shootbul`.
pub static SHOOTBUL_DESC: RomSetDesc = RomSetDesc {
    shortname: "shootbul",
    parent: None,
    bios: None,
    description: "Shoot the Bull",
    year: "1985",
    manufacturer: "Bally Midway",
    driver_id: "pacman_ext",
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
    regions: SHOOTBUL_REGIONS,
};

static SPRGLBPG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ic8.1", size: 0x1000, crc32: 0xA2DF2073, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic7.2",
        size: 0x1000,
        crc32: 0x3D2C22D9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic15.3",
        size: 0x1000,
        crc32: 0xA252047F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic14.4",
        size: 0x1000,
        crc32: 0x7EFA81F1,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static SPRGLBPG_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ic92.5",
    size: 0x2000,
    crc32: 0xE54F484D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SPRGLBPG_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic78.prm",
        size: 0x20,
        crc32: 0x1F617527,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic88.prm",
        size: 0x100,
        crc32: 0x28FAA769,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static SPRGLBPG_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic51.prm",
        size: 0x100,
        crc32: 0xC29DEA27,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic70.prm",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static SPRGLBPG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SPRGLBPG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SPRGLBPG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: SPRGLBPG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: SPRGLBPG_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `sprglbpg`.
pub static SPRGLBPG_DESC: RomSetDesc = RomSetDesc {
    shortname: "sprglbpg",
    parent: Some("theglobp"),
    bios: None,
    description: "Super Glob (Pac-Man hardware, German bootleg)",
    year: "1984",
    manufacturer: "bootleg (Software Labor)",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPRGLBPG_REGIONS,
};

static SPRGLOBP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u 2 the glob pg02284 eagle.u2",
        size: 0x2000,
        crc32: 0x829D0BEA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u 3 the glob pg02284 eagle.u3",
        size: 0x2000,
        crc32: 0x31DE6628,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static SPRGLOBP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5e_2532.dat",
        size: 0x1000,
        crc32: 0x1AA16109,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5f_2532.dat",
        size: 0x1000,
        crc32: 0xAFE72A89,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static SPRGLOBP_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7 f the glob.7f",
        size: 0x20,
        crc32: 0x1F617527,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4 a the glob.4a",
        size: 0x100,
        crc32: 0x28FAA769,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static SPRGLOBP_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static SPRGLOBP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SPRGLOBP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SPRGLOBP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: SPRGLOBP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: SPRGLOBP_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `sprglobp`.
pub static SPRGLOBP_DESC: RomSetDesc = RomSetDesc {
    shortname: "sprglobp",
    parent: Some("theglobp"),
    bios: None,
    description: "Super Glob (Pac-Man hardware)",
    year: "1983",
    manufacturer: "Epos Corporation",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPRGLOBP_REGIONS,
};

static SPRGLOBP2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x1000, crc32: 0xAC5BD172, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x1000,
        crc32: 0x35C7FCF1,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x1000,
        crc32: 0xC10AAE4B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x1000,
        crc32: 0xB8FD4EB2,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static SPRGLOBP2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5,bin", size: 0x1000, crc32: 0x1AA16109, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6.bin",
        size: 0x1000,
        crc32: 0xAFE72A89,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static SPRGLOBP2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7 f the glob.7f",
        size: 0x20,
        crc32: 0x1F617527,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "4 a the glob.4a",
        size: 0x100,
        crc32: 0x28FAA769,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];
static SPRGLOBP2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];
static SPRGLOBP2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SPRGLOBP2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SPRGLOBP2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: SPRGLOBP2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: SPRGLOBP2_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `sprglobp2`.
pub static SPRGLOBP2_DESC: RomSetDesc = RomSetDesc {
    shortname: "sprglobp2",
    parent: Some("theglobp"),
    bios: None,
    description: "Super Glob (Pac-Man hardware, bootleg)",
    year: "1985",
    manufacturer: "bootleg (Elsys Software)",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPRGLOBP2_REGIONS,
};

static SUPERABC_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "superabc.u14",
    size: 0x80000,
    crc32: 0xA560EFE6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SUPERABC_REG_1_ENTRIES: &[RomEntry] = &[];
static SUPERABC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "char5e5f.u1",
    size: 0x20000,
    crc32: 0x45CAACE0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SUPERABC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x3A188666,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.4a",
        size: 0x100,
        crc32: 0x4382C049,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static SUPERABC_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static SUPERABC_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.u18",
    size: 0x20,
    crc32: 0x23B2863C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SUPERABC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SUPERABC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SUPERABC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SUPERABC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: SUPERABC_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: SUPERABC_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "unknown",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SUPERABC_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `superabc`.
pub static SUPERABC_DESC: RomSetDesc = RomSetDesc {
    shortname: "superabc",
    parent: None,
    bios: None,
    description: "Super ABC (Pac-Man multigame kit, Sep. 03 1999)",
    year: "1999",
    manufacturer: "hack (Two-Bit Score)",
    driver_id: "pacman_ext",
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
    regions: SUPERABC_REGIONS,
};

static SUPERABCO_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "superabco.u14",
    size: 0x80000,
    crc32: 0x62565AD8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SUPERABCO_REG_1_ENTRIES: &[RomEntry] = &[];
static SUPERABCO_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "char5e5f.u1",
    size: 0x20000,
    crc32: 0x45CAACE0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SUPERABCO_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x3A188666,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.4a",
        size: 0x100,
        crc32: 0x4382C049,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static SUPERABCO_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static SUPERABCO_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.u18",
    size: 0x20,
    crc32: 0x23B2863C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SUPERABCO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SUPERABCO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SUPERABCO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SUPERABCO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: SUPERABCO_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: SUPERABCO_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "unknown",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SUPERABCO_REG_5_ENTRIES,
    },
];
/// ROM set descriptor for `superabco`.
pub static SUPERABCO_DESC: RomSetDesc = RomSetDesc {
    shortname: "superabco",
    parent: Some("superabc"),
    bios: None,
    description: "Super ABC (Pac-Man multigame kit, Mar. 08 1999)",
    year: "1999",
    manufacturer: "hack (Two-Bit Score)",
    driver_id: "pacman_ext",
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
    regions: SUPERABCO_REGIONS,
};

static THEGLOBME_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "globo_1-8_a.6e",
    size: 0x4000,
    crc32: 0x57252220,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static THEGLOBME_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "globo-10_b.5e",
        size: 0x800,
        crc32: 0x36408C76,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "globo-12_b.5h",
        size: 0x800,
        crc32: 0xB8BA069C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "globo-11_b.5f",
        size: 0x800,
        crc32: 0x890B8EBF,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "globo-13_b.5j",
        size: 0x800,
        crc32: 0x7C4456A4,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static THEGLOBME_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "n82s123an_a.7f",
        size: 0x20,
        crc32: 0x1F617527,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n82s129n_b.4a",
        size: 0x100,
        crc32: 0x28FAA769,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static THEGLOBME_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "63s141_b.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "63s141_b.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static THEGLOBME_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: THEGLOBME_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: THEGLOBME_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: THEGLOBME_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: THEGLOBME_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `theglobme`.
pub static THEGLOBME_DESC: RomSetDesc = RomSetDesc {
    shortname: "theglobme",
    parent: Some("theglobp"),
    bios: None,
    description: "The Glob (Pac-Man hardware, Magic Electronics)",
    year: "1983",
    manufacturer: "Epos Corporation (Magic Electronics Inc. license)",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEGLOBME_REGIONS,
};

static THEGLOBP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u 2 the glob pg02284 eagle.u2",
        size: 0x2000,
        crc32: 0x829D0BEA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u 3 the glob pg02284 eagle.u3",
        size: 0x2000,
        crc32: 0x31DE6628,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];
static THEGLOBP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5 e the glob pg02284 eagle.5e",
        size: 0x1000,
        crc32: 0x53688260,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5 f the glob pg02284 eagle.5f",
        size: 0x1000,
        crc32: 0x051F59C7,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static THEGLOBP_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7 f the glob.7f",
        size: 0x20,
        crc32: 0x1F617527,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4 a the glob.4a",
        size: 0x100,
        crc32: 0x28FAA769,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static THEGLOBP_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static THEGLOBP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: THEGLOBP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: THEGLOBP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: THEGLOBP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: THEGLOBP_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `theglobp`.
pub static THEGLOBP_DESC: RomSetDesc = RomSetDesc {
    shortname: "theglobp",
    parent: Some("suprglob"),
    bios: None,
    description: "The Glob (Pac-Man hardware, set 1)",
    year: "1983",
    manufacturer: "Epos Corporation",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEGLOBP_REGIONS,
};

static THEGLOBPA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1-2516.bin",
        size: 0x800,
        crc32: 0x760F4764,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2-2516.bin",
        size: 0x800,
        crc32: 0x7D556BC6,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3-2516.bin",
        size: 0x800,
        crc32: 0xCA9DAFCA,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4-2516.bin",
        size: 0x800,
        crc32: 0xFFF64F47,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5-2716.bin",
        size: 0x800,
        crc32: 0x3C352E0F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6-2716.bin",
        size: 0x800,
        crc32: 0x5A7BA8B0,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7-2716.bin",
        size: 0x800,
        crc32: 0x09F6B061,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8-2716.bin",
        size: 0x800,
        crc32: 0x192B6D61,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static THEGLOBPA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "9-2716.bin",
        size: 0x800,
        crc32: 0x36408C76,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11-2716.bin",
        size: 0x800,
        crc32: 0xB8BA069C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10-2716.bin",
        size: 0x800,
        crc32: 0xE0478B4E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12-2716.bin",
        size: 0x800,
        crc32: 0xFFB30CAF,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static THEGLOBPA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tbp18s030.8h",
        size: 0x20,
        crc32: 0x1F617527,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.4a",
        size: 0x100,
        crc32: 0x28FAA769,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static THEGLOBPA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "63s141.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "63s141.3m",
        size: 0x100,
        crc32: 0x2EE34ADE,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static THEGLOBPA_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "top-2716.bin",
    size: 0x800,
    crc32: 0x25E74CD5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static THEGLOBPA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: THEGLOBPA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: THEGLOBPA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: THEGLOBPA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: THEGLOBPA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "extra",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: THEGLOBPA_REG_4_ENTRIES,
    },
];
/// ROM set descriptor for `theglobpa`.
pub static THEGLOBPA_DESC: RomSetDesc = RomSetDesc {
    shortname: "theglobpa",
    parent: Some("theglobp"),
    bios: None,
    description: "The Glob (Pac-Man hardware, set 2)",
    year: "1983",
    manufacturer: "Epos Corporation",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEGLOBPA_REGIONS,
};

static TITANPAC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "t101.7e",
        size: 0x800,
        crc32: 0x5538C288,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t105.7e",
        size: 0x800,
        crc32: 0x095F5A5F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t102.7f",
        size: 0x800,
        crc32: 0x8117A6A2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t106.6f",
        size: 0x800,
        crc32: 0xCB0700BC,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t103.7h",
        size: 0x800,
        crc32: 0x060E514E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t107.6h",
        size: 0x800,
        crc32: 0x9209882A,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t104.7j",
        size: 0x800,
        crc32: 0x2C8C7299,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t108.6j",
        size: 0x800,
        crc32: 0xFF943D70,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];
static TITANPAC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "t109.5e",
        size: 0x800,
        crc32: 0x412E723E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t111.5h",
        size: 0x800,
        crc32: 0x87D28931,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t110.5f",
        size: 0x800,
        crc32: 0x3BE1601B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t112.5j",
        size: 0x800,
        crc32: 0xF773CB8B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static TITANPAC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "titan.4a",
        size: 0x100,
        crc32: 0xB67A0C10,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static TITANPAC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static TITANPAC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TITANPAC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: TITANPAC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: TITANPAC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: TITANPAC_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `titanpac`.
pub static TITANPAC_DESC: RomSetDesc = RomSetDesc {
    shortname: "titanpac",
    parent: Some("puckman"),
    bios: None,
    description: "Titan (hack of Pac-Man)",
    year: "1981",
    manufacturer: "hack (NSM)",
    driver_id: "pacman_ext",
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
    regions: TITANPAC_REGIONS,
};

static VANVAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "van-1.50",
        size: 0x1000,
        crc32: 0xCF1B2DF0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "van-2.51",
        size: 0x1000,
        crc32: 0xDF58E1CB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "van-3.52",
        size: 0x1000,
        crc32: 0x15571E24,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "van-4.53",
        size: 0x1000,
        crc32: 0xB724CBE0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "van-5.39",
        size: 0x1000,
        crc32: 0xDB67414C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static VANVAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "van-20.18",
        size: 0x1000,
        crc32: 0x60EFBE66,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "van-21.19",
        size: 0x1000,
        crc32: 0x5DD53723,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static VANVAN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6331-1.6",
        size: 0x20,
        crc32: 0xCE1D9503,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6301-1.37",
        size: 0x100,
        crc32: 0x4B803D9F,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static VANVAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: VANVAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: VANVAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: VANVAN_REG_2_ENTRIES,
    },
];
/// ROM set descriptor for `vanvan`.
pub static VANVAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "vanvan",
    parent: None,
    bios: None,
    description: "Van-Van Car",
    year: "1983",
    manufacturer: "Sanritsu",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: VANVAN_REGIONS,
};

static VANVANB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vv1.bin",
        size: 0x1000,
        crc32: 0xCF1B2DF0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vv2.bin",
        size: 0x1000,
        crc32: 0x80ECA6A5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vv3.bin",
        size: 0x1000,
        crc32: 0x15571E24,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vv4.bin",
        size: 0x1000,
        crc32: 0xB1F04006,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vv5.bin",
        size: 0x1000,
        crc32: 0xDB67414C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static VANVANB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vv20.bin",
        size: 0x1000,
        crc32: 0xEB56CB51,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vv21.bin",
        size: 0x1000,
        crc32: 0x5DD53723,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static VANVANB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6331-1.6",
        size: 0x20,
        crc32: 0xCE1D9503,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6301-1.37",
        size: 0x100,
        crc32: 0x4B803D9F,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static VANVANB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: VANVANB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: VANVANB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: VANVANB_REG_2_ENTRIES,
    },
];
/// ROM set descriptor for `vanvanb`.
pub static VANVANB_DESC: RomSetDesc = RomSetDesc {
    shortname: "vanvanb",
    parent: Some("vanvan"),
    bios: None,
    description: "Van-Van Car (Karateco, set 2)",
    year: "1983",
    manufacturer: "Sanritsu (Karateco license?)",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: VANVANB_REGIONS,
};

static VANVANK_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "van1.bin",
        size: 0x1000,
        crc32: 0x00F48295,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "van-2.51",
        size: 0x1000,
        crc32: 0xDF58E1CB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "van-3.52",
        size: 0x1000,
        crc32: 0x15571E24,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "van4.bin",
        size: 0x1000,
        crc32: 0xF8B37ED5,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "van5.bin",
        size: 0x1000,
        crc32: 0xB8C1E089,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static VANVANK_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "van-20.18",
        size: 0x1000,
        crc32: 0x60EFBE66,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "van-21.19",
        size: 0x1000,
        crc32: 0x5DD53723,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static VANVANK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6331-1.6",
        size: 0x20,
        crc32: 0xCE1D9503,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6301-1.37",
        size: 0x100,
        crc32: 0x4B803D9F,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];
static VANVANK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: VANVANK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: VANVANK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: VANVANK_REG_2_ENTRIES,
    },
];
/// ROM set descriptor for `vanvank`.
pub static VANVANK_DESC: RomSetDesc = RomSetDesc {
    shortname: "vanvank",
    parent: Some("vanvan"),
    bios: None,
    description: "Van-Van Car (Karateco, set 1)",
    year: "1983",
    manufacturer: "Sanritsu (Karateco license?)",
    driver_id: "pacman_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: VANVANK_REGIONS,
};

static WOODPECA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "0", size: 0x1000, crc32: 0xB5EE8BCA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "1", size: 0x1000, crc32: 0xC5EC2DE6, offset: 0x8000, flags: RomFlags::NONE },
    RomEntry { name: "2", size: 0x1000, crc32: 0x07EA534E, offset: 0x9000, flags: RomFlags::NONE },
    RomEntry { name: "3", size: 0x1000, crc32: 0xA3A3253A, offset: 0xA000, flags: RomFlags::NONE },
    RomEntry { name: "4", size: 0x1000, crc32: 0x6C50546B, offset: 0xB000, flags: RomFlags::NONE },
];
static WOODPECA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "10.5f", size: 0x1000, crc32: 0x0BF52102, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "11.5h",
        size: 0x1000,
        crc32: 0x0ED8DEF8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];
static WOODPECA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "pr.8h", size: 0x20, crc32: 0x2FC650BD, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "pr.4a", size: 0x100, crc32: 0xD8772167, offset: 0x20, flags: RomFlags::NONE },
];
static WOODPECA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "pr.1k", size: 0x100, crc32: 0xA9CC86BF, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "pr.3k",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static WOODPECA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: WOODPECA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: WOODPECA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: WOODPECA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: WOODPECA_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `woodpeca`.
pub static WOODPECA_DESC: RomSetDesc = RomSetDesc {
    shortname: "woodpeca",
    parent: Some("woodpeck"),
    bios: None,
    description: "Woodpecker (set 2)",
    year: "1981",
    manufacturer: "Amenip",
    driver_id: "pacman_ext",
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
    regions: WOODPECA_REGIONS,
};

static WOODPECK_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "f.bin", size: 0x1000, crc32: 0x37EA66CA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "i.bin",
        size: 0x1000,
        crc32: 0xCD115DBA,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "e.bin",
        size: 0x1000,
        crc32: 0xD40B2321,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g.bin",
        size: 0x1000,
        crc32: 0x024092F4,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h.bin",
        size: 0x1000,
        crc32: 0x18EF0FC8,
        offset: 0xB000,
        flags: RomFlags::NONE,
    },
];
static WOODPECK_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a.5e", size: 0x800, crc32: 0x15A87F62, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "c.5h", size: 0x800, crc32: 0xAB4ABD88, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "b.5f",
        size: 0x800,
        crc32: 0x5B9BA95B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d.5j",
        size: 0x800,
        crc32: 0xD7B80A45,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];
static WOODPECK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "pr.8h", size: 0x20, crc32: 0x2FC650BD, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "pr.4a", size: 0x100, crc32: 0xD8772167, offset: 0x20, flags: RomFlags::NONE },
];
static WOODPECK_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "pr.1k", size: 0x100, crc32: 0xA9CC86BF, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "pr.3k",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static WOODPECK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: WOODPECK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: WOODPECK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: WOODPECK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: WOODPECK_REG_3_ENTRIES,
    },
];
/// ROM set descriptor for `woodpeck`.
pub static WOODPECK_DESC: RomSetDesc = RomSetDesc {
    shortname: "woodpeck",
    parent: None,
    bios: None,
    description: "Woodpecker (set 1)",
    year: "1981",
    manufacturer: "Amenip (Palcom Queen River)",
    driver_id: "pacman_ext",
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
    regions: WOODPECK_REGIONS,
};

/// Static ROM region reassembly plans for special MAME directives.
pub static PACMAN_EXT_PLANS: &[RegionPlan] = &[
    RegionPlan {
        shortname: "8bpm",
        region: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: S_8BPM_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "8bpm",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: S_8BPM_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "clubpacm",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: CLUBPACM_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "clubpacma",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: CLUBPACMA_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "crush5",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: CRUSH5_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "crush5",
        region: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        ops: CRUSH5_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "crushrlf",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: CRUSHRLF_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "drivfrcp",
        region: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: DRIVFRCP_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "drivfrcp",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: DRIVFRCP_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mschamp",
        region: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        ops: MSCHAMP_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mschamps",
        region: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        ops: MSCHAMPS_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspackpls",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACKPLS_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmab3",
        region: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        ops: MSPACMAB3_PLAN_PROMS_OPS,
    },
    RegionPlan {
        shortname: "mspacmab3",
        region: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        ops: MSPACMAB3_PLAN_NAMCO_OPS,
    },
    RegionPlan {
        shortname: "mspacmab6",
        region: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        ops: MSPACMAB6_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbcc",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBCC_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbcc",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: MSPACMANBCC_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbco",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBCO_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbco",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: MSPACMANBCO_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbg",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBG_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbg",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: MSPACMANBG_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbg2",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBG2_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbg2",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: MSPACMANBG2_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbgc",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBGC_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbgc",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: MSPACMANBGC_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbgd",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBGD_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbgd",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: MSPACMANBGD_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbgf",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBGF_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbgf",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: MSPACMANBGF_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbhe",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBHE_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbhe",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: MSPACMANBHE_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbi",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBI_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbi",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: MSPACMANBI_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanblt",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBLT_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanblt",
        region: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        ops: MSPACMANBLT_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanblt2",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBLT2_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanblt2",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: MSPACMANBLT2_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanblt3",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBLT3_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanblt3",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: MSPACMANBLT3_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanblt4",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBLT4_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanblt4",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: MSPACMANBLT4_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbpl",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANBPL_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmanbpl",
        region: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        ops: MSPACMANBPL_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "mspacmanhnc",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMANHNC_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspacmbn",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACMBN_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspactwin",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACTWIN_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "mspactwina",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: MSPACTWINA_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "pacmansp",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: PACMANSP_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "pacmansp",
        region: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        ops: PACMANSP_PLAN_GFX1_OPS,
    },
    RegionPlan {
        shortname: "pengojpm",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: PENGOJPM_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "pengomc1",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: PENGOMC1_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "pengomc2",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: PENGOMC2_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "porky",
        region: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        ops: PORKY_PLAN_MAINCPU_OPS,
    },
    RegionPlan {
        shortname: "porky",
        region: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        ops: PORKY_PLAN_GFX1_OPS,
    },
];

/// All static ROM set descriptors in this manifest module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &S_8BPM_DESC,
    &ABSCAM_DESC,
    &ACITYA_DESC,
    &ALIBABA_DESC,
    &ALIBABAB_DESC,
    &BEASTFP_DESC,
    &BEASTFPA_DESC,
    &BIGBUCKS_DESC,
    &BIRDIY_DESC,
    &BWCASINO_DESC,
    &CANDORY_DESC,
    &CANNONBP_DESC,
    &CLUBPACM_DESC,
    &CLUBPACMA_DESC,
    &CRUSH_DESC,
    &CRUSH2_DESC,
    &CRUSH3_DESC,
    &CRUSH4_DESC,
    &CRUSH5_DESC,
    &CRUSHBL_DESC,
    &CRUSHBL2_DESC,
    &CRUSHBL3_DESC,
    &CRUSHRLF_DESC,
    &CRUSHS_DESC,
    &DREMSHPR_DESC,
    &DRIVFRCP_DESC,
    &EEEKKP_DESC,
    &EGGOR_DESC,
    &EYES_DESC,
    &EYES2_DESC,
    &EYESB_DESC,
    &EYESZAC_DESC,
    &EYESZACB_DESC,
    &GORKANS_DESC,
    &JUMPSHOT_DESC,
    &JUMPSHOTP_DESC,
    &KOROSUKE_DESC,
    &LIZWIZ_DESC,
    &MAKETRAX_DESC,
    &MAKETRXB_DESC,
    &MBRUSH_DESC,
    &MRTNT_DESC,
    &MSCHAMP_DESC,
    &MSCHAMPS_DESC,
    &MSPACII_DESC,
    &MSPACII2_DESC,
    &MSPACKPLS_DESC,
    &MSPACMAB3_DESC,
    &MSPACMAB5_DESC,
    &MSPACMAB6_DESC,
    &MSPACMANBCC_DESC,
    &MSPACMANBCO_DESC,
    &MSPACMANBG_DESC,
    &MSPACMANBG2_DESC,
    &MSPACMANBGC_DESC,
    &MSPACMANBGD_DESC,
    &MSPACMANBGF_DESC,
    &MSPACMANBHE_DESC,
    &MSPACMANBI_DESC,
    &MSPACMANBLT_DESC,
    &MSPACMANBLT2_DESC,
    &MSPACMANBLT3_DESC,
    &MSPACMANBLT4_DESC,
    &MSPACMANBPL_DESC,
    &MSPACMANCR_DESC,
    &MSPACMANHNC_DESC,
    &MSPACMBE_DESC,
    &MSPACMBN_DESC,
    &MSPACTWIN_DESC,
    &MSPACTWINA_DESC,
    &NMOUSE_DESC,
    &NMOUSEB_DESC,
    &NUMCRASH_DESC,
    &PACGAL2_DESC,
    &PACMANSP_DESC,
    &PACPLUS_DESC,
    &PAINTER_DESC,
    &PAINTRLR_DESC,
    &PENGOJPM_DESC,
    &PENGOMC1_DESC,
    &PENGOMC2_DESC,
    &PENGOPAC_DESC,
    &PINGUINOS_DESC,
    &PIRANHA_DESC,
    &PIRANHAO_DESC,
    &PONPOKO_DESC,
    &PONPOKOV_DESC,
    &PORKY_DESC,
    &ROCKTRV2_DESC,
    &SHOOTBUL_DESC,
    &SPRGLBPG_DESC,
    &SPRGLOBP_DESC,
    &SPRGLOBP2_DESC,
    &SUPERABC_DESC,
    &SUPERABCO_DESC,
    &THEGLOBME_DESC,
    &THEGLOBP_DESC,
    &THEGLOBPA_DESC,
    &TITANPAC_DESC,
    &VANVAN_DESC,
    &VANVANB_DESC,
    &VANVANK_DESC,
    &WOODPECA_DESC,
    &WOODPECK_DESC,
];
