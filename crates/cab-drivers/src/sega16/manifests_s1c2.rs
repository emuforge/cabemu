//! Auto-extracted Sega ROM manifests and unpacking recipes (manifests_s1c2.rs).
//!
//! Extracted from audited MAME `mame0289` (`src/mame/sega/`, BSD-3-Clause).

#![allow(clippy::unreadable_literal, clippy::too_many_lines)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use crate::sega16::rom_layout::{ChunkMode, RegionLayout, RegionOp, SegaGameMeta, SetRomLayout};

static E0: &[RomEntry] = &[
    RomEntry {
        name: "epr-5320b.129",
        size: 0x2000,
        crc32: 0x7AB72ECD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5321a.130",
        size: 0x2000,
        crc32: 0x38B99050,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5322a.131",
        size: 0x2000,
        crc32: 0x103A595B,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5323.132",
        size: 0x2000,
        crc32: 0x46AF0D58,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5324.133",
        size: 0x2000,
        crc32: 0x1E89EFE2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5325.134",
        size: 0x2000,
        crc32: 0xD6E379A1,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static O0: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x2000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x2000, dst_off: 0x2000, len: 0x2000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x4000, dst_off: 0x4000, len: 0x2000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x6000, dst_off: 0x6000, len: 0x2000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x2000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xA000, dst_off: 0xA000, len: 0x2000, mode: ChunkMode::Linear },
];
static E1: &[RomEntry] = &[RomEntry {
    name: "epr-5332.3",
    size: 0x2000,
    crc32: 0x7A72AB3D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O1: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x2000, mode: ChunkMode::Linear }];
static E2: &[RomEntry] = &[
    RomEntry {
        name: "epr-5331.82",
        size: 0x2000,
        crc32: 0x251D898F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5330.65",
        size: 0x2000,
        crc32: 0xEB048745,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5329.81",
        size: 0x2000,
        crc32: 0x3E8BCAED,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5328.64",
        size: 0x2000,
        crc32: 0x9ED7849F,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5327.80",
        size: 0x2000,
        crc32: 0x79E92CB1,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5326.63",
        size: 0x2000,
        crc32: 0xBA7E2B47,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E3: &[RomEntry] = &[
    RomEntry {
        name: "epr-5318.86",
        size: 0x4000,
        crc32: 0x6F2E1FD3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5319.93",
        size: 0x4000,
        crc32: 0xEBEE4999,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static O2: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x4000, dst_off: 0x4000, len: 0x4000, mode: ChunkMode::Linear },
];
static E4: &[RomEntry] = &[RomEntry {
    name: "pr-5317.106",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O3: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x100, mode: ChunkMode::Linear }];
static R0: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E0 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E1 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E2 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E3 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL0: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_STARJACK: RomSetDesc = RomSetDesc {
    shortname: "starjack",
    parent: None,
    bios: None,
    description: "Star Jacker (Sega)",
    year: "1983",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R0,
};
static LAY_STARJACK: SetRomLayout = SetRomLayout { shortname: "starjack", regions: RL0 };
static E5: &[RomEntry] = &[
    RomEntry {
        name: "star_jacker_a1_ic29.129",
        size: 0x2000,
        crc32: 0x59A22A1F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "star_jacker_a1_ic30.130",
        size: 0x2000,
        crc32: 0x7F4597DC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "star_jacker_a1_ic31.131",
        size: 0x2000,
        crc32: 0x6074C046,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "star_jacker_a1_ic32.132",
        size: 0x2000,
        crc32: 0x1C48A3FA,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "star_jacker_a1_ic33.133",
        size: 0x2000,
        crc32: 0x7598BD51,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "star_jacker_a1_ic34.134",
        size: 0x2000,
        crc32: 0xF66FA604,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E6: &[RomEntry] = &[RomEntry {
    name: "star_jacker_a1_ic3.3",
    size: 0x2000,
    crc32: 0x7A72AB3D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E7: &[RomEntry] = &[
    RomEntry {
        name: "star_jacker_a1_ic82.82",
        size: 0x2000,
        crc32: 0x251D898F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "star_jacker_a1_ic65.65",
        size: 0x2000,
        crc32: 0x0AB1893C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5456.81",
        size: 0x2000,
        crc32: 0x3E8BCAED,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5455.64",
        size: 0x2000,
        crc32: 0x7F628AE6,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5454.80",
        size: 0x2000,
        crc32: 0x79E92CB1,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5453.63",
        size: 0x2000,
        crc32: 0x5BCB253E,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E8: &[RomEntry] = &[
    RomEntry {
        name: "star_jacker_a1_ic86.86",
        size: 0x4000,
        crc32: 0x6F2E1FD3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5446.93",
        size: 0x4000,
        crc32: 0x07987244,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R1: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E5 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E6 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E7 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E8 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL1: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_STARJACKS: RomSetDesc = RomSetDesc {
    shortname: "starjacks",
    parent: Some("starjack"),
    bios: None,
    description: "Star Jacker (Stern Electronics)",
    year: "1983",
    manufacturer: "Sega (Stern Electronics license)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R1,
};
static LAY_STARJACKS: SetRomLayout = SetRomLayout { shortname: "starjacks", regions: RL1 };
static E9: &[RomEntry] = &[
    RomEntry {
        name: "epr5516a.129",
        size: 0x2000,
        crc32: 0x038C82DA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr5517a.130",
        size: 0x2000,
        crc32: 0x6930E1DE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5518.131",
        size: 0x2000,
        crc32: 0x2A370C99,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5519.132",
        size: 0x2000,
        crc32: 0x9D664A58,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5520.133",
        size: 0x2000,
        crc32: 0x208DFBDF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5521.134",
        size: 0x2000,
        crc32: 0xE7B8D87A,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E10: &[RomEntry] = &[RomEntry {
    name: "epr-5535.3",
    size: 0x2000,
    crc32: 0xCF4E4C45,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E11: &[RomEntry] = &[
    RomEntry {
        name: "epr-5527.82",
        size: 0x2000,
        crc32: 0xB2D616F1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5526.65",
        size: 0x2000,
        crc32: 0x8A8B33C2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5525.81",
        size: 0x2000,
        crc32: 0xE749C5EF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5524.64",
        size: 0x2000,
        crc32: 0x8B886952,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5523.80",
        size: 0x2000,
        crc32: 0xDEDE35D9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5522.63",
        size: 0x2000,
        crc32: 0x5E6D9DFF,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E12: &[RomEntry] = &[
    RomEntry {
        name: "epr-5514.86",
        size: 0x4000,
        crc32: 0xFCC0A88B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5515.93",
        size: 0x4000,
        crc32: 0x60908838,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R2: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E9 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E10 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E11 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E12 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL2: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_UPNDOWN: RomSetDesc = RomSetDesc {
    shortname: "upndown",
    parent: None,
    bios: None,
    description: "Up'n Down (315-5030)",
    year: "1983",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R2,
};
static LAY_UPNDOWN: SetRomLayout = SetRomLayout { shortname: "upndown", regions: RL2 };
static E13: &[RomEntry] = &[
    RomEntry {
        name: "epr-5679.129",
        size: 0x2000,
        crc32: 0xC4F2F9C2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5680.130",
        size: 0x2000,
        crc32: 0x837F021C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5681.131",
        size: 0x2000,
        crc32: 0xE1C7FF7E,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5682.132",
        size: 0x2000,
        crc32: 0x4A5EDC1E,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5520.133",
        size: 0x2000,
        crc32: 0x208DFBDF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5684.133",
        size: 0x2000,
        crc32: 0x32FA95DA,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E14: &[RomEntry] = &[RomEntry {
    name: "epr-5528.3",
    size: 0x2000,
    crc32: 0x00CD44AB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R3: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E13 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E14 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E11 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E12 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL3: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_UPNDOWNU: RomSetDesc = RomSetDesc {
    shortname: "upndownu",
    parent: Some("upndown"),
    bios: None,
    description: "Up'n Down (not encrypted)",
    year: "1983",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R3,
};
static LAY_UPNDOWNU: SetRomLayout = SetRomLayout { shortname: "upndownu", regions: RL3 };
static E15: &[RomEntry] = &[
    RomEntry {
        name: "epr-5640a.129",
        size: 0x2000,
        crc32: 0xDAFB1528,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5641a.130",
        size: 0x2000,
        crc32: 0x0FCC850E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5642a.131",
        size: 0x2000,
        crc32: 0x4FEFFA17,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5643a.132",
        size: 0x2000,
        crc32: 0xB8AC7EB4,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5644.133",
        size: 0x2000,
        crc32: 0xFFD05B7D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5645a.134",
        size: 0x2000,
        crc32: 0x6B4BF77C,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E16: &[RomEntry] = &[RomEntry {
    name: "epr-5652.3",
    size: 0x2000,
    crc32: 0x74EDCB98,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E17: &[RomEntry] = &[
    RomEntry {
        name: "epr-5651.82",
        size: 0x2000,
        crc32: 0xF07F3E82,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5650.65",
        size: 0x2000,
        crc32: 0x84C1BAA2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5649.81",
        size: 0x2000,
        crc32: 0x6774C895,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5648.64",
        size: 0x2000,
        crc32: 0x0C69E92A,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5647.80",
        size: 0x2000,
        crc32: 0x9330F7B5,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5646.63",
        size: 0x2000,
        crc32: 0x4DFACBBC,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E18: &[RomEntry] = &[
    RomEntry {
        name: "epr-5638.86",
        size: 0x4000,
        crc32: 0x617363DD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5639.93",
        size: 0x4000,
        crc32: 0xA4EC5131,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R4: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E15 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E16 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E17 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E18 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL4: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_REGULUS: RomSetDesc = RomSetDesc {
    shortname: "regulus",
    parent: None,
    bios: None,
    description: "Regulus (315-5033, Rev A.)",
    year: "1983",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R4,
};
static LAY_REGULUS: SetRomLayout = SetRomLayout { shortname: "regulus", regions: RL4 };
static E19: &[RomEntry] = &[
    RomEntry {
        name: "epr-5640.129",
        size: 0x2000,
        crc32: 0x8324D0D4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5641.130",
        size: 0x2000,
        crc32: 0x0A09F5C7,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5642.131",
        size: 0x2000,
        crc32: 0xFF27B2F6,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5643.132",
        size: 0x2000,
        crc32: 0x0D867DF0,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5644.133",
        size: 0x2000,
        crc32: 0xFFD05B7D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5645.134",
        size: 0x2000,
        crc32: 0x57A2B4B4,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static R5: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E19 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E16 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E17 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E18 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL5: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_REGULUSO: RomSetDesc = RomSetDesc {
    shortname: "reguluso",
    parent: Some("regulus"),
    bios: None,
    description: "Regulus (315-5033)",
    year: "1983",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R5,
};
static LAY_REGULUSO: SetRomLayout = SetRomLayout { shortname: "reguluso", regions: RL5 };
static E20: &[RomEntry] = &[
    RomEntry {
        name: "epr-5950.129",
        size: 0x2000,
        crc32: 0x3B047B67,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5951.130",
        size: 0x2000,
        crc32: 0xD66453AB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5952.131",
        size: 0x2000,
        crc32: 0xF3D0158A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5953.132",
        size: 0x2000,
        crc32: 0xA9AD4F44,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5644.133",
        size: 0x2000,
        crc32: 0xFFD05B7D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5955.134",
        size: 0x2000,
        crc32: 0x65DDB2A3,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static R6: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E20 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E16 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E17 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E18 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL6: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_REGULUSU: RomSetDesc = RomSetDesc {
    shortname: "regulusu",
    parent: Some("regulus"),
    bios: None,
    description: "Regulus (not encrypted)",
    year: "1983",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R6,
};
static LAY_REGULUSU: SetRomLayout = SetRomLayout { shortname: "regulusu", regions: RL6 };
static E21: &[RomEntry] = &[
    RomEntry {
        name: "epr-5873.129",
        size: 0x2000,
        crc32: 0x14D21624,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5874.130",
        size: 0x2000,
        crc32: 0x6DF7DE87,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5875.131",
        size: 0x2000,
        crc32: 0xAC226100,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5876.132",
        size: 0x2000,
        crc32: 0xE77DB1DC,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5755.133",
        size: 0x2000,
        crc32: 0xEDD62AE1,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5756.134",
        size: 0x2000,
        crc32: 0x11974040,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E22: &[RomEntry] = &[RomEntry {
    name: "epr-5763.3",
    size: 0x2000,
    crc32: 0xD712280D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E23: &[RomEntry] = &[
    RomEntry {
        name: "epr-5762.82",
        size: 0x2000,
        crc32: 0x4A91D08A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5761.65",
        size: 0x2000,
        crc32: 0xF7D61B65,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5760.81",
        size: 0x2000,
        crc32: 0x95045820,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5759.64",
        size: 0x2000,
        crc32: 0x5F9BAE4E,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5758.80",
        size: 0x2000,
        crc32: 0x808EE706,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5757.63",
        size: 0x2000,
        crc32: 0x480F7074,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E24: &[RomEntry] = &[
    RomEntry {
        name: "epr-5749.86",
        size: 0x4000,
        crc32: 0xE24682CD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5750.93",
        size: 0x4000,
        crc32: 0x6564D1AD,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R7: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E21 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E22 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E23 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E24 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL7: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_MRVIKING: RomSetDesc = RomSetDesc {
    shortname: "mrviking",
    parent: None,
    bios: None,
    description: "Mister Viking (315-5041)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R7,
};
static LAY_MRVIKING: SetRomLayout = SetRomLayout { shortname: "mrviking", regions: RL7 };
static E25: &[RomEntry] = &[
    RomEntry {
        name: "epr-5751.129",
        size: 0x2000,
        crc32: 0xAE97A4C5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5752.130",
        size: 0x2000,
        crc32: 0xD48E6726,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5753.131",
        size: 0x2000,
        crc32: 0x28C60887,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5754.132",
        size: 0x2000,
        crc32: 0x1F47ED02,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5755.133",
        size: 0x2000,
        crc32: 0xEDD62AE1,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5756.134",
        size: 0x2000,
        crc32: 0x11974040,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static R8: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E25 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E22 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E23 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E24 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL8: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_MRVIKINGJ: RomSetDesc = RomSetDesc {
    shortname: "mrvikingj",
    parent: Some("mrviking"),
    bios: None,
    description: "Mister Viking (315-5041, Japan)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R8,
};
static LAY_MRVIKINGJ: SetRomLayout = SetRomLayout { shortname: "mrvikingj", regions: RL8 };
static E26: &[RomEntry] = &[
    RomEntry {
        name: "epr5807b.129",
        size: 0x2000,
        crc32: 0x93DB9C9F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5808.130",
        size: 0x2000,
        crc32: 0x67116665,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5809.131",
        size: 0x2000,
        crc32: 0xFD792FC9,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5810.132",
        size: 0x2000,
        crc32: 0xDC2B279D,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5811.133",
        size: 0x2000,
        crc32: 0x093E3AB1,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5812.134",
        size: 0x2000,
        crc32: 0x5BFD692F,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E27: &[RomEntry] = &[RomEntry {
    name: "epr-5819.3",
    size: 0x2000,
    crc32: 0xF6AFD0FD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E28: &[RomEntry] = &[
    RomEntry {
        name: "epr-5818.82",
        size: 0x2000,
        crc32: 0xB22033D9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5817.65",
        size: 0x2000,
        crc32: 0xFD942797,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5816.81",
        size: 0x2000,
        crc32: 0x4384376D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5815.64",
        size: 0x2000,
        crc32: 0x16AD046C,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5814.80",
        size: 0x2000,
        crc32: 0xBE721C99,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5813.63",
        size: 0x2000,
        crc32: 0x0D42C27E,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E29: &[RomEntry] = &[
    RomEntry {
        name: "epr-5805.86",
        size: 0x4000,
        crc32: 0x5A732865,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5806.93",
        size: 0x4000,
        crc32: 0x26AC258C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R9: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E26 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E27 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E28 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E29 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL9: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_SWAT: RomSetDesc = RomSetDesc {
    shortname: "swat",
    parent: None,
    bios: None,
    description: "SWAT (315-5048)",
    year: "1984",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R9,
};
static LAY_SWAT: SetRomLayout = SetRomLayout { shortname: "swat", regions: RL9 };
static E30: &[RomEntry] = &[
    RomEntry {
        name: "epr-5857.ic129",
        size: 0x2000,
        crc32: 0xA65AC88E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5858a.ic30",
        size: 0x2000,
        crc32: 0x18B412F4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5859.ic31",
        size: 0x2000,
        crc32: 0xA5558D7E,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5860.ic32",
        size: 0x2000,
        crc32: 0x1B35FEF1,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];
static O4: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x2000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x2000, dst_off: 0x2000, len: 0x2000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x4000, dst_off: 0x4000, len: 0x2000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x6000, dst_off: 0x6000, len: 0x2000, mode: ChunkMode::Linear },
];
static E31: &[RomEntry] = &[RomEntry {
    name: "epr-5869.120",
    size: 0x2000,
    crc32: 0x6D220D4E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E32: &[RomEntry] = &[
    RomEntry {
        name: "epr-5868.62",
        size: 0x2000,
        crc32: 0x7402256B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5867.61",
        size: 0x2000,
        crc32: 0x2F5CE930,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5866.64",
        size: 0x2000,
        crc32: 0x967F1D9A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5865.63",
        size: 0x2000,
        crc32: 0x03D9A34C,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5864.66",
        size: 0x2000,
        crc32: 0xE659F358,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5863.65",
        size: 0x2000,
        crc32: 0xA496CA15,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E33: &[RomEntry] = &[
    RomEntry {
        name: "epr-5855.117",
        size: 0x4000,
        crc32: 0xB5F894A1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5856.110",
        size: 0x4000,
        crc32: 0x266AF78F,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static E34: &[RomEntry] = &[RomEntry {
    name: "pr-5317.76",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R10: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8000, fill_byte: 0x00, entries: E30 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E31 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E32 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E33 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL10: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_FLICKYO: RomSetDesc = RomSetDesc {
    shortname: "flickyo",
    parent: Some("flicky"),
    bios: None,
    description: "Flicky (64k Version, 315-5051, set 1)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R10,
};
static LAY_FLICKYO: SetRomLayout = SetRomLayout { shortname: "flickyo", regions: RL10 };
static E35: &[RomEntry] = &[
    RomEntry { name: "ic129", size: 0x2000, crc32: 0x7011275C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic130",
        size: 0x2000,
        crc32: 0xE7ED012D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic131",
        size: 0x2000,
        crc32: 0xC5E98CD1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic132",
        size: 0x2000,
        crc32: 0x0E5122C2,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];
static R11: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8000, fill_byte: 0x00, entries: E35 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E31 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E32 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E33 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL11: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_FLICKYS1: RomSetDesc = RomSetDesc {
    shortname: "flickys1",
    parent: Some("flicky"),
    bios: None,
    description: "Flicky (64k Version, 315-5051, set 2)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R11,
};
static LAY_FLICKYS1: SetRomLayout = SetRomLayout { shortname: "flickys1", regions: RL11 };
static E36: &[RomEntry] = &[
    RomEntry {
        name: "2764-ic29",
        size: 0x2000,
        crc32: 0x59BA3107,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2764-ic30",
        size: 0x2000,
        crc32: 0x5C84216F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2764-ic31",
        size: 0x2000,
        crc32: 0x106132FA,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2764-ic32",
        size: 0x2000,
        crc32: 0xC5EA7F58,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];
static R12: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8000, fill_byte: 0x00, entries: E36 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E31 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E32 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E33 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL12: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_FLICKYUP: RomSetDesc = RomSetDesc {
    shortname: "flickyup",
    parent: Some("flicky"),
    bios: None,
    description: "Flicky (64k Version, on Up'n Down boardset, set 1)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R12,
};
static LAY_FLICKYUP: SetRomLayout = SetRomLayout { shortname: "flickyup", regions: RL12 };
static E37: &[RomEntry] = &[
    RomEntry { name: "1", size: 0x2000, crc32: 0x45391848, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2", size: 0x2000, crc32: 0xBF15CB82, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "3", size: 0x2000, crc32: 0x6EE40DF4, offset: 0x4000, flags: RomFlags::NONE },
    RomEntry { name: "4", size: 0x2000, crc32: 0xFDECC2B5, offset: 0x6000, flags: RomFlags::NONE },
];
static E38: &[RomEntry] = &[RomEntry {
    name: "13.120",
    size: 0x2000,
    crc32: 0x6D220D4E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E39: &[RomEntry] = &[
    RomEntry { name: "7.62", size: 0x2000, crc32: 0x7402256B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "10.61",
        size: 0x2000,
        crc32: 0x2F5CE930,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.64",
        size: 0x2000,
        crc32: 0x967F1D9A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.63",
        size: 0x2000,
        crc32: 0x03D9A34C,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.66",
        size: 0x2000,
        crc32: 0xE659F358,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.65",
        size: 0x2000,
        crc32: 0xA496CA15,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E40: &[RomEntry] = &[
    RomEntry {
        name: "12.117",
        size: 0x4000,
        crc32: 0xB5F894A1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.110",
        size: 0x4000,
        crc32: 0x266AF78F,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static E41: &[RomEntry] = &[RomEntry {
    name: "n82s129n",
    size: 0x100,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
}];
static E42: &[RomEntry] = &[RomEntry {
    name: "pal20l10cns",
    size: 0xCC,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
}];
static O5: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0xCC, mode: ChunkMode::Linear }];
static R13: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8000, fill_byte: 0x00, entries: E37 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E38 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E39 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E40 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
    RomRegionDesc { name: "decryption_prom", total_size: 0x100, fill_byte: 0x00, entries: E41 },
    RomRegionDesc { name: "plds", total_size: 0xCC, fill_byte: 0x00, entries: E42 },
];
static RL13: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "decryption_prom", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0xCC, fill_byte: 0x00, ops: O5 },
];
static SET_FLICKYUPA: RomSetDesc = RomSetDesc {
    shortname: "flickyupa",
    parent: Some("flicky"),
    bios: None,
    description: "Flicky (64k Version, on Up'n Down boardset, set 2)",
    year: "1984",
    manufacturer: "bootleg",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R13,
};
static LAY_FLICKYUPA: SetRomLayout = SetRomLayout { shortname: "flickyupa", regions: RL13 };
static E43: &[RomEntry] = &[
    RomEntry {
        name: "wm.129",
        size: 0x2000,
        crc32: 0xB6DB4442,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wm.130",
        size: 0x2000,
        crc32: 0x59A0A7A0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wm.131",
        size: 0x2000,
        crc32: 0x4CB3856A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wm.132",
        size: 0x2000,
        crc32: 0xE2E44B29,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wm.133",
        size: 0x2000,
        crc32: 0x43A36445,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wm.134",
        size: 0x2000,
        crc32: 0x5624794C,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E44: &[RomEntry] = &[RomEntry {
    name: "wm.3",
    size: 0x2000,
    crc32: 0x50D2AFB7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E45: &[RomEntry] = &[
    RomEntry { name: "wm.82", size: 0x2000, crc32: 0x540F0BF3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "wm.65",
        size: 0x2000,
        crc32: 0x92C1E39E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wm.81",
        size: 0x2000,
        crc32: 0x6A01FF2A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wm.64",
        size: 0x2000,
        crc32: 0xAAE6449B,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wm.80",
        size: 0x2000,
        crc32: 0xFC3F0BD4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wm.63",
        size: 0x2000,
        crc32: 0xC2CE9B93,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E46: &[RomEntry] = &[
    RomEntry { name: "wm.86", size: 0x4000, crc32: 0x238AE0E5, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "wm.93",
        size: 0x4000,
        crc32: 0xA2F19170,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R14: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E43 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E44 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E45 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E46 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL14: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WMATCH: RomSetDesc = RomSetDesc {
    shortname: "wmatch",
    parent: None,
    bios: None,
    description: "Water Match (315-5064)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R14,
};
static LAY_WMATCH: SetRomLayout = SetRomLayout { shortname: "wmatch", regions: RL14 };
static E47: &[RomEntry] = &[
    RomEntry {
        name: "epr-.129",
        size: 0x2000,
        crc32: 0x29F19156,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-.130",
        size: 0x2000,
        crc32: 0xE37D2B95,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-.131",
        size: 0x2000,
        crc32: 0xEAF5773D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-.132",
        size: 0x2000,
        crc32: 0x72C3C712,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-.133",
        size: 0x2000,
        crc32: 0x7D9FA4CD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-.134",
        size: 0x2000,
        crc32: 0x061F2797,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E48: &[RomEntry] = &[RomEntry {
    name: "epr-6077.120",
    size: 0x2000,
    crc32: 0x02A37602,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E49: &[RomEntry] = &[
    RomEntry {
        name: "epr-.82",
        size: 0x2000,
        crc32: 0xB71C349F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-.65",
        size: 0x2000,
        crc32: 0x86DEAFA8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6087.81",
        size: 0x2000,
        crc32: 0x2677742C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-.64",
        size: 0x2000,
        crc32: 0x6F0A62BE,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6085.80",
        size: 0x2000,
        crc32: 0x9C3DDC62,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-.63",
        size: 0x2000,
        crc32: 0xC0FCE57C,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E50: &[RomEntry] = &[
    RomEntry {
        name: "epr-6069.86",
        size: 0x4000,
        crc32: 0xFE691E41,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6070.93",
        size: 0x4000,
        crc32: 0x34F080DF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R15: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E47 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E48 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E49 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E50 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL15: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_BULLFGT: RomSetDesc = RomSetDesc {
    shortname: "bullfgt",
    parent: None,
    bios: None,
    description: "Bullfight (315-5065)",
    year: "1984",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R15,
};
static LAY_BULLFGT: SetRomLayout = SetRomLayout { shortname: "bullfgt", regions: RL15 };
static E51: &[RomEntry] = &[
    RomEntry {
        name: "epr-6612.129",
        size: 0x2000,
        crc32: 0x1B30976F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6613.130",
        size: 0x2000,
        crc32: 0x18281F27,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6614.131",
        size: 0x2000,
        crc32: 0x69FC3D73,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6615.132",
        size: 0x2000,
        crc32: 0x1D0374C8,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6616.133",
        size: 0x2000,
        crc32: 0x73616E03,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6617.134",
        size: 0x2000,
        crc32: 0x20B6F895,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E52: &[RomEntry] = &[RomEntry {
    name: "epr-6559.120",
    size: 0x2000,
    crc32: 0x5A1570EE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E53: &[RomEntry] = &[
    RomEntry {
        name: "epr-6558.62",
        size: 0x2000,
        crc32: 0x2AF9EAEB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6557.61",
        size: 0x2000,
        crc32: 0x6EB131D0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6556.64",
        size: 0x2000,
        crc32: 0x79FD26F7,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6555.63",
        size: 0x2000,
        crc32: 0x7F669AAC,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6554.66",
        size: 0x2000,
        crc32: 0x5AC9D205,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6553.65",
        size: 0x2000,
        crc32: 0xEB82A8FE,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E54: &[RomEntry] = &[
    RomEntry {
        name: "epr-6546.117",
        size: 0x4000,
        crc32: 0xA4785692,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6548.04",
        size: 0x4000,
        crc32: 0xBDF278C1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6547.110",
        size: 0x4000,
        crc32: 0x34451B08,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6549.05",
        size: 0x4000,
        crc32: 0xD2057668,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static O6: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x4000, dst_off: 0x4000, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xC000, dst_off: 0xC000, len: 0x4000, mode: ChunkMode::Linear },
];
static R16: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E51 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E52 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E53 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E54 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL16: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_NPRINCES: RomSetDesc = RomSetDesc {
    shortname: "nprinces",
    parent: Some("seganinj"),
    bios: None,
    description: "Ninja Princess (Japan, 315-5051, 64k Ver. bootleg?)",
    year: "1985",
    manufacturer: "bootleg?",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R16,
};
static LAY_NPRINCES: SetRomLayout = SetRomLayout { shortname: "nprinces", regions: RL16 };
static E55: &[RomEntry] = &[
    RomEntry {
        name: "epr-6573.129",
        size: 0x2000,
        crc32: 0xD2919C7D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6574.130",
        size: 0x2000,
        crc32: 0x5A132833,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6575.131",
        size: 0x2000,
        crc32: 0xA94B0BD4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6576.132",
        size: 0x2000,
        crc32: 0x27D3BBDB,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6577.133",
        size: 0x2000,
        crc32: 0x73616E03,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6578.134",
        size: 0x2000,
        crc32: 0xAB68499F,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static R17: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E55 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E52 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E53 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E54 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL17: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_NPRINCESU: RomSetDesc = RomSetDesc {
    shortname: "nprincesu",
    parent: Some("seganinj"),
    bios: None,
    description: "Ninja Princess (Japan, 64k Ver. not encrypted)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R17,
};
static LAY_NPRINCESU: SetRomLayout = SetRomLayout { shortname: "nprincesu", regions: RL17 };
static E56: &[RomEntry] = &[
    RomEntry {
        name: "epr-7587.129",
        size: 0x2000,
        crc32: 0x1BBB7354,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7588.130",
        size: 0x2000,
        crc32: 0x21007413,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7589.131",
        size: 0x2000,
        crc32: 0x44B30433,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7590.132",
        size: 0x2000,
        crc32: 0xBB525A0B,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7591.133",
        size: 0x2000,
        crc32: 0x8379AA23,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7592.134",
        size: 0x2000,
        crc32: 0xC767A5D7,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E57: &[RomEntry] = &[RomEntry {
    name: "epr-7498.120",
    size: 0x2000,
    crc32: 0x78AE1E7B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E58: &[RomEntry] = &[
    RomEntry {
        name: "epr-7497.62",
        size: 0x2000,
        crc32: 0x08D609CA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7496.61",
        size: 0x2000,
        crc32: 0x6F61FDF1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7495.64",
        size: 0x2000,
        crc32: 0x6A0D2C2D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7494.63",
        size: 0x2000,
        crc32: 0xA8E281C7,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7493.66",
        size: 0x2000,
        crc32: 0x89305DF4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7492.65",
        size: 0x2000,
        crc32: 0x60F806B1,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E59: &[RomEntry] = &[
    RomEntry {
        name: "epr-7485.117",
        size: 0x4000,
        crc32: 0xC2891722,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7487.04",
        size: 0x4000,
        crc32: 0x2D3A421B,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7486.110",
        size: 0x4000,
        crc32: 0x8D622C50,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7488.05",
        size: 0x4000,
        crc32: 0x007C2F1B,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static R18: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E56 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E57 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E58 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E59 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL18: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBOY2: RomSetDesc = RomSetDesc {
    shortname: "wboy2",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy (set 2, 315-5178)",
    year: "1986",
    manufacturer: "Escape (Sega license)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R18,
};
static LAY_WBOY2: SetRomLayout = SetRomLayout { shortname: "wboy2", regions: RL18 };
static E60: &[RomEntry] = &[
    RomEntry {
        name: "ic129_02.bin",
        size: 0x2000,
        crc32: 0x32C4B709,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic130_03.bin",
        size: 0x2000,
        crc32: 0x56463EDE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic131_04.bin",
        size: 0x2000,
        crc32: 0x775ED392,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic132_05.bin",
        size: 0x2000,
        crc32: 0x7B922708,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7591.133",
        size: 0x2000,
        crc32: 0x8379AA23,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7592.134",
        size: 0x2000,
        crc32: 0xC767A5D7,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E61: &[RomEntry] = &[RomEntry {
    name: "epr7498a.3",
    size: 0x2000,
    crc32: 0xC198205C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R19: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E60 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E61 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E58 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E59 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL19: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBOY2U: RomSetDesc = RomSetDesc {
    shortname: "wboy2u",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy (set 2, not encrypted)",
    year: "1986",
    manufacturer: "Escape (Sega license)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R19,
};
static LAY_WBOY2U: SetRomLayout = SetRomLayout { shortname: "wboy2u", regions: RL19 };
static E62: &[RomEntry] = &[
    RomEntry {
        name: "epr-7731.129",
        size: 0x2000,
        crc32: 0x9776CEB6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7732.130",
        size: 0x2000,
        crc32: 0x74FF0918,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7733.131",
        size: 0x2000,
        crc32: 0x07C8B494,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7734.132",
        size: 0x2000,
        crc32: 0x8EBD648C,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7735.133",
        size: 0x2000,
        crc32: 0x8379AA23,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7736.134",
        size: 0x2000,
        crc32: 0xC767A5D7,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static R20: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E62 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E57 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E58 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E59 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL20: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBOY6: RomSetDesc = RomSetDesc {
    shortname: "wboy6",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy (set 6, 315-5179)",
    year: "1986",
    manufacturer: "Escape (Sega license)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R20,
};
static LAY_WBOY6: SetRomLayout = SetRomLayout { shortname: "wboy6", regions: RL20 };
static E63: &[RomEntry] = &[
    RomEntry {
        name: "wbd1.bin",
        size: 0x2000,
        crc32: 0xA1BEDBD7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic130_03.bin",
        size: 0x2000,
        crc32: 0x56463EDE,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wbd3.bin",
        size: 0x2000,
        crc32: 0x6FCDBD4C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic132_05.bin",
        size: 0x2000,
        crc32: 0x7B922708,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wbd5.bin",
        size: 0x2000,
        crc32: 0xF6B02902,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wbd6.bin",
        size: 0x2000,
        crc32: 0x43DF21FE,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static R21: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E63 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E61 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E58 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E59 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL21: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBDELUXE: RomSetDesc = RomSetDesc {
    shortname: "wbdeluxe",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy Deluxe",
    year: "1986",
    manufacturer: "hack (Vision Electronics)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R21,
};
static LAY_WBDELUXE: SetRomLayout = SetRomLayout { shortname: "wbdeluxe", regions: RL21 };
static E64: &[RomEntry] = &[
    RomEntry {
        name: "dm08.1f",
        size: 0x8000,
        crc32: 0x98D602D6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm10.1k",
        size: 0x8000,
        crc32: 0xE7C06663,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm09.1h",
        size: 0x8000,
        crc32: 0xDC4C872F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static O7: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x18000, len: 0x8000, mode: ChunkMode::Linear },
];
static E65: &[RomEntry] = &[RomEntry {
    name: "dm.bin",
    size: 0x1000,
    crc32: 0x6FDE9DCB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O8: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x1000, mode: ChunkMode::Linear }];
static E66: &[RomEntry] = &[RomEntry {
    name: "dm03.9h",
    size: 0x4000,
    crc32: 0x415ADF76,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O9: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x4000, len: 0x4000, mode: ChunkMode::Linear },
];
static E67: &[RomEntry] = &[
    RomEntry {
        name: "dm02.13b",
        size: 0x8000,
        crc32: 0xF12DF039,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm01.12b",
        size: 0x8000,
        crc32: 0x446FBCDD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm00.10b",
        size: 0x8000,
        crc32: 0x35F396DF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static O10: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x8000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
];
static E68: &[RomEntry] = &[
    RomEntry {
        name: "dm04.5f",
        size: 0x8000,
        crc32: 0x2442B86D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm06.5k",
        size: 0x8000,
        crc32: 0xE33743A6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm05.5h",
        size: 0x8000,
        crc32: 0x7FBBA01D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm07.5l",
        size: 0x8000,
        crc32: 0x85E7A29F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static O11: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x18000, len: 0x8000, mode: ChunkMode::Linear },
];
static E69: &[RomEntry] = &[
    RomEntry {
        name: "nobo_pr.16d",
        size: 0x100,
        crc32: 0x95010AC2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nobo_pr.15d",
        size: 0x100,
        crc32: 0xC55AAC0C,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm-12.ic3",
        size: 0x100,
        crc32: 0xDE394CEE,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static O12: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x100, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x100, dst_off: 0x100, len: 0x100, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x200, dst_off: 0x200, len: 0x100, mode: ChunkMode::Linear },
];
static E70: &[RomEntry] = &[RomEntry {
    name: "dc-11.6a",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R22: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E64 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E65 },
    RomRegionDesc { name: "soundcpu", total_size: 0x4000, fill_byte: 0x00, entries: E66 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E67 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E68 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E69 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E70 },
];
static RL22: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_NOB: RomSetDesc = RomSetDesc {
    shortname: "nob",
    parent: None,
    bios: None,
    description: "Noboranka (Japan)",
    year: "1986",
    manufacturer: "Coreland / Data East Corporation",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R22,
};
static LAY_NOB: SetRomLayout = SetRomLayout { shortname: "nob", regions: RL22 };
static E71: &[RomEntry] = &[
    RomEntry {
        name: "nobo-t.bin",
        size: 0x8000,
        crc32: 0x176FD168,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nobo-r.bin",
        size: 0x8000,
        crc32: 0xD61CF3C9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nobo-s.bin",
        size: 0x8000,
        crc32: 0xB0E7697F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E72: &[RomEntry] = &[RomEntry {
    name: "nobo-m.bin",
    size: 0x4000,
    crc32: 0x415ADF76,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E73: &[RomEntry] = &[
    RomEntry {
        name: "nobo-j.bin",
        size: 0x8000,
        crc32: 0xF12DF039,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nobo-k.bin",
        size: 0x8000,
        crc32: 0x446FBCDD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nobo-l.bin",
        size: 0x8000,
        crc32: 0x35F396DF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E74: &[RomEntry] = &[
    RomEntry {
        name: "nobo-q.bin",
        size: 0x8000,
        crc32: 0x2442B86D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nobo-o.bin",
        size: 0x8000,
        crc32: 0xE33743A6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nobo-p.bin",
        size: 0x8000,
        crc32: 0x7FBBA01D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nobo-n.bin",
        size: 0x8000,
        crc32: 0x85E7A29F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E75: &[RomEntry] = &[
    RomEntry {
        name: "nobo_pr.16d",
        size: 0x100,
        crc32: 0x95010AC2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nobo_pr.15d",
        size: 0x100,
        crc32: 0xC55AAC0C,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nobo_pr.14d",
        size: 0x100,
        crc32: 0xDE394CEE,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static E76: &[RomEntry] = &[RomEntry {
    name: "nobo_pr.13a",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R23: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E71 },
    RomRegionDesc { name: "soundcpu", total_size: 0x4000, fill_byte: 0x00, entries: E72 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E73 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E74 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E75 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E76 },
];
static RL23: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_NOBB: RomSetDesc = RomSetDesc {
    shortname: "nobb",
    parent: Some("nob"),
    bios: None,
    description: "Noboranka (Japan, bootleg)",
    year: "1986",
    manufacturer: "bootleg (Game Electronics)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R23,
};
static LAY_NOBB: SetRomLayout = SetRomLayout { shortname: "nobb", regions: RL23 };
static E77: &[RomEntry] = &[
    RomEntry {
        name: "epr-7433.129",
        size: 0x2000,
        crc32: 0x6F4931B0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7434.130",
        size: 0x2000,
        crc32: 0xEC46E21B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7435.131",
        size: 0x2000,
        crc32: 0xE035FF6B,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7436.132",
        size: 0x2000,
        crc32: 0x6527AAE7,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7437.133",
        size: 0x2000,
        crc32: 0xE13DD5E4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7438.134",
        size: 0x2000,
        crc32: 0xA0AA4729,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E78: &[RomEntry] = &[RomEntry {
    name: "epr-7420.120",
    size: 0x2000,
    crc32: 0x14387666,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E79: &[RomEntry] = &[
    RomEntry {
        name: "epr-7419.82",
        size: 0x2000,
        crc32: 0xBFD5F34C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7418.65",
        size: 0x2000,
        crc32: 0xF8CBC9B6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7417.81",
        size: 0x2000,
        crc32: 0xE63501BC,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7416.64",
        size: 0x2000,
        crc32: 0x093E5693,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7415.80",
        size: 0x2000,
        crc32: 0x1A8D6BD6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7414.63",
        size: 0x2000,
        crc32: 0x5D20F218,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E80: &[RomEntry] = &[
    RomEntry {
        name: "epr-7407.3",
        size: 0x4000,
        crc32: 0xF09FC057,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7409.1",
        size: 0x4000,
        crc32: 0x819FEDB8,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7408.4",
        size: 0x4000,
        crc32: 0x3189F33C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7410.2",
        size: 0x4000,
        crc32: 0xCED74789,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static R24: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E77 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E78 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E79 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E80 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL24: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_RAFLESIAU: RomSetDesc = RomSetDesc {
    shortname: "raflesiau",
    parent: Some("raflesia"),
    bios: None,
    description: "Rafflesia (not encrypted)",
    year: "1986",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R24,
};
static LAY_RAFLESIAU: SetRomLayout = SetRomLayout { shortname: "raflesiau", regions: RL24 };
static E81: &[RomEntry] = &[
    RomEntry {
        name: "epr-5978a.116",
        size: 0x4000,
        crc32: 0x296F1492,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5979a.109",
        size: 0x4000,
        crc32: 0x64B03EF9,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R25: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8000, fill_byte: 0x00, entries: E81 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E31 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E32 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E33 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL25: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_FLICKY: RomSetDesc = RomSetDesc {
    shortname: "flicky",
    parent: None,
    bios: None,
    description: "Flicky (128k Version, 315-5051)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R25,
};
static LAY_FLICKY: SetRomLayout = SetRomLayout { shortname: "flicky", regions: RL25 };
static E82: &[RomEntry] = &[
    RomEntry {
        name: "epr-6001.62",
        size: 0x4000,
        crc32: 0xF1A75200,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6000.64",
        size: 0x4000,
        crc32: 0x299AEFB7,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-5999.66",
        size: 0x4000,
        crc32: 0x1CA53157,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static O13: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x4000, dst_off: 0x4000, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x4000, mode: ChunkMode::Linear },
];
static R26: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8000, fill_byte: 0x00, entries: E81 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E31 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E82 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E33 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL26: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_FLICKYA: RomSetDesc = RomSetDesc {
    shortname: "flickya",
    parent: Some("flicky"),
    bios: None,
    description: "Flicky (128k Version, 315-5051, larger ROMs)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R26,
};
static LAY_FLICKYA: SetRomLayout = SetRomLayout { shortname: "flickya", regions: RL26 };
static E83: &[RomEntry] = &[
    RomEntry {
        name: "e-2_0.116",
        size: 0x4000,
        crc32: 0xEC94FDBB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "109",
        size: 0x4000,
        crc32: 0xAA11B394,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R27: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8000, fill_byte: 0x00, entries: E83 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E31 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E82 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E33 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL27: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_FLICKYB: RomSetDesc = RomSetDesc {
    shortname: "flickyb",
    parent: Some("flicky"),
    bios: None,
    description: "Flicky (128k Version, 315-5051, larger ROMs, newer)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R27,
};
static LAY_FLICKYB: SetRomLayout = SetRomLayout { shortname: "flickyb", regions: RL27 };
static E84: &[RomEntry] = &[
    RomEntry {
        name: "epr-6621.bin",
        size: 0x4000,
        crc32: 0xB21FF546,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6622.bin",
        size: 0x4000,
        crc32: 0x133A8BF1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R28: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8000, fill_byte: 0x00, entries: E84 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E31 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E32 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E33 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL28: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_FLICKYS2: RomSetDesc = RomSetDesc {
    shortname: "flickys2",
    parent: Some("flicky"),
    bios: None,
    description: "Flicky (128k Version, not encrypted)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R28,
};
static LAY_FLICKYS2: SetRomLayout = SetRomLayout { shortname: "flickys2", regions: RL28 };
static E85: &[RomEntry] = &[
    RomEntry {
        name: "epr-6071.116",
        size: 0x4000,
        crc32: 0x96B57DF9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6072.109",
        size: 0x4000,
        crc32: 0xF7BAADD0,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6073.96",
        size: 0x4000,
        crc32: 0x721AF166,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E86: &[RomEntry] = &[
    RomEntry {
        name: "epr-6089.62",
        size: 0x2000,
        crc32: 0xA183E5FF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6088.61",
        size: 0x2000,
        crc32: 0xB919B4A6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6087.64",
        size: 0x2000,
        crc32: 0x2677742C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6086.63",
        size: 0x2000,
        crc32: 0x76B5A084,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6085.66",
        size: 0x2000,
        crc32: 0x9C3DDC62,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6084.65",
        size: 0x2000,
        crc32: 0x90E1FA5F,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E87: &[RomEntry] = &[
    RomEntry {
        name: "epr-6069.117",
        size: 0x4000,
        crc32: 0xFE691E41,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6070.110",
        size: 0x4000,
        crc32: 0x34F080DF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R29: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E85 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E48 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E86 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E87 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL29: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_THETOGYU: RomSetDesc = RomSetDesc {
    shortname: "thetogyu",
    parent: Some("bullfgt"),
    bios: None,
    description: "The Togyu (315-5065, Japan)",
    year: "1984",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R29,
};
static LAY_THETOGYU: SetRomLayout = SetRomLayout { shortname: "thetogyu", regions: RL29 };
static E88: &[RomEntry] = &[
    RomEntry {
        name: "epr-6392.116",
        size: 0x4000,
        crc32: 0x329B4506,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6393.109",
        size: 0x4000,
        crc32: 0x3B56E25F,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6394.96",
        size: 0x4000,
        crc32: 0x647C1301,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E89: &[RomEntry] = &[RomEntry {
    name: "epr-6316.120",
    size: 0x2000,
    crc32: 0x1DF95511,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E90: &[RomEntry] = &[
    RomEntry {
        name: "epr-6328.62",
        size: 0x2000,
        crc32: 0xA2BF2832,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6397.61",
        size: 0x2000,
        crc32: 0xC60D4471,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6326.64",
        size: 0x2000,
        crc32: 0x269FBB4C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6396.63",
        size: 0x2000,
        crc32: 0xC15CCF3B,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6324.66",
        size: 0x2000,
        crc32: 0x8AB3B563,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6395.65",
        size: 0x2000,
        crc32: 0x3F083065,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E91: &[RomEntry] = &[
    RomEntry {
        name: "epr-6306.04",
        size: 0x4000,
        crc32: 0xE871E132,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6308.117",
        size: 0x4000,
        crc32: 0x99C2D90E,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6307.05",
        size: 0x4000,
        crc32: 0x0A5AD543,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6309.110",
        size: 0x4000,
        crc32: 0x7423AD98,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static R30: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E88 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E89 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E90 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E91 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL30: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_SPATTER: RomSetDesc = RomSetDesc {
    shortname: "spatter",
    parent: None,
    bios: None,
    description: "Spatter (315-5096)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R30,
};
static LAY_SPATTER: SetRomLayout = SetRomLayout { shortname: "spatter", regions: RL30 };
static E92: &[RomEntry] = &[
    RomEntry {
        name: "epr-6597.116",
        size: 0x4000,
        crc32: 0xFB928B9D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6598.109",
        size: 0x4000,
        crc32: 0x5DFF037A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6599.96",
        size: 0x4000,
        crc32: 0x7BA9DE5B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R31: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E92 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E89 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E90 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E91 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL31: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_SPATTERA: RomSetDesc = RomSetDesc {
    shortname: "spattera",
    parent: Some("spatter"),
    bios: None,
    description: "Spatter (315-5099)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R31,
};
static LAY_SPATTERA: SetRomLayout = SetRomLayout { shortname: "spattera", regions: RL31 };
static E93: &[RomEntry] = &[
    RomEntry {
        name: "epr-6310.116",
        size: 0x4000,
        crc32: 0x26B43701,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6311.109",
        size: 0x4000,
        crc32: 0xCB2BC620,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6312.96",
        size: 0x4000,
        crc32: 0x71B15B47,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E94: &[RomEntry] = &[
    RomEntry {
        name: "epr-6328.62",
        size: 0x2000,
        crc32: 0xA2BF2832,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6327.61",
        size: 0x2000,
        crc32: 0x53298109,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6326.64",
        size: 0x2000,
        crc32: 0x269FBB4C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6325.63",
        size: 0x2000,
        crc32: 0xBF038745,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6324.66",
        size: 0x2000,
        crc32: 0x8AB3B563,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6323.65",
        size: 0x2000,
        crc32: 0x0394673C,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static R32: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E93 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E89 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E94 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E91 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E4 },
];
static RL32: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_SSANCHAN: RomSetDesc = RomSetDesc {
    shortname: "ssanchan",
    parent: Some("spatter"),
    bios: None,
    description: "Sanrin San Chan (Japan, 315-5096)",
    year: "1984",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R32,
};
static LAY_SSANCHAN: SetRomLayout = SetRomLayout { shortname: "ssanchan", regions: RL32 };
static E95: &[RomEntry] = &[
    RomEntry {
        name: "epr-6456a.116",
        size: 0x4000,
        crc32: 0xBCC8406B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6457a.109",
        size: 0x4000,
        crc32: 0xA016FD2A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6458a.96",
        size: 0x4000,
        crc32: 0x5C30B3E8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E96: &[RomEntry] = &[RomEntry {
    name: "epr-6462.120",
    size: 0x2000,
    crc32: 0x86BB9185,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E97: &[RomEntry] = &[
    RomEntry {
        name: "epr-6474a.62",
        size: 0x2000,
        crc32: 0x9F1711B9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6473a.61",
        size: 0x2000,
        crc32: 0x8E53B8DD,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6472a.64",
        size: 0x2000,
        crc32: 0xE0F34A11,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6471a.63",
        size: 0x2000,
        crc32: 0xD5BC805C,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6470a.66",
        size: 0x2000,
        crc32: 0x1439729F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6469a.65",
        size: 0x2000,
        crc32: 0xE4AC6921,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E98: &[RomEntry] = &[
    RomEntry {
        name: "epr-6454a.117",
        size: 0x4000,
        crc32: 0xA5D96780,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6455.05",
        size: 0x4000,
        crc32: 0x32EE64A1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R33: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E95 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E96 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E97 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E98 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL33: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_PITFALL2: RomSetDesc = RomSetDesc {
    shortname: "pitfall2",
    parent: None,
    bios: None,
    description: "Pitfall II (315-5093)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R33,
};
static LAY_PITFALL2: SetRomLayout = SetRomLayout { shortname: "pitfall2", regions: RL33 };
static E99: &[RomEntry] = &[
    RomEntry {
        name: "epr-6505.116",
        size: 0x4000,
        crc32: 0xB6769739,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6506.109",
        size: 0x4000,
        crc32: 0x1CE6AEC4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6458a.96",
        size: 0x4000,
        crc32: 0x5C30B3E8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R34: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E99 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E96 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E97 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E98 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL34: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_PITFALL2A: RomSetDesc = RomSetDesc {
    shortname: "pitfall2a",
    parent: Some("pitfall2"),
    bios: None,
    description: "Pitfall II (315-5093, Flicky Conversion)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R34,
};
static LAY_PITFALL2A: SetRomLayout = SetRomLayout { shortname: "pitfall2a", regions: RL34 };
static E100: &[RomEntry] = &[
    RomEntry {
        name: "epr-6623.116",
        size: 0x4000,
        crc32: 0xBCB47ED6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6624a.109",
        size: 0x4000,
        crc32: 0x6E8B09C1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6625.96",
        size: 0x4000,
        crc32: 0xDC5484BA,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R35: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E100 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E96 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E97 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E98 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL35: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_PITFALL2U: RomSetDesc = RomSetDesc {
    shortname: "pitfall2u",
    parent: Some("pitfall2"),
    bios: None,
    description: "Pitfall II (not encrypted)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R35,
};
static LAY_PITFALL2U: SetRomLayout = SetRomLayout { shortname: "pitfall2u", regions: RL35 };
static E101: &[RomEntry] = &[
    RomEntry {
        name: "epr-6594a.116",
        size: 0x4000,
        crc32: 0xA5D0C9D0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6595a.109",
        size: 0x4000,
        crc32: 0xB9E6775C,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6596a.96",
        size: 0x4000,
        crc32: 0xF2EEB0D8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E102: &[RomEntry] = &[
    RomEntry {
        name: "epr-6558.62",
        size: 0x2000,
        crc32: 0x2AF9EAEB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6592.61",
        size: 0x2000,
        crc32: 0x7804DB86,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6556.64",
        size: 0x2000,
        crc32: 0x79FD26F7,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6590.63",
        size: 0x2000,
        crc32: 0xBF858CAD,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6554.66",
        size: 0x2000,
        crc32: 0x5AC9D205,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6588.65",
        size: 0x2000,
        crc32: 0xDC931DBB,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E103: &[RomEntry] = &[
    RomEntry {
        name: "epr-6546.117",
        size: 0x4000,
        crc32: 0xA4785692,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6548.04",
        size: 0x4000,
        crc32: 0xBDF278C1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6547.110",
        size: 0x4000,
        crc32: 0x34451B08,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6549a.05",
        size: 0x4000,
        crc32: 0x7C51488C,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static R36: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E101 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E52 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E102 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E103 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL36: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_SEGANINJ: RomSetDesc = RomSetDesc {
    shortname: "seganinj",
    parent: None,
    bios: None,
    description: "Sega Ninja (315-5102)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R36,
};
static LAY_SEGANINJ: SetRomLayout = SetRomLayout { shortname: "seganinj", regions: RL36 };
static E104: &[RomEntry] = &[
    RomEntry {
        name: "epr-7149.116",
        size: 0x4000,
        crc32: 0xCD9FADE7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7150.109",
        size: 0x4000,
        crc32: 0xC36351E2,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7151.96",
        size: 0x4000,
        crc32: 0xF2EEB0D8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R37: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E104 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E52 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E102 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E54 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL37: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_SEGANINJU: RomSetDesc = RomSetDesc {
    shortname: "seganinju",
    parent: Some("seganinj"),
    bios: None,
    description: "Sega Ninja (not encrypted)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R37,
};
static LAY_SEGANINJU: SetRomLayout = SetRomLayout { shortname: "seganinju", regions: RL37 };
static E105: &[RomEntry] = &[
    RomEntry {
        name: "epr-6879.116",
        size: 0x4000,
        crc32: 0xCAE7E51F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6880.109",
        size: 0x4000,
        crc32: 0x7AF85E01,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6881.96",
        size: 0x4000,
        crc32: 0xF2EEB0D8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R38: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E105 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E52 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E102 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E54 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL38: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_SEGANINJA: RomSetDesc = RomSetDesc {
    shortname: "seganinja",
    parent: Some("seganinj"),
    bios: None,
    description: "Sega Ninja (315-5113)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R38,
};
static LAY_SEGANINJA: SetRomLayout = SetRomLayout { shortname: "seganinja", regions: RL38 };
static E106: &[RomEntry] = &[
    RomEntry {
        name: "epr-6594.116",
        size: 0x4000,
        crc32: 0x3EF0E5FC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6595.109",
        size: 0x4000,
        crc32: 0xB16F13CD,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6552.96",
        size: 0x4000,
        crc32: 0xF2EEB0D8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E107: &[RomEntry] = &[
    RomEntry {
        name: "epr-6558.62",
        size: 0x2000,
        crc32: 0x2AF9EAEB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6592.61",
        size: 0x2000,
        crc32: 0x88D0C7A1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6556.64",
        size: 0x2000,
        crc32: 0x79FD26F7,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6590.63",
        size: 0x2000,
        crc32: 0x956E3B61,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6554.66",
        size: 0x2000,
        crc32: 0x5AC9D205,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6588.65",
        size: 0x2000,
        crc32: 0x023A14A3,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static R39: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E106 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E52 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E107 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E54 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL39: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_NINJA: RomSetDesc = RomSetDesc {
    shortname: "ninja",
    parent: Some("seganinj"),
    bios: None,
    description: "Ninja (315-5102)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R39,
};
static LAY_NINJA: SetRomLayout = SetRomLayout { shortname: "ninja", regions: RL39 };
static E108: &[RomEntry] = &[
    RomEntry {
        name: "epr-6550.116",
        size: 0x4000,
        crc32: 0x5F6D59F1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6551.109",
        size: 0x4000,
        crc32: 0x1AF133B2,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6552.96",
        size: 0x4000,
        crc32: 0xF2EEB0D8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R40: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E108 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E52 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E53 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E54 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL40: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_NPRINCESO: RomSetDesc = RomSetDesc {
    shortname: "nprinceso",
    parent: Some("seganinj"),
    bios: None,
    description: "Ninja Princess (Japan, 315-5098, 128k Ver.)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R40,
};
static LAY_NPRINCESO: SetRomLayout = SetRomLayout { shortname: "nprinceso", regions: RL40 };
static E109: &[RomEntry] = &[
    RomEntry {
        name: "nprinces.001",
        size: 0x4000,
        crc32: 0xE0DE073C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nprinces.002",
        size: 0x4000,
        crc32: 0x27219C7F,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6552.96",
        size: 0x4000,
        crc32: 0xF2EEB0D8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E110: &[RomEntry] = &[
    RomEntry {
        name: "pr-5317.76",
        size: 0x100,
        crc32: 0x648350B8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nprinces.129",
        size: 0x100,
        crc32: 0xAE765F62,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nprinces.123",
        size: 0x20,
        crc32: 0xED5146E9,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static O14: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x100, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x100, dst_off: 0x100, len: 0x100, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x200, dst_off: 0x200, len: 0x20, mode: ChunkMode::Linear },
];
static R41: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E109 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E52 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E53 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E54 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x220, fill_byte: 0x00, entries: E110 },
];
static RL41: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x220, fill_byte: 0x00, ops: O14 },
];
static SET_NPRINCESB: RomSetDesc = RomSetDesc {
    shortname: "nprincesb",
    parent: Some("seganinj"),
    bios: None,
    description: "Ninja Princess (Japan, 315-5051?, 128k Ver. bootleg?)",
    year: "1985",
    manufacturer: "bootleg?",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R41,
};
static LAY_NPRINCESB: SetRomLayout = SetRomLayout { shortname: "nprincesb", regions: RL41 };
static E111: &[RomEntry] = &[
    RomEntry {
        name: "epr-6676.116",
        size: 0x4000,
        crc32: 0xEB087D7F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6677.109",
        size: 0x4000,
        crc32: 0xBD244BEE,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6678.96",
        size: 0x4000,
        crc32: 0x2E16B9FD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E112: &[RomEntry] = &[RomEntry {
    name: "epr-6656.120",
    size: 0x2000,
    crc32: 0x25E3D685,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E113: &[RomEntry] = &[
    RomEntry {
        name: "epr-6684.62",
        size: 0x2000,
        crc32: 0x2C8DF377,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6683.61",
        size: 0x2000,
        crc32: 0x89431C48,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6682.64",
        size: 0x2000,
        crc32: 0x256A9246,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6681.63",
        size: 0x2000,
        crc32: 0x6974D189,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6680.66",
        size: 0x2000,
        crc32: 0x10A629D6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6674.65",
        size: 0x2000,
        crc32: 0x143D883C,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E114: &[RomEntry] = &[
    RomEntry {
        name: "epr-6645.117",
        size: 0x4000,
        crc32: 0x1BA167EE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6646.04",
        size: 0x4000,
        crc32: 0xEDDA7AD6,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static R42: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E111 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E112 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E113 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E114 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL42: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_IMSORRY: RomSetDesc = RomSetDesc {
    shortname: "imsorry",
    parent: None,
    bios: None,
    description: "I'm Sorry (315-5110, US)",
    year: "1985",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R42,
};
static LAY_IMSORRY: SetRomLayout = SetRomLayout { shortname: "imsorry", regions: RL42 };
static E115: &[RomEntry] = &[
    RomEntry {
        name: "epr-6647.116",
        size: 0x4000,
        crc32: 0xCC5D915D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6648.109",
        size: 0x4000,
        crc32: 0x37574D60,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6649.96",
        size: 0x4000,
        crc32: 0x5F59BDEE,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E116: &[RomEntry] = &[
    RomEntry {
        name: "epr-6655.62",
        size: 0x2000,
        crc32: 0xBE1F762F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6654.61",
        size: 0x2000,
        crc32: 0xED5F7FC8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6653.64",
        size: 0x2000,
        crc32: 0x8B4845A7,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6652.63",
        size: 0x2000,
        crc32: 0x001D68CB,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6651.66",
        size: 0x2000,
        crc32: 0x4EE9B5E6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6650.65",
        size: 0x2000,
        crc32: 0x3FCA4414,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static R43: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E115 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E112 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E116 },
    RomRegionDesc { name: "sprites", total_size: 0x8000, fill_byte: 0x00, entries: E114 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL43: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x8000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_IMSORRYJ: RomSetDesc = RomSetDesc {
    shortname: "imsorryj",
    parent: Some("imsorry"),
    bios: None,
    description: "Gonbee no I'm Sorry (315-5110, Japan)",
    year: "1985",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R43,
};
static LAY_IMSORRYJ: SetRomLayout = SetRomLayout { shortname: "imsorryj", regions: RL43 };
static E117: &[RomEntry] = &[
    RomEntry {
        name: "epr-6768.116",
        size: 0x4000,
        crc32: 0x5939817E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6769.109",
        size: 0x4000,
        crc32: 0x14A98DDD,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6770.96",
        size: 0x4000,
        crc32: 0x67B0C7C2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E118: &[RomEntry] = &[RomEntry {
    name: "epr6748x.120",
    size: 0x2000,
    crc32: 0xC2A1B89D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E119: &[RomEntry] = &[
    RomEntry {
        name: "epr-6747.62",
        size: 0x2000,
        crc32: 0xA0E5ACA7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6746.61",
        size: 0x2000,
        crc32: 0xCDB77E51,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6745.64",
        size: 0x2000,
        crc32: 0x0CAB75C3,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6744.63",
        size: 0x2000,
        crc32: 0x0EF8D2CD,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6743.66",
        size: 0x2000,
        crc32: 0xC33062B5,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6742.65",
        size: 0x2000,
        crc32: 0xC457E8C5,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E120: &[RomEntry] = &[
    RomEntry {
        name: "epr-6735.117",
        size: 0x4000,
        crc32: 0x1BE35A97,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6737.04",
        size: 0x4000,
        crc32: 0x6B53AA7A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6736.110",
        size: 0x4000,
        crc32: 0x565C25D0,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6738.05",
        size: 0x4000,
        crc32: 0xE116285F,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static R44: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E117 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E118 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E119 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E120 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL44: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_TEDDYBB: RomSetDesc = RomSetDesc {
    shortname: "teddybb",
    parent: None,
    bios: None,
    description: "TeddyBoy Blues (315-5115, New Ver.)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R44,
};
static LAY_TEDDYBB: SetRomLayout = SetRomLayout { shortname: "teddybb", regions: RL44 };
static E121: &[RomEntry] = &[
    RomEntry {
        name: "epr-6739.116",
        size: 0x4000,
        crc32: 0x81A37E69,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6740.109",
        size: 0x4000,
        crc32: 0x715388A9,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6741.96",
        size: 0x4000,
        crc32: 0xE5A74F5F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E122: &[RomEntry] = &[RomEntry {
    name: "epr-6748.120",
    size: 0x2000,
    crc32: 0x9325A1CF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R45: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E121 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E122 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E119 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E120 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL45: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_TEDDYBBO: RomSetDesc = RomSetDesc {
    shortname: "teddybbo",
    parent: Some("teddybb"),
    bios: None,
    description: "TeddyBoy Blues (315-5115, Old Ver.)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R45,
};
static LAY_TEDDYBBO: SetRomLayout = SetRomLayout { shortname: "teddybbo", regions: RL45 };
static E123: &[RomEntry] = &[
    RomEntry {
        name: "epr-6768.116",
        size: 0x4000,
        crc32: 0x30437FF1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6769.109",
        size: 0x4000,
        crc32: 0x984B47F1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6770.96",
        size: 0x4000,
        crc32: 0xE5A74F5F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R46: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E123 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E122 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E119 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E120 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL46: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_TEDDYBBOA: RomSetDesc = RomSetDesc {
    shortname: "teddybboa",
    parent: Some("teddybb"),
    bios: None,
    description: "TeddyBoy Blues (315-5111, Old Ver.)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R46,
};
static LAY_TEDDYBBOA: SetRomLayout = SetRomLayout { shortname: "teddybboa", regions: RL46 };
static E124: &[RomEntry] = &[
    RomEntry { name: "1.f2", size: 0x4000, crc32: 0x81A37E69, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.j2",
        size: 0x4000,
        crc32: 0x715388A9,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.k2",
        size: 0x4000,
        crc32: 0xE5A74F5F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E125: &[RomEntry] = &[RomEntry {
    name: "6.e10",
    size: 0x2000,
    crc32: 0x9325A1CF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E126: &[RomEntry] = &[
    RomEntry { name: "11.r7", size: 0x4000, crc32: 0x55D7AAF7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "10.r8",
        size: 0x4000,
        crc32: 0x52A5083D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.r10",
        size: 0x4000,
        crc32: 0x8076D3A3,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E127: &[RomEntry] = &[
    RomEntry { name: "4.f3", size: 0x4000, crc32: 0x1BE35A97, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6.k3",
        size: 0x4000,
        crc32: 0x6B53AA7A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.h3",
        size: 0x4000,
        crc32: 0x565C25D0,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.m3",
        size: 0x4000,
        crc32: 0xE116285F,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static E128: &[RomEntry] = &[RomEntry {
    name: "74s287.bin",
    size: 0x100,
    crc32: 0xDE9AF32C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R47: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E124 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E125 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E126 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E127 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
    RomRegionDesc { name: "promsbl", total_size: 0x100, fill_byte: 0x00, entries: E128 },
];
static RL47: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "promsbl", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_TEDDYBBOBL: RomSetDesc = RomSetDesc {
    shortname: "teddybbobl",
    parent: Some("teddybb"),
    bios: None,
    description: "TeddyBoy Blues (Old Ver. bootleg)",
    year: "1985",
    manufacturer: "bootleg",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R47,
};
static LAY_TEDDYBBOBL: SetRomLayout = SetRomLayout { shortname: "teddybbobl", regions: RL47 };
static E129: &[RomEntry] = &[
    RomEntry {
        name: "epr-6963b.116",
        size: 0x4000,
        crc32: 0x4DAF89D4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6964a.109",
        size: 0x4000,
        crc32: 0xC26188E5,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6927.96",
        size: 0x4000,
        crc32: 0x3CBBAF64,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E130: &[RomEntry] = &[RomEntry {
    name: "epr-69xx.120",
    size: 0x2000,
    crc32: 0x0039E1E9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E131: &[RomEntry] = &[
    RomEntry {
        name: "epr-6966.62",
        size: 0x2000,
        crc32: 0x157F0401,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6961.61",
        size: 0x2000,
        crc32: 0xBE53CE47,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6960.64",
        size: 0x2000,
        crc32: 0xBD381BAA,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6959.63",
        size: 0x2000,
        crc32: 0xBC04E79A,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6958.66",
        size: 0x2000,
        crc32: 0x714F2C26,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6957.65",
        size: 0x2000,
        crc32: 0x80920112,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E132: &[RomEntry] = &[
    RomEntry {
        name: "epr-6921.117",
        size: 0x4000,
        crc32: 0xF19E05A1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6923.04",
        size: 0x4000,
        crc32: 0x7988ADC3,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6922.110",
        size: 0x4000,
        crc32: 0x37F77A78,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6924.05",
        size: 0x4000,
        crc32: 0x42BDC8F6,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static R48: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E129 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E130 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E131 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E132 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL48: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_MYHERO: RomSetDesc = RomSetDesc {
    shortname: "myhero",
    parent: None,
    bios: None,
    description: "My Hero (US, not encrypted)",
    year: "1985",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R48,
};
static LAY_MYHERO: SetRomLayout = SetRomLayout { shortname: "myhero", regions: RL48 };
static E133: &[RomEntry] = &[
    RomEntry {
        name: "epr-6925b.116",
        size: 0x4000,
        crc32: 0xFF54DCEC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6926a.109",
        size: 0x4000,
        crc32: 0x5C41EEA8,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6927.96",
        size: 0x4000,
        crc32: 0x3CBBAF64,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E134: &[RomEntry] = &[RomEntry {
    name: "epr-6934.120",
    size: 0x2000,
    crc32: 0xAF467223,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E135: &[RomEntry] = &[
    RomEntry {
        name: "epr-6933.62",
        size: 0x2000,
        crc32: 0xE7304036,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6932.61",
        size: 0x2000,
        crc32: 0xF5CFBFDA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6931.64",
        size: 0x2000,
        crc32: 0x599D7F87,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6930.63",
        size: 0x2000,
        crc32: 0xCB6616C2,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6929.66",
        size: 0x2000,
        crc32: 0x27A16856,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6928.65",
        size: 0x2000,
        crc32: 0xC0C9CFA4,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static R49: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E133 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E134 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E135 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E132 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL49: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_SSCANDAL: RomSetDesc = RomSetDesc {
    shortname: "sscandal",
    parent: Some("myhero"),
    bios: None,
    description: "Seishun Scandal (315-5132, Japan)",
    year: "1985",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R49,
};
static LAY_SSCANDAL: SetRomLayout = SetRomLayout { shortname: "sscandal", regions: RL49 };
static E136: &[RomEntry] = &[
    RomEntry { name: "1.f2", size: 0x4000, crc32: 0xC1D354DC, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.g2",
        size: 0x4000,
        crc32: 0x688C9EDE,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.h2",
        size: 0x4000,
        crc32: 0x3CBBAF64,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E137: &[RomEntry] = &[RomEntry {
    name: "6.e10",
    size: 0x2000,
    crc32: 0xAF467223,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E138: &[RomEntry] = &[
    RomEntry {
        name: "b13.r10",
        size: 0x4000,
        crc32: 0x9A4861B1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b11.r7",
        size: 0x4000,
        crc32: 0x0D6F248A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "x.r8",
        size: 0x4000,
        crc32: 0x24537709,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E139: &[RomEntry] = &[
    RomEntry { name: "4.f4", size: 0x4000, crc32: 0xF19E05A1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "x.h4",
        size: 0x4000,
        crc32: 0x7988ADC3,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "x.g4",
        size: 0x4000,
        crc32: 0x37F77A78,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b7.k4",
        size: 0x4000,
        crc32: 0x42BDC8F6,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static E140: &[RomEntry] = &[RomEntry {
    name: "prom.a2",
    size: 0x200,
    crc32: 0x4FCAF000,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R50: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E136 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E137 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E138 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E139 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
    RomRegionDesc { name: "promsbl", total_size: 0x200, fill_byte: 0x00, entries: E140 },
];
static RL50: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "promsbl", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_MYHEROBL: RomSetDesc = RomSetDesc {
    shortname: "myherobl",
    parent: Some("myhero"),
    bios: None,
    description: "My Hero (bootleg, 315-5132 encryption)",
    year: "1985",
    manufacturer: "bootleg",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R50,
};
static LAY_MYHEROBL: SetRomLayout = SetRomLayout { shortname: "myherobl", regions: RL50 };
static E141: &[RomEntry] = &[
    RomEntry {
        name: "ry-11.rom",
        size: 0x4000,
        crc32: 0x6F4C8EE5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ry-09.rom",
        size: 0x4000,
        crc32: 0x369302A1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ry-07.rom",
        size: 0x4000,
        crc32: 0xB8E9922E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E142: &[RomEntry] = &[
    RomEntry {
        name: "ry-04.rom",
        size: 0x4000,
        crc32: 0xDFB75143,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ry-03.rom",
        size: 0x4000,
        crc32: 0xCF68B4A2,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ry-02.rom",
        size: 0x4000,
        crc32: 0xD100EAEF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R51: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E141 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E134 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E142 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E132 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL51: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_MYHEROK: RomSetDesc = RomSetDesc {
    shortname: "myherok",
    parent: Some("myhero"),
    bios: None,
    description: "Cheongchun Ilbeonji (Korea)",
    year: "1985",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R51,
};
static LAY_MYHEROK: SetRomLayout = SetRomLayout { shortname: "myherok", regions: RL51 };
static E143: &[RomEntry] = &[
    RomEntry {
        name: "4d.116",
        size: 0x4000,
        crc32: 0x546D1BC7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4d.109",
        size: 0x4000,
        crc32: 0xF1074EC3,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4d.96",
        size: 0x4000,
        crc32: 0x387C1E8F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E144: &[RomEntry] = &[RomEntry {
    name: "4d.120",
    size: 0x2000,
    crc32: 0x5241C009,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E145: &[RomEntry] = &[
    RomEntry { name: "4d.62", size: 0x2000, crc32: 0xF31B2E09, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "4d.61",
        size: 0x2000,
        crc32: 0x5430E925,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4d.64",
        size: 0x2000,
        crc32: 0x9F442351,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4d.63",
        size: 0x2000,
        crc32: 0x633232BD,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4d.66",
        size: 0x2000,
        crc32: 0x52BFA2ED,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4d.65",
        size: 0x2000,
        crc32: 0xE9BA4658,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E146: &[RomEntry] = &[
    RomEntry {
        name: "4d.117",
        size: 0x4000,
        crc32: 0x436E4141,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4d.04",
        size: 0x4000,
        crc32: 0x8B7CECEF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4d.110",
        size: 0x4000,
        crc32: 0x6EC5990A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4d.05",
        size: 0x4000,
        crc32: 0xF31A1E6A,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static E147: &[RomEntry] = &[RomEntry {
    name: "pr5317.76",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R52: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E143 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E144 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E145 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E146 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E147 },
];
static RL52: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_4DWARRIO: RomSetDesc = RomSetDesc {
    shortname: "4dwarrio",
    parent: None,
    bios: None,
    description: "4-D Warriors (315-5162)",
    year: "1985",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R52,
};
static LAY_4DWARRIO: SetRomLayout = SetRomLayout { shortname: "4dwarrio", regions: RL52 };
static E148: &[RomEntry] = &[
    RomEntry {
        name: "epr-7411.116",
        size: 0x4000,
        crc32: 0x88A0C6C6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7412.109",
        size: 0x4000,
        crc32: 0xD3B8CDDF,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7413.96",
        size: 0x4000,
        crc32: 0xB7E688B3,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E149: &[RomEntry] = &[
    RomEntry {
        name: "epr-7419.62",
        size: 0x2000,
        crc32: 0xBFD5F34C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7418.61",
        size: 0x2000,
        crc32: 0xF8CBC9B6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7417.64",
        size: 0x2000,
        crc32: 0xE63501BC,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7416.63",
        size: 0x2000,
        crc32: 0x093E5693,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7415.66",
        size: 0x2000,
        crc32: 0x1A8D6BD6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7414.65",
        size: 0x2000,
        crc32: 0x5D20F218,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E150: &[RomEntry] = &[
    RomEntry {
        name: "epr-7407.117",
        size: 0x4000,
        crc32: 0xF09FC057,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7409.04",
        size: 0x4000,
        crc32: 0x819FEDB8,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7408.110",
        size: 0x4000,
        crc32: 0x3189F33C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7410.05",
        size: 0x4000,
        crc32: 0xCED74789,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static R53: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E148 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E78 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E149 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E150 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL53: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_RAFLESIA: RomSetDesc = RomSetDesc {
    shortname: "raflesia",
    parent: None,
    bios: None,
    description: "Rafflesia (315-5162)",
    year: "1986",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R53,
};
static LAY_RAFLESIA: SetRomLayout = SetRomLayout { shortname: "raflesia", regions: RL53 };
static E151: &[RomEntry] = &[
    RomEntry {
        name: "epr-7489.116",
        size: 0x4000,
        crc32: 0x130F4B70,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7490.109",
        size: 0x4000,
        crc32: 0x9E656733,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7491.96",
        size: 0x4000,
        crc32: 0x1F7D0EFE,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R54: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E151 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E57 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E58 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E59 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL54: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBOY: RomSetDesc = RomSetDesc {
    shortname: "wboy",
    parent: None,
    bios: None,
    description: "Wonder Boy (set 1, 315-5177)",
    year: "1986",
    manufacturer: "Escape (Sega license)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R54,
};
static LAY_WBOY: SetRomLayout = SetRomLayout { shortname: "wboy", regions: RL54 };
static E152: &[RomEntry] = &[
    RomEntry {
        name: "epr-7532.116",
        size: 0x4000,
        crc32: 0x51D27534,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7533.109",
        size: 0x4000,
        crc32: 0xE29D1CD1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7534.96",
        size: 0x4000,
        crc32: 0x1F7D0EFE,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R55: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E152 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E57 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E58 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E59 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL55: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBOYO: RomSetDesc = RomSetDesc {
    shortname: "wboyo",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy (set 2, 315-5135)",
    year: "1986",
    manufacturer: "Escape (Sega license)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R55,
};
static LAY_WBOYO: SetRomLayout = SetRomLayout { shortname: "wboyo", regions: RL55 };
static E153: &[RomEntry] = &[
    RomEntry { name: "wb_1", size: 0x4000, crc32: 0xBD6FEF49, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "wb_2",
        size: 0x4000,
        crc32: 0x4081B624,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wb_3",
        size: 0x4000,
        crc32: 0xC48A0E36,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R56: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E153 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E57 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E58 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E59 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL56: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBOY3: RomSetDesc = RomSetDesc {
    shortname: "wboy3",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy (set 3, 315-5135)",
    year: "1986",
    manufacturer: "Escape (Sega license)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R56,
};
static LAY_WBOY3: SetRomLayout = SetRomLayout { shortname: "wboy3", regions: RL56 };
static E154: &[RomEntry] = &[
    RomEntry {
        name: "epr-7622.ic1",
        size: 0x8000,
        crc32: 0x48B2C006,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7621.ic2",
        size: 0x8000,
        crc32: 0x466CAE31,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static O15: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x8000, mode: ChunkMode::Linear },
];
static E155: &[RomEntry] = &[RomEntry {
    name: "epr-7583.126",
    size: 0x8000,
    crc32: 0x99334B3C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O16: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear }];
static E156: &[RomEntry] = &[
    RomEntry {
        name: "epr-7610.ic62",
        size: 0x4000,
        crc32: 0x1685D26A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7609.ic64",
        size: 0x4000,
        crc32: 0x87ECBA53,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7608.ic66",
        size: 0x4000,
        crc32: 0xE812B3EC,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E157: &[RomEntry] = &[
    RomEntry {
        name: "epr-7578.87",
        size: 0x8000,
        crc32: 0x6FF1637F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7577.86",
        size: 0x8000,
        crc32: 0x58B3705E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R57: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0x00, entries: E154 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E155 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E156 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E157 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL57: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O15 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O15 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBOY4: RomSetDesc = RomSetDesc {
    shortname: "wboy4",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy (315-5162, 4-D Warriors Conversion)",
    year: "1986",
    manufacturer: "Escape (Sega license)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R57,
};
static LAY_WBOY4: SetRomLayout = SetRomLayout { shortname: "wboy4", regions: RL57 };
static E158: &[RomEntry] = &[
    RomEntry {
        name: "ic116_89.bin",
        size: 0x4000,
        crc32: 0x73D8CEF0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic109_90.bin",
        size: 0x4000,
        crc32: 0x29546828,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic096_91.bin",
        size: 0x4000,
        crc32: 0xC7145C2A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E159: &[RomEntry] = &[
    RomEntry {
        name: "ic117_85.bin",
        size: 0x4000,
        crc32: 0x1EE96AE8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic004_87.bin",
        size: 0x4000,
        crc32: 0x119735BB,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic110_86.bin",
        size: 0x4000,
        crc32: 0x26D0FAC4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic005_88.bin",
        size: 0x4000,
        crc32: 0x2602E519,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static R58: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E158 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E57 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E58 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E159 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL58: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBOYU: RomSetDesc = RomSetDesc {
    shortname: "wboyu",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy (prototype?)",
    year: "1986",
    manufacturer: "Escape (Sega license)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R58,
};
static LAY_WBOYU: SetRomLayout = SetRomLayout { shortname: "wboyu", regions: RL58 };
static E160: &[RomEntry] = &[
    RomEntry {
        name: "wb1.ic116",
        size: 0x4000,
        crc32: 0x6C67407C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wb_2",
        size: 0x4000,
        crc32: 0x4081B624,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wb_3",
        size: 0x4000,
        crc32: 0xC48A0E36,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R59: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E160 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E57 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E58 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E59 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL59: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBOY5: RomSetDesc = RomSetDesc {
    shortname: "wboy5",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy (set 5, bootleg)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R59,
};
static LAY_WBOY5: SetRomLayout = SetRomLayout { shortname: "wboy5", regions: RL59 };
static E161: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x8000, crc32: 0x07066B6F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "epr-7491.96",
        size: 0x4000,
        crc32: 0x1F7D0EFE,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static O17: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x4000, mode: ChunkMode::Linear },
];
static E162: &[RomEntry] = &[RomEntry {
    name: "0cpu.bin",
    size: 0x2000,
    crc32: 0xA962E6AF,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static O18: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0xC000, len: 0x2000, mode: ChunkMode::Linear }];
static E163: &[RomEntry] = &[RomEntry {
    name: "epr-7498a.3",
    size: 0x2000,
    crc32: 0xC198205C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E164: &[RomEntry] = &[
    RomEntry { name: "4.bin", size: 0x8000, crc32: 0x8B3124E6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5.bin",
        size: 0x8000,
        crc32: 0xB75278E7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static O19: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x4000, dst_off: 0x8000, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x4000, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xC000, dst_off: 0xC000, len: 0x4000, mode: ChunkMode::Linear },
];
static R60: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E161 },
    RomRegionDesc { name: "unk", total_size: 0x2000, fill_byte: 0x00, entries: E162 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E163 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E58 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E164 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E34 },
];
static RL60: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "unk", logical_size: 0x10000, fill_byte: 0x00, ops: O18 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O19 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBOYUB: RomSetDesc = RomSetDesc {
    shortname: "wboyub",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy (US bootleg)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R60,
};
static LAY_WBOYUB: SetRomLayout = SetRomLayout { shortname: "wboyub", regions: RL60 };
static E165: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x4000, crc32: 0x67D5AF52, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x4000,
        crc32: 0xE0D36862,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x4000,
        crc32: 0x8DBA0AAD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E166: &[RomEntry] = &[RomEntry {
    name: "14.bin",
    size: 0x2000,
    crc32: 0x78AE1E7B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E167: &[RomEntry] = &[
    RomEntry { name: "9.bin", size: 0x2000, crc32: 0x08D609CA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "8.bin",
        size: 0x2000,
        crc32: 0x6F61FDF1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x2000,
        crc32: 0x6A0D2C2D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x2000,
        crc32: 0xA8E281C7,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x2000,
        crc32: 0x89305DF4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x2000,
        crc32: 0x60F806B1,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E168: &[RomEntry] = &[
    RomEntry { name: "4.bin", size: 0x4000, crc32: 0xC2891722, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6.bin",
        size: 0x4000,
        crc32: 0x2D3A421B,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x4000,
        crc32: 0x8D622C50,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x4000,
        crc32: 0x007C2F1B,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static E169: &[RomEntry] = &[RomEntry {
    name: "pr-5317.76",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static E170: &[RomEntry] = &[RomEntry {
    name: "tbp24s10n",
    size: 0x100,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
}];
static R61: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC000, fill_byte: 0x00, entries: E165 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E166 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E167 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E168 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E169 },
    RomRegionDesc { name: "decryption_prom", total_size: 0x100, fill_byte: 0x00, entries: E170 },
    RomRegionDesc { name: "decryption_pal", total_size: 0xCC, fill_byte: 0x00, entries: E42 },
];
static RL61: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "decryption_prom", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "decryption_pal", logical_size: 0xCC, fill_byte: 0x00, ops: O5 },
];
static SET_WBOYBLT: RomSetDesc = RomSetDesc {
    shortname: "wboyblt",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy (Tecfri bootleg)",
    year: "1986",
    manufacturer: "bootleg (Tecfri)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R61,
};
static LAY_WBOYBLT: SetRomLayout = SetRomLayout { shortname: "wboyblt", regions: RL61 };
static E171: &[RomEntry] = &[
    RomEntry {
        name: "bg.116",
        size: 0x4000,
        crc32: 0xA99B231A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg.109",
        size: 0x4000,
        crc32: 0xA6B573D5,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];
static E172: &[RomEntry] = &[RomEntry {
    name: "317-0029.key",
    size: 0x2000,
    crc32: 0x350D7F93,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E173: &[RomEntry] = &[RomEntry {
    name: "bg.120",
    size: 0x2000,
    crc32: 0xD848FAFF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E174: &[RomEntry] = &[
    RomEntry { name: "bg.62", size: 0x2000, crc32: 0x7E3EA4EB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "bg.61",
        size: 0x2000,
        crc32: 0x4DD3D39D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg.64",
        size: 0x2000,
        crc32: 0x17368663,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg.63",
        size: 0x2000,
        crc32: 0x0C8BC404,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg.66",
        size: 0x2000,
        crc32: 0x2B7DC4FA,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg.65",
        size: 0x2000,
        crc32: 0xED121306,
        offset: 0xA000,
        flags: RomFlags::NONE,
    },
];
static E175: &[RomEntry] = &[
    RomEntry {
        name: "bg.117",
        size: 0x4000,
        crc32: 0xE99CC920,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg.04",
        size: 0x4000,
        crc32: 0x213057F8,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg.110",
        size: 0x4000,
        crc32: 0x064C812C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bg.05",
        size: 0x4000,
        crc32: 0x02E0B040,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];
static R62: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8000, fill_byte: 0x00, entries: E171 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E172 },
    RomRegionDesc { name: "soundcpu", total_size: 0x2000, fill_byte: 0x00, entries: E173 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E174 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E175 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E147 },
];
static RL62: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_BLOCKGAL: RomSetDesc = RomSetDesc {
    shortname: "blockgal",
    parent: None,
    bios: None,
    description: "Block Gal (MC-8123B, 317-0029)",
    year: "1987",
    manufacturer: "Sega / Vic Tokai",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R62,
};
static LAY_BLOCKGAL: SetRomLayout = SetRomLayout { shortname: "blockgal", regions: RL62 };
static E176: &[RomEntry] = &[
    RomEntry {
        name: "epr-6790a.1",
        size: 0x8000,
        crc32: 0x59195BB9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6789a.2",
        size: 0x8000,
        crc32: 0x83E1D18A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6788a.3",
        size: 0x8000,
        crc32: 0x6ECEFD57,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E177: &[RomEntry] = &[RomEntry {
    name: "epr-6787.120",
    size: 0x8000,
    crc32: 0xB64AC7F0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E178: &[RomEntry] = &[
    RomEntry {
        name: "epr-6795.62",
        size: 0x4000,
        crc32: 0x58A3D038,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6796.61",
        size: 0x4000,
        crc32: 0xD8B08A55,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6793.64",
        size: 0x4000,
        crc32: 0x487407C2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6794.63",
        size: 0x4000,
        crc32: 0x89EB3793,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6791.66",
        size: 0x4000,
        crc32: 0xA7DCD042,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6792.65",
        size: 0x4000,
        crc32: 0xD0BE5E33,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
];
static O20: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x4000, dst_off: 0x4000, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xC000, dst_off: 0xC000, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x4000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x14000, dst_off: 0x14000, len: 0x4000, mode: ChunkMode::Linear },
];
static E179: &[RomEntry] = &[
    RomEntry {
        name: "epr-6778.117",
        size: 0x8000,
        crc32: 0x0AF61AEE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6777.110",
        size: 0x8000,
        crc32: 0x91D7A197,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6780.4",
        size: 0x8000,
        crc32: 0x55B31DF5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-6779.5",
        size: 0x8000,
        crc32: 0xE03A2B28,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E180: &[RomEntry] = &[
    RomEntry {
        name: "pr7036.3",
        size: 0x100,
        crc32: 0x146F16FB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr7035.2",
        size: 0x100,
        crc32: 0x50B201ED,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr7034.1",
        size: 0x100,
        crc32: 0xDFB5F139,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static E181: &[RomEntry] = &[RomEntry {
    name: "pr5317p.4",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R63: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E176 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E177 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E178 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E179 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E180 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E181 },
];
static RL63: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O20 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_HVYMETAL: RomSetDesc = RomSetDesc {
    shortname: "hvymetal",
    parent: None,
    bios: None,
    description: "Heavy Metal (315-5135)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R63,
};
static LAY_HVYMETAL: SetRomLayout = SetRomLayout { shortname: "hvymetal", regions: RL63 };
static E182: &[RomEntry] = &[
    RomEntry {
        name: "epr-10255.1",
        size: 0x8000,
        crc32: 0x89282A6B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10254.2",
        size: 0x8000,
        crc32: 0x2826B6D8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10253.3",
        size: 0x8000,
        crc32: 0x7911260F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E183: &[RomEntry] = &[RomEntry {
    name: "epr-10243.120",
    size: 0x4000,
    crc32: 0x87220660,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O21: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x4000, mode: ChunkMode::Linear }];
static E184: &[RomEntry] = &[
    RomEntry {
        name: "epr-10249.61",
        size: 0x4000,
        crc32: 0x4E0AD0F2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10248.64",
        size: 0x4000,
        crc32: 0x3515D124,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10247.66",
        size: 0x4000,
        crc32: 0x541E1555,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E185: &[RomEntry] = &[
    RomEntry {
        name: "epr-10234.117",
        size: 0x8000,
        crc32: 0x8A6AED33,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10233.110",
        size: 0x8000,
        crc32: 0xC52784D3,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10236.04",
        size: 0x8000,
        crc32: 0xB35AB227,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10235.5",
        size: 0x8000,
        crc32: 0x006A3151,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E186: &[RomEntry] = &[
    RomEntry {
        name: "pr-7345.3",
        size: 0x100,
        crc32: 0x8EEE0F72,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr-7344.2",
        size: 0x100,
        crc32: 0x3E7BABD7,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr-7343.1",
        size: 0x100,
        crc32: 0x371C44A6,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static E187: &[RomEntry] = &[RomEntry {
    name: "pr5317.4",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R64: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E182 },
    RomRegionDesc { name: "soundcpu", total_size: 0x4000, fill_byte: 0x00, entries: E183 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E184 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E185 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E186 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E187 },
];
static RL64: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O21 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_GARDIA: RomSetDesc = RomSetDesc {
    shortname: "gardia",
    parent: None,
    bios: None,
    description: "Gardia (317-0006)",
    year: "1986",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R64,
};
static LAY_GARDIA: SetRomLayout = SetRomLayout { shortname: "gardia", regions: RL64 };
static E188: &[RomEntry] = &[
    RomEntry {
        name: "brain.1",
        size: 0x8000,
        crc32: 0x2D2AEC31,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brain.2",
        size: 0x8000,
        crc32: 0x810A8AB5,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brain.3",
        size: 0x8000,
        crc32: 0x9A225634,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static O22: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x18000, len: 0x8000, mode: ChunkMode::Linear },
];
static E189: &[RomEntry] = &[RomEntry {
    name: "brain.120",
    size: 0x8000,
    crc32: 0xC7E50278,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E190: &[RomEntry] = &[
    RomEntry {
        name: "brain.62",
        size: 0x4000,
        crc32: 0x7DCE2302,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brain.64",
        size: 0x4000,
        crc32: 0x7CE03FD3,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brain.66",
        size: 0x4000,
        crc32: 0xEA54323F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E191: &[RomEntry] = &[
    RomEntry {
        name: "brain.117",
        size: 0x8000,
        crc32: 0x92FF71A4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brain.110",
        size: 0x8000,
        crc32: 0xA1B847EC,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brain.4",
        size: 0x8000,
        crc32: 0xFD2EA53B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static O23: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
];
static E192: &[RomEntry] = &[
    RomEntry {
        name: "bprom.3",
        size: 0x100,
        crc32: 0x8EEE0F72,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "bprom.2",
        size: 0x100,
        crc32: 0x3E7BABD7,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "bprom.1",
        size: 0x100,
        crc32: 0x371C44A6,
        offset: 0x200,
        flags: RomFlags::BAD_DUMP,
    },
];
static R65: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E188 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E189 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E190 },
    RomRegionDesc { name: "sprites", total_size: 0x18000, fill_byte: 0x00, entries: E191 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E192 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E147 },
];
static RL65: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_BRAIN: RomSetDesc = RomSetDesc {
    shortname: "brain",
    parent: None,
    bios: None,
    description: "Brain",
    year: "1986",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R65,
};
static LAY_BRAIN: SetRomLayout = SetRomLayout { shortname: "brain", regions: RL65 };
static E193: &[RomEntry] = &[
    RomEntry {
        name: "epr-7124.ic90",
        size: 0x8000,
        crc32: 0x678D5C41,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7125.ic91",
        size: 0x8000,
        crc32: 0xF5283498,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7126.ic92",
        size: 0x8000,
        crc32: 0xDBD192AB,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E194: &[RomEntry] = &[RomEntry {
    name: "epr-7130.ic126",
    size: 0x8000,
    crc32: 0x346AF118,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E195: &[RomEntry] = &[RomEntry {
    name: "315-5151.ic74",
    size: 0x1000,
    crc32: 0x1377A6EF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E196: &[RomEntry] = &[
    RomEntry {
        name: "epr-7127.ic4",
        size: 0x8000,
        crc32: 0x1E708F6D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7128.ic5",
        size: 0x8000,
        crc32: 0xB922E787,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7129.ic6",
        size: 0x8000,
        crc32: 0xBD3B6E6E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E197: &[RomEntry] = &[
    RomEntry {
        name: "epr-7121.ic87",
        size: 0x8000,
        crc32: 0xF2B88F73,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7120.ic86",
        size: 0x8000,
        crc32: 0x517D7FD3,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7123.ic89",
        size: 0x8000,
        crc32: 0x8F16A303,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7122.ic88",
        size: 0x8000,
        crc32: 0x7C93F160,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E198: &[RomEntry] = &[
    RomEntry {
        name: "pr7119.ic20",
        size: 0x100,
        crc32: 0xB2A8260F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr7118.ic14",
        size: 0x100,
        crc32: 0x693E20C7,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr7117.ic8",
        size: 0x100,
        crc32: 0x4124307E,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static E199: &[RomEntry] = &[RomEntry {
    name: "pr5317.ic28",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E200: &[RomEntry] = &[
    RomEntry {
        name: "315-5152.ic10",
        size: 0x104,
        crc32: 0x2C9229B4,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "315-5138.ic11",
        size: 0x104,
        crc32: 0xDD223015,
        offset: 0x104,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "315-5139.ic50",
        size: 0xE7,
        crc32: 0x943D91B0,
        offset: 0x208,
        flags: RomFlags::OPTIONAL,
    },
];
static O24: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x104, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x104, dst_off: 0x0, len: 0x104, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x208, dst_off: 0x0, len: 0xE7, mode: ChunkMode::Linear },
];
static R66: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E193 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E194 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E195 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E196 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E197 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E198 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E199 },
    RomRegionDesc { name: "plds", total_size: 0x2EF, fill_byte: 0x00, entries: E200 },
];
static RL66: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x618, fill_byte: 0x00, ops: O24 },
];
static SET_CHOPLIFT: RomSetDesc = RomSetDesc {
    shortname: "choplift",
    parent: None,
    bios: None,
    description: "Choplifter (8751 315-5151)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R66,
};
static LAY_CHOPLIFT: SetRomLayout = SetRomLayout { shortname: "choplift", regions: RL66 };
static E201: &[RomEntry] = &[
    RomEntry {
        name: "epr-7152.ic90",
        size: 0x8000,
        crc32: 0xFE49D83E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7153.ic91",
        size: 0x8000,
        crc32: 0x48697666,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7154.ic92",
        size: 0x8000,
        crc32: 0x56D6222A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R67: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E201 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E194 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E196 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E197 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E198 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E199 },
    RomRegionDesc { name: "plds", total_size: 0x2EF, fill_byte: 0x00, entries: E200 },
];
static RL67: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x618, fill_byte: 0x00, ops: O24 },
];
static SET_CHOPLIFTU: RomSetDesc = RomSetDesc {
    shortname: "chopliftu",
    parent: Some("choplift"),
    bios: None,
    description: "Choplifter (unprotected)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R67,
};
static LAY_CHOPLIFTU: SetRomLayout = SetRomLayout { shortname: "chopliftu", regions: RL67 };
static E202: &[RomEntry] = &[
    RomEntry {
        name: "ep7124bl.90",
        size: 0x8000,
        crc32: 0x71A37932,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7125.91",
        size: 0x8000,
        crc32: 0xF5283498,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7126.92",
        size: 0x8000,
        crc32: 0xDBD192AB,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E203: &[RomEntry] = &[RomEntry {
    name: "epr-7130.126",
    size: 0x8000,
    crc32: 0x346AF118,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E204: &[RomEntry] = &[
    RomEntry {
        name: "epr-7127.4",
        size: 0x8000,
        crc32: 0x1E708F6D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7128.5",
        size: 0x8000,
        crc32: 0xB922E787,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7129.6",
        size: 0x8000,
        crc32: 0xBD3B6E6E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E205: &[RomEntry] = &[
    RomEntry {
        name: "epr-7121.87",
        size: 0x8000,
        crc32: 0xF2B88F73,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7120.86",
        size: 0x8000,
        crc32: 0x517D7FD3,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7123.89",
        size: 0x8000,
        crc32: 0x8F16A303,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7122.88",
        size: 0x8000,
        crc32: 0x7C93F160,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E206: &[RomEntry] = &[
    RomEntry {
        name: "pr7119.20",
        size: 0x100,
        crc32: 0xB2A8260F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr7118.14",
        size: 0x100,
        crc32: 0x693E20C7,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr7117.8",
        size: 0x100,
        crc32: 0x4124307E,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static E207: &[RomEntry] = &[RomEntry {
    name: "pr5317.28",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E208: &[RomEntry] = &[
    RomEntry {
        name: "pal16r4.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "pal16r4.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x1,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "pal16l8.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x2,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
];
static O25: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x1, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x2, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
];
static E209: &[RomEntry] = &[
    RomEntry {
        name: "pal16r4.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "pal16l8.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x1,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
];
static O26: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x1, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
];
static E210: &[RomEntry] = &[
    RomEntry {
        name: "pal20r4.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "pal16l8.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x1,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "pal16l8.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x2,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "pal16l8.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x3,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "pal16l8.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x4,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
];
static O27: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x1, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x2, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x3, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x4, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
];
static E211: &[RomEntry] = &[
    RomEntry {
        name: "pal16r4a.ic9",
        size: 0x104,
        crc32: 0xDD223015,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16r4a.ic10",
        size: 0x104,
        crc32: 0x2C9229B4,
        offset: 0x104,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16r4a-chopbl1.bin",
        size: 0x104,
        crc32: 0xE1628A8E,
        offset: 0x208,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16l8a-chopbl2.bin",
        size: 0x104,
        crc32: 0xAFA7425D,
        offset: 0x30C,
        flags: RomFlags::OPTIONAL,
    },
];
static O28: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x104, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x104, dst_off: 0x104, len: 0x104, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x208, dst_off: 0x208, len: 0x104, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x30C, dst_off: 0x30C, len: 0x104, mode: ChunkMode::Linear },
];
static R68: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E202 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E203 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E204 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E205 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E206 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E207 },
    RomRegionDesc { name: "plds_main", total_size: 0x3, fill_byte: 0x00, entries: E208 },
    RomRegionDesc { name: "plds_600a", total_size: 0x2, fill_byte: 0x00, entries: E209 },
    RomRegionDesc { name: "plds_600b", total_size: 0x5, fill_byte: 0x00, entries: E210 },
    RomRegionDesc { name: "plds_unk", total_size: 0x410, fill_byte: 0x00, entries: E211 },
];
static RL68: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds_main", logical_size: 0x3, fill_byte: 0x00, ops: O25 },
    RegionLayout { name: "plds_600a", logical_size: 0x2, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "plds_600b", logical_size: 0x5, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "plds_unk", logical_size: 0x410, fill_byte: 0x00, ops: O28 },
];
static SET_CHOPLIFTBL: RomSetDesc = RomSetDesc {
    shortname: "chopliftbl",
    parent: Some("choplift"),
    bios: None,
    description: "Choplifter (bootleg)",
    year: "1985",
    manufacturer: "bootleg",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R68,
};
static LAY_CHOPLIFTBL: SetRomLayout = SetRomLayout { shortname: "chopliftbl", regions: RL68 };
static E212: &[RomEntry] = &[
    RomEntry {
        name: "epr-7100.ic18",
        size: 0x8000,
        crc32: 0x268ECB1D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7101.ic91",
        size: 0x8000,
        crc32: 0xEBF5FF72,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7102.ic92",
        size: 0x8000,
        crc32: 0xC890A4AD,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E213: &[RomEntry] = &[RomEntry {
    name: "epr-7043.ic126",
    size: 0x8000,
    crc32: 0x99A368AB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E214: &[RomEntry] = &[RomEntry {
    name: "315-5159a.ic74",
    size: 0x1000,
    crc32: 0x1F774912,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E215: &[RomEntry] = &[
    RomEntry {
        name: "epr-7040.ic4",
        size: 0x8000,
        crc32: 0xF30769FA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7041.ic5",
        size: 0x8000,
        crc32: 0xF3E273F9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7042.ic6",
        size: 0x8000,
        crc32: 0x6841C917,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E216: &[RomEntry] = &[
    RomEntry {
        name: "epr-7110.ic26",
        size: 0x8000,
        crc32: 0x5D1A5048,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7106.ic22",
        size: 0x8000,
        crc32: 0xAE7AB7A2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7108.ic24",
        size: 0x8000,
        crc32: 0x816180AC,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7104.ic20",
        size: 0x8000,
        crc32: 0x84A679C5,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7109.ic25",
        size: 0x8000,
        crc32: 0x097F7481,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7105.ic21",
        size: 0x8000,
        crc32: 0x13111729,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7107.ic23",
        size: 0x8000,
        crc32: 0x8F50EA24,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static O29: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x18000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x28000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x30000, len: 0x8000, mode: ChunkMode::Linear },
];
static E217: &[RomEntry] = &[
    RomEntry {
        name: "epr-7113.ic20",
        size: 0x100,
        crc32: 0x5C0E1360,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7112.ic14",
        size: 0x100,
        crc32: 0x46FBD351,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7111.ic8",
        size: 0x100,
        crc32: 0x8123B6B9,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static E218: &[RomEntry] = &[RomEntry {
    name: "pr5317.ic37",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E219: &[RomEntry] = &[
    RomEntry {
        name: "315-5137.ic10",
        size: 0x104,
        crc32: 0x6FFD9E6F,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "315-5138.ic11",
        size: 0x104,
        crc32: 0xDD223015,
        offset: 0x104,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "315-5139.ic50",
        size: 0xE7,
        crc32: 0x943D91B0,
        offset: 0x208,
        flags: RomFlags::OPTIONAL,
    },
];
static O30: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x104, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x104, dst_off: 0x200, len: 0x104, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x208, dst_off: 0x400, len: 0xE7, mode: ChunkMode::Linear },
];
static R69: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E212 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E213 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E214 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E215 },
    RomRegionDesc { name: "sprites", total_size: 0x38000, fill_byte: 0xFF, entries: E216 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E217 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E218 },
    RomRegionDesc { name: "plds", total_size: 0x2EF, fill_byte: 0x00, entries: E219 },
];
static RL69: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0xFF, ops: O29 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x1000, fill_byte: 0x00, ops: O30 },
];
static SET_SHTNGMST: RomSetDesc = RomSetDesc {
    shortname: "shtngmst",
    parent: None,
    bios: None,
    description: "Shooting Master (8751 315-5159a)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R69,
};
static LAY_SHTNGMST: SetRomLayout = SetRomLayout { shortname: "shtngmst", regions: RL69 };
static E220: &[RomEntry] = &[
    RomEntry {
        name: "gardiabl.5",
        size: 0x8000,
        crc32: 0x207F9CBB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gardiabl.6",
        size: 0x8000,
        crc32: 0xB2ED05DC,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gardiabl.7",
        size: 0x8000,
        crc32: 0x0A490588,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E221: &[RomEntry] = &[
    RomEntry {
        name: "gardiabl.8",
        size: 0x4000,
        crc32: 0x367C9A17,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gardiabl.9",
        size: 0x4000,
        crc32: 0x1540FD30,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gardiabl.10",
        size: 0x4000,
        crc32: 0xE5C9AF10,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R70: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E220 },
    RomRegionDesc { name: "soundcpu", total_size: 0x4000, fill_byte: 0x00, entries: E183 },
    RomRegionDesc { name: "tiles", total_size: 0xC000, fill_byte: 0x00, entries: E221 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E185 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E186 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E187 },
];
static RL70: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O21 },
    RegionLayout { name: "tiles", logical_size: 0xC000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_GARDIAB: RomSetDesc = RomSetDesc {
    shortname: "gardiab",
    parent: Some("gardia"),
    bios: None,
    description: "Gardia (317-0007?, bootleg)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R70,
};
static LAY_GARDIAB: SetRomLayout = SetRomLayout { shortname: "gardiab", regions: RL70 };
static E222: &[RomEntry] = &[
    RomEntry {
        name: "epr-10250.ic90",
        size: 0x8000,
        crc32: 0xC97943A7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10251.ic91",
        size: 0x8000,
        crc32: 0xB2ED05DC,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10252.ic92",
        size: 0x8000,
        crc32: 0x0A490588,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E223: &[RomEntry] = &[RomEntry {
    name: "epr-10243.ic126",
    size: 0x4000,
    crc32: 0x87220660,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E224: &[RomEntry] = &[
    RomEntry {
        name: "epr-10240.ic4",
        size: 0x8000,
        crc32: 0x998CE090,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10241.ic5",
        size: 0x8000,
        crc32: 0x81AB0B07,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10242.ic6",
        size: 0x8000,
        crc32: 0x2DC4C4C7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E225: &[RomEntry] = &[
    RomEntry {
        name: "epr-10234.ic87",
        size: 0x8000,
        crc32: 0x8A6AED33,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10233.ic86",
        size: 0x8000,
        crc32: 0xC52784D3,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10236.ic89",
        size: 0x8000,
        crc32: 0xB35AB227,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10235.ic88",
        size: 0x8000,
        crc32: 0x006A3151,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E226: &[RomEntry] = &[
    RomEntry {
        name: "pr-7345.ic20",
        size: 0x100,
        crc32: 0x8EEE0F72,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr-7344.ic14",
        size: 0x100,
        crc32: 0x3E7BABD7,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr-7343.ic8",
        size: 0x100,
        crc32: 0x371C44A6,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static E227: &[RomEntry] = &[
    RomEntry {
        name: "315-5137.bin",
        size: 0x104,
        crc32: 0x6FFD9E6F,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "315-5138.bin",
        size: 0x104,
        crc32: 0xDD223015,
        offset: 0x104,
        flags: RomFlags::OPTIONAL,
    },
];
static O31: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x104, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x104, dst_off: 0x0, len: 0x104, mode: ChunkMode::Linear },
];
static R71: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E222 },
    RomRegionDesc { name: "soundcpu", total_size: 0x4000, fill_byte: 0x00, entries: E223 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E224 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E225 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E226 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E199 },
    RomRegionDesc { name: "plds", total_size: 0x208, fill_byte: 0x00, entries: E227 },
];
static RL71: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O21 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x400, fill_byte: 0x00, ops: O31 },
];
static SET_GARDIAJ: RomSetDesc = RomSetDesc {
    shortname: "gardiaj",
    parent: Some("gardia"),
    bios: None,
    description: "Gardia (Japan, 317-0006)",
    year: "1986",
    manufacturer: "Coreland / Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R71,
};
static LAY_GARDIAJ: SetRomLayout = SetRomLayout { shortname: "gardiaj", regions: RL71 };
static E228: &[RomEntry] = &[
    RomEntry {
        name: "epr-7580.90",
        size: 0x8000,
        crc32: 0xD69927A5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7579.91",
        size: 0x8000,
        crc32: 0x8A6F4B00,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static O32: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
];
static E229: &[RomEntry] = &[
    RomEntry {
        name: "epr-7581.4",
        size: 0x8000,
        crc32: 0xD95565FD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7582.5",
        size: 0x8000,
        crc32: 0x560CBAC0,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7607.6",
        size: 0x8000,
        crc32: 0xBD36DF03,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E230: &[RomEntry] = &[RomEntry {
    name: "pr-5317.28",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R72: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0x00, entries: E228 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E155 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E229 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E157 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E226 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E230 },
];
static RL72: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O15 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBOYSYS2: RomSetDesc = RomSetDesc {
    shortname: "wboysys2",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy (system 2, set 1, 315-5177)",
    year: "1986",
    manufacturer: "Escape (Sega license)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R72,
};
static LAY_WBOYSYS2: SetRomLayout = SetRomLayout { shortname: "wboysys2", regions: RL72 };
static E231: &[RomEntry] = &[
    RomEntry {
        name: "epr-7625.90",
        size: 0x8000,
        crc32: 0x43B3D155,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7626.91",
        size: 0x8000,
        crc32: 0x8A6F4B00,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E232: &[RomEntry] = &[
    RomEntry {
        name: "pr-7345.20",
        size: 0x100,
        crc32: 0x8EEE0F72,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr-7344.14",
        size: 0x100,
        crc32: 0x3E7BABD7,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr-7343.8",
        size: 0x100,
        crc32: 0x371C44A6,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static R73: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0x00, entries: E231 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E155 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E229 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E157 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E232 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E230 },
];
static RL73: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O15 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBOYSYS2A: RomSetDesc = RomSetDesc {
    shortname: "wboysys2a",
    parent: Some("wboy"),
    bios: None,
    description: "Wonder Boy (system 2, set 2, 315-5176)",
    year: "1986",
    manufacturer: "Escape (Sega license)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R73,
};
static LAY_WBOYSYS2A: SetRomLayout = SetRomLayout { shortname: "wboysys2a", regions: RL73 };
static E233: &[RomEntry] = &[
    RomEntry {
        name: "epr-10961.ic90",
        size: 0x8000,
        crc32: 0x5C71C203,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10962.ic91",
        size: 0x8000,
        crc32: 0xDB9080E3,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10963.ic92",
        size: 0x8000,
        crc32: 0xD17AD93F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E234: &[RomEntry] = &[RomEntry {
    name: "317-0040.key",
    size: 0x2000,
    crc32: 0xE2B67FD6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E235: &[RomEntry] = &[RomEntry {
    name: "epr-10967.ic126",
    size: 0x8000,
    crc32: 0x97966BF2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E236: &[RomEntry] = &[
    RomEntry {
        name: "epr-10964.ic4",
        size: 0x8000,
        crc32: 0x25AF5C93,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10965.ic5",
        size: 0x8000,
        crc32: 0xCC8EB99A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10966.ic6",
        size: 0x8000,
        crc32: 0x7ECF2459,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E237: &[RomEntry] = &[
    RomEntry {
        name: "epr-10958.ic87",
        size: 0x8000,
        crc32: 0xBB62DBC8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10957.ic86",
        size: 0x8000,
        crc32: 0x4EC56860,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10960.ic89",
        size: 0x8000,
        crc32: 0x880E0D44,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10959.ic88",
        size: 0x8000,
        crc32: 0x4DEDA48F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E238: &[RomEntry] = &[
    RomEntry {
        name: "pr10956.ic20",
        size: 0x100,
        crc32: 0xFD1BBA8A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr10955.ic14",
        size: 0x100,
        crc32: 0x72B35DF7,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr10954.ic8",
        size: 0x100,
        crc32: 0xB7984867,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static E239: &[RomEntry] = &[RomEntry {
    name: "pr-5317.ic28",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R74: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E233 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E234 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E235 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E236 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E237 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E238 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E239 },
];
static RL74: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_TOKISENS: RomSetDesc = RomSetDesc {
    shortname: "tokisens",
    parent: None,
    bios: None,
    description: "Toki no Senshi - Chrono Soldier (MC-8123, 317-0040)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R74,
};
static LAY_TOKISENS: SetRomLayout = SetRomLayout { shortname: "tokisens", regions: RL74 };
static E240: &[RomEntry] = &[
    RomEntry { name: "ic90", size: 0x8000, crc32: 0x1466B61D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic91",
        size: 0x8000,
        crc32: 0xA8479F91,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic92",
        size: 0x8000,
        crc32: 0xB7193B39,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E241: &[RomEntry] = &[
    RomEntry { name: "ic4", size: 0x8000, crc32: 0x9013B85C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic5",
        size: 0x8000,
        crc32: 0xE4755CC6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic6",
        size: 0x8000,
        crc32: 0x5BBFBDCC,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E242: &[RomEntry] = &[
    RomEntry { name: "ic87", size: 0x8000, crc32: 0xFC2BCBD7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "epr-10957.ic86",
        size: 0x8000,
        crc32: 0x4EC56860,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10960.ic89",
        size: 0x8000,
        crc32: 0x880E0D44,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10959.ic88",
        size: 0x8000,
        crc32: 0x4DEDA48F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E243: &[RomEntry] = &[
    RomEntry { name: "ic20", size: 0x100, crc32: 0x8EEE0F72, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "ic14", size: 0x100, crc32: 0x3E7BABD7, offset: 0x100, flags: RomFlags::NONE },
    RomEntry { name: "ic8", size: 0x100, crc32: 0x371C44A6, offset: 0x200, flags: RomFlags::NONE },
];
static R75: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E240 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E235 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E241 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E242 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E243 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E239 },
];
static RL75: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_TOKISENSA: RomSetDesc = RomSetDesc {
    shortname: "tokisensa",
    parent: Some("tokisens"),
    bios: None,
    description: "Toki no Senshi - Chrono Soldier (prototype?)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R75,
};
static LAY_TOKISENSA: SetRomLayout = SetRomLayout { shortname: "tokisensa", regions: RL75 };
static E244: &[RomEntry] = &[
    RomEntry {
        name: "epr-11031a.90",
        size: 0x8000,
        crc32: 0xBD3349E5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11032.91",
        size: 0x8000,
        crc32: 0x9D03BDB2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11033.92",
        size: 0x8000,
        crc32: 0x7076905C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E245: &[RomEntry] = &[RomEntry {
    name: "317-0043.key",
    size: 0x2000,
    crc32: 0xE354ABFC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E246: &[RomEntry] = &[RomEntry {
    name: "epr-11037.126",
    size: 0x8000,
    crc32: 0x7A4EE585,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E247: &[RomEntry] = &[
    RomEntry {
        name: "epr-11034.4",
        size: 0x8000,
        crc32: 0x37A2077D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11035.5",
        size: 0x8000,
        crc32: 0xCDF2A21B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11036.6",
        size: 0x8000,
        crc32: 0x644687FA,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E248: &[RomEntry] = &[
    RomEntry {
        name: "epr-11028.87",
        size: 0x8000,
        crc32: 0xAF0B3972,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11027.86",
        size: 0x8000,
        crc32: 0x277D8F1D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11030.89",
        size: 0x8000,
        crc32: 0xF05FFC76,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11029.88",
        size: 0x8000,
        crc32: 0xCEDC9C61,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E249: &[RomEntry] = &[
    RomEntry {
        name: "pr11026.20",
        size: 0x100,
        crc32: 0x27057298,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr11025.14",
        size: 0x100,
        crc32: 0x41E4D86B,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr11024.8",
        size: 0x100,
        crc32: 0x08D71954,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static E250: &[RomEntry] = &[RomEntry {
    name: "pr5317.37",
    size: 0x100,
    crc32: 0x648350B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R76: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E244 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E245 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E246 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E247 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E248 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E250 },
];
static RL76: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBML: RomSetDesc = RomSetDesc {
    shortname: "wbml",
    parent: None,
    bios: None,
    description: "Wonder Boy: Monster Land (Japan New Ver., MC-8123, 317-0043)",
    year: "1987",
    manufacturer: "Sega / Westone",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R76,
};
static LAY_WBML: SetRomLayout = SetRomLayout { shortname: "wbml", regions: RL76 };
static E251: &[RomEntry] = &[
    RomEntry {
        name: "epr-11031.90",
        size: 0x8000,
        crc32: 0x497EBFB4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11032.91",
        size: 0x8000,
        crc32: 0x9D03BDB2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11033.92",
        size: 0x8000,
        crc32: 0x7076905C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R77: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E251 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E245 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E246 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E247 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E248 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E250 },
];
static RL77: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBMLJO: RomSetDesc = RomSetDesc {
    shortname: "wbmljo",
    parent: Some("wbml"),
    bios: None,
    description: "Wonder Boy: Monster Land (Japan Old Ver., MC-8123, 317-0043)",
    year: "1987",
    manufacturer: "Sega / Westone",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R77,
};
static LAY_WBMLJO: SetRomLayout = SetRomLayout { shortname: "wbmljo", regions: RL77 };
static E252: &[RomEntry] = &[
    RomEntry {
        name: "wbml.01",
        size: 0x10000,
        crc32: 0x66482638,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m-6.bin",
        size: 0x10000,
        crc32: 0x8C08CD11,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m-7.bin",
        size: 0x10000,
        crc32: 0x11881703,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static O33: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x30000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x38000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x18000, len: 0x8000, mode: ChunkMode::Linear },
];
static R78: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E252 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E246 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E247 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E248 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E250 },
];
static RL78: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBMLJB: RomSetDesc = RomSetDesc {
    shortname: "wbmljb",
    parent: Some("wbml"),
    bios: None,
    description: "Wonder Boy: Monster Land (Japan bootleg)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R78,
};
static LAY_WBMLJB: SetRomLayout = SetRomLayout { shortname: "wbmljb", regions: RL78 };
static E253: &[RomEntry] = &[
    RomEntry {
        name: "wbml.01",
        size: 0x10000,
        crc32: 0x66482638,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wbml.02",
        size: 0x10000,
        crc32: 0x48746BB6,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wbml.03",
        size: 0x10000,
        crc32: 0xD57BA8AA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E254: &[RomEntry] = &[
    RomEntry {
        name: "wbml.08",
        size: 0x8000,
        crc32: 0xBBEA6AFE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wbml.09",
        size: 0x8000,
        crc32: 0x77567D41,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wbml.10",
        size: 0x8000,
        crc32: 0xA52FFBDD,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R79: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E253 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E246 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E254 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E248 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E250 },
];
static RL79: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBMLB: RomSetDesc = RomSetDesc {
    shortname: "wbmlb",
    parent: Some("wbml"),
    bios: None,
    description: "Wonder Boy: Monster Land (English bootleg set 1)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R79,
};
static LAY_WBMLB: SetRomLayout = SetRomLayout { shortname: "wbmlb", regions: RL79 };
static E255: &[RomEntry] = &[
    RomEntry {
        name: "m5.e8",
        size: 0x10000,
        crc32: 0x66482638,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m6.f8",
        size: 0x10000,
        crc32: 0xC05E365A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m7.g8",
        size: 0x10000,
        crc32: 0xCB3EA856,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E256: &[RomEntry] = &[RomEntry {
    name: "m8",
    size: 0x8000,
    crc32: 0x7A4EE585,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static E257: &[RomEntry] = &[
    RomEntry {
        name: "m11.g19",
        size: 0x8000,
        crc32: 0xBBEA6AFE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m10.f19",
        size: 0x8000,
        crc32: 0x77567D41,
        offset: 0x8000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "m9.e19",
        size: 0x8000,
        crc32: 0xA52FFBDD,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E258: &[RomEntry] = &[
    RomEntry { name: "m2.b8", size: 0x8000, crc32: 0xAF0B3972, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "m1.a8",
        size: 0x8000,
        crc32: 0x0CF576D1,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m4.d8",
        size: 0x8000,
        crc32: 0xF05FFC76,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m3.c8",
        size: 0x8000,
        crc32: 0xCEDC9C61,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static R80: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E255 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E256 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E257 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E258 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E250 },
];
static RL80: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBMLB2: RomSetDesc = RomSetDesc {
    shortname: "wbmlb2",
    parent: Some("wbml"),
    bios: None,
    description: "Wonder Boy: Monster Land (English bootleg set 4)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R80,
};
static LAY_WBMLB2: SetRomLayout = SetRomLayout { shortname: "wbmlb2", regions: RL80 };
static E259: &[RomEntry] = &[
    RomEntry {
        name: "galaxy.ic90",
        size: 0x10000,
        crc32: 0x66482638,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxy.ic91",
        size: 0x10000,
        crc32: 0x89A8AB93,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxy.ic92",
        size: 0x8000,
        crc32: 0x39E07286,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static O34: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x30000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x38000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x18000, len: 0x8000, mode: ChunkMode::Linear },
];
static E260: &[RomEntry] = &[
    RomEntry {
        name: "galaxy.ic4",
        size: 0x8000,
        crc32: 0xAB75D056,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxy.ic6",
        size: 0x8000,
        crc32: 0x6BB5E601,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxy.ic5",
        size: 0x8000,
        crc32: 0x3C11D151,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R81: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x28000, fill_byte: 0x00, entries: E259 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E246 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E260 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E248 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E250 },
];
static RL81: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBMLBG: RomSetDesc = RomSetDesc {
    shortname: "wbmlbg",
    parent: Some("wbml"),
    bios: None,
    description: "Wonder Boy: Monster Land (English bootleg set 2)",
    year: "1987",
    manufacturer: "bootleg (Galaxy Electronics)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R81,
};
static LAY_WBMLBG: SetRomLayout = SetRomLayout { shortname: "wbmlbg", regions: RL81 };
static E261: &[RomEntry] = &[
    RomEntry { name: "3.k3", size: 0x10000, crc32: 0xB4F90ADC, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.k4",
        size: 0x10000,
        crc32: 0x1896C19B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.k4",
        size: 0x10000,
        crc32: 0x0E827F13,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E262: &[RomEntry] = &[RomEntry {
    name: "11.d9",
    size: 0x8000,
    crc32: 0x7A4EE585,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E263: &[RomEntry] = &[
    RomEntry { name: "8.y6", size: 0x8000, crc32: 0xAB75D056, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "9.y5",
        size: 0x8000,
        crc32: 0x6BB5E601,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.y5",
        size: 0x8000,
        crc32: 0x3C11D151,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E264: &[RomEntry] = &[
    RomEntry { name: "5.k2", size: 0x8000, crc32: 0xAF0B3972, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "4.k2",
        size: 0x8000,
        crc32: 0x277D8F1D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.k1",
        size: 0x8000,
        crc32: 0xF05FFC76,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.k1",
        size: 0x8000,
        crc32: 0xCEDC9C61,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E265: &[RomEntry] = &[
    RomEntry { name: "3.z8", size: 0x100, crc32: 0x27057298, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2.y8", size: 0x100, crc32: 0x41E4D86B, offset: 0x100, flags: RomFlags::NONE },
    RomEntry { name: "1.x8", size: 0x100, crc32: 0x08D71954, offset: 0x200, flags: RomFlags::NONE },
];
static R82: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E261 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E262 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E263 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E264 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E265 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E250 },
];
static RL82: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBMLBGE: RomSetDesc = RomSetDesc {
    shortname: "wbmlbge",
    parent: Some("wbml"),
    bios: None,
    description: "Wonder Boy: Monster Land (English bootleg set 3)",
    year: "1987",
    manufacturer: "bootleg (Gecas)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R82,
};
static LAY_WBMLBGE: SetRomLayout = SetRomLayout { shortname: "wbmlbge", regions: RL82 };
static E266: &[RomEntry] = &[
    RomEntry {
        name: "vc.ic90",
        size: 0x10000,
        crc32: 0x093C4852,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vc.ic91",
        size: 0x10000,
        crc32: 0x7E973ECE,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vc.ic92",
        size: 0x8000,
        crc32: 0x32661E7E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E267: &[RomEntry] = &[
    RomEntry {
        name: "vc.ic4",
        size: 0x8000,
        crc32: 0x820BEE59,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vc.ic5",
        size: 0x8000,
        crc32: 0xA9A1447E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vc.ic6",
        size: 0x8000,
        crc32: 0x359026A0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R83: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x28000, fill_byte: 0x00, entries: E266 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E246 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E267 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E248 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E250 },
];
static RL83: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBMLVC: RomSetDesc = RomSetDesc {
    shortname: "wbmlvc",
    parent: Some("wbml"),
    bios: None,
    description: "Wonder Boy: Monster Land (English, Virtual Console)",
    year: "2009",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R83,
};
static LAY_WBMLVC: SetRomLayout = SetRomLayout { shortname: "wbmlvc", regions: RL83 };
static E268: &[RomEntry] = &[
    RomEntry {
        name: "wbmlvcd.ic90",
        size: 0x8000,
        crc32: 0xF9C04C07,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wbmlvcd.ic91",
        size: 0x8000,
        crc32: 0x87167A57,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wbmlvcd.ic92",
        size: 0x8000,
        crc32: 0xFFB69E82,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R84: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E268 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E246 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E267 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E248 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E250 },
];
static RL84: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBMLVCD: RomSetDesc = RomSetDesc {
    shortname: "wbmlvcd",
    parent: Some("wbml"),
    bios: None,
    description: "Wonder Boy: Monster Land (decrypted bootleg of English, Virtual Console release)",
    year: "2009",
    manufacturer: "bootleg (mpatou)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R84,
};
static LAY_WBMLVCD: SetRomLayout = SetRomLayout { shortname: "wbmlvcd", regions: RL84 };
static E269: &[RomEntry] = &[
    RomEntry {
        name: "decrypted_epr-11031a.90",
        size: 0x8000,
        crc32: 0xABA42EB7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "decrypted_epr-11032.91",
        size: 0x8000,
        crc32: 0x1B158845,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "decrypted_epr-11033.92",
        size: 0x8000,
        crc32: 0x39E07286,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R85: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E269 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E246 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E247 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E248 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E250 },
];
static RL85: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBMLD: RomSetDesc = RomSetDesc {
    shortname: "wbmld",
    parent: Some("wbml"),
    bios: None,
    description: "Wonder Boy: Monster Land (decrypted bootleg of Japan New Ver., MC-8123, 317-0043)",
    year: "1987",
    manufacturer: "bootleg (mpatou)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R85,
};
static LAY_WBMLD: SetRomLayout = SetRomLayout { shortname: "wbmld", regions: RL85 };
static E270: &[RomEntry] = &[
    RomEntry {
        name: "decrypted_epr-11031.90",
        size: 0x8000,
        crc32: 0x940B35BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "decrypted_epr-11032.91",
        size: 0x8000,
        crc32: 0x1B158845,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "decrypted_epr-11033.92",
        size: 0x8000,
        crc32: 0x39E07286,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R86: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E270 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E246 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E247 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E248 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E250 },
];
static RL86: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBMLJOD: RomSetDesc = RomSetDesc {
    shortname: "wbmljod",
    parent: Some("wbml"),
    bios: None,
    description: "Wonder Boy: Monster Land (decrypted bootleg of Japan Old Ver., MC-8123, 317-0043)",
    year: "1987",
    manufacturer: "bootleg (mpatou)",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R86,
};
static LAY_WBMLJOD: SetRomLayout = SetRomLayout { shortname: "wbmljod", regions: RL86 };
static E271: &[RomEntry] = &[
    RomEntry { name: "6", size: 0x10000, crc32: 0x1ACE78A0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5",
        size: 0x10000,
        crc32: 0x5AA6A908,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4",
        size: 0x10000,
        crc32: 0xCB3EA856,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E272: &[RomEntry] =
    &[RomEntry { name: "11", size: 0x8000, crc32: 0x7A4EE585, offset: 0x0, flags: RomFlags::NONE }];
static E273: &[RomEntry] = &[
    RomEntry { name: "3", size: 0x8000, crc32: 0xAB75D056, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2", size: 0x8000, crc32: 0x6BB5E601, offset: 0x8000, flags: RomFlags::NONE },
    RomEntry { name: "1", size: 0x8000, crc32: 0x3C11D151, offset: 0x10000, flags: RomFlags::NONE },
];
static E274: &[RomEntry] = &[
    RomEntry { name: "9", size: 0x8000, crc32: 0xAF0B3972, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "10", size: 0x8000, crc32: 0x277D8F1D, offset: 0x8000, flags: RomFlags::NONE },
    RomEntry { name: "7", size: 0x8000, crc32: 0xF05FFC76, offset: 0x10000, flags: RomFlags::NONE },
    RomEntry { name: "8", size: 0x8000, crc32: 0xCEDC9C61, offset: 0x18000, flags: RomFlags::NONE },
];
static R87: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E271 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E272 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E273 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E274 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E250 },
];
static RL87: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_WBMLH: RomSetDesc = RomSetDesc {
    shortname: "wbmlh",
    parent: Some("wbml"),
    bios: None,
    description: "Wonder Boy: Monster Land (English, difficulty hack)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R87,
};
static LAY_WBMLH: SetRomLayout = SetRomLayout { shortname: "wbmlh", regions: RL87 };
static E275: &[RomEntry] = &[
    RomEntry {
        name: "epr-11661.90",
        size: 0x8000,
        crc32: 0xF3E394E2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11662.91",
        size: 0x8000,
        crc32: 0x0C2E4120,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11663.92",
        size: 0x8000,
        crc32: 0x4515EBAE,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E276: &[RomEntry] = &[RomEntry {
    name: "317-0064.key",
    size: 0x2000,
    crc32: 0xDA326F36,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E277: &[RomEntry] = &[RomEntry {
    name: "epr-11667.126",
    size: 0x8000,
    crc32: 0x110BABA9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E278: &[RomEntry] = &[
    RomEntry {
        name: "epr-11664.4",
        size: 0x8000,
        crc32: 0x1B1BC3D5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11665.5",
        size: 0x8000,
        crc32: 0x3659174A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11666.6",
        size: 0x8000,
        crc32: 0x99DCC793,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E279: &[RomEntry] = &[
    RomEntry {
        name: "epr-11658.87",
        size: 0x8000,
        crc32: 0x3B5A20F7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11657.86",
        size: 0x8000,
        crc32: 0x010F81A9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11660.89",
        size: 0x8000,
        crc32: 0xE1E2E7C5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11659.88",
        size: 0x8000,
        crc32: 0x286C7286,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E280: &[RomEntry] = &[
    RomEntry {
        name: "pr11656.20",
        size: 0x100,
        crc32: 0x640740EB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr11655.14",
        size: 0x100,
        crc32: 0xA0C3FA77,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr11654.8",
        size: 0x100,
        crc32: 0xBA624305,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];
static R88: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E275 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E276 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E277 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E278 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E279 },
    RomRegionDesc { name: "color_proms", total_size: 0x300, fill_byte: 0x00, entries: E280 },
    RomRegionDesc { name: "lookup_proms", total_size: 0x100, fill_byte: 0x00, entries: E207 },
];
static RL88: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O7 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O16 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "color_proms", logical_size: 0x300, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "lookup_proms", logical_size: 0x100, fill_byte: 0x00, ops: O3 },
];
static SET_UFOSENSI: RomSetDesc = RomSetDesc {
    shortname: "ufosensi",
    parent: None,
    bios: None,
    description: "Ufo Senshi Yohko Chan (MC-8123, 317-0064)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_sys1",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.096_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R88,
};
static LAY_UFOSENSI: SetRomLayout = SetRomLayout { shortname: "ufosensi", regions: RL88 };
static E281: &[RomEntry] = &[
    RomEntry {
        name: "epr-12908.ic32",
        size: 0x20000,
        crc32: 0xFC77CB91,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12907.ic31",
        size: 0x20000,
        crc32: 0xE5FCBAC6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12993.ic34",
        size: 0x20000,
        crc32: 0x487BC8FC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12992.ic33",
        size: 0x20000,
        crc32: 0x19B0084C,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static O35: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
];
static R89: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E281 }];
static RL89: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O35 }];
static SET_BLOXEEDC: RomSetDesc = RomSetDesc {
    shortname: "bloxeedc",
    parent: Some("bloxeed"),
    bios: None,
    description: "Bloxeed (World, C System)",
    year: "1989",
    manufacturer: "Sega / Elorg",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R89,
};
static LAY_BLOXEEDC: SetRomLayout = SetRomLayout { shortname: "bloxeedc", regions: RL89 };
static E282: &[RomEntry] = &[
    RomEntry {
        name: "epr-12997a.ic32",
        size: 0x20000,
        crc32: 0x23655BC9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12996a.ic31",
        size: 0x20000,
        crc32: 0x83C83F0C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12993.ic34",
        size: 0x20000,
        crc32: 0x487BC8FC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12992.ic33",
        size: 0x20000,
        crc32: 0x19B0084C,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E283: &[RomEntry] = &[
    RomEntry {
        name: "315-5393.ic24",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "315-5394.ic25",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x1,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "315-5395.ic26",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x2,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "317-0140.ic27",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x3,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
];
static O36: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x1, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x2, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x3, dst_off: 0x0, len: 0x1, mode: ChunkMode::Linear },
];
static R90: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E282 },
    RomRegionDesc { name: "pals", total_size: 0x4, fill_byte: 0x00, entries: E283 },
];
static RL90: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "pals", logical_size: 0x4, fill_byte: 0x00, ops: O36 },
];
static SET_BLOXEEDU: RomSetDesc = RomSetDesc {
    shortname: "bloxeedu",
    parent: Some("bloxeed"),
    bios: None,
    description: "Bloxeed (US, C System, Rev A)",
    year: "1989",
    manufacturer: "Sega / Elorg",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R90,
};
static LAY_BLOXEEDU: SetRomLayout = SetRomLayout { shortname: "bloxeedu", regions: RL90 };
static E284: &[RomEntry] = &[
    RomEntry {
        name: "epr-13114.ic32",
        size: 0x20000,
        crc32: 0xFF78F740,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13113.ic31",
        size: 0x20000,
        crc32: 0x9A426D9B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static O37: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
];
static R91: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E284 }];
static RL91: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O37 }];
static SET_COLUMNS: RomSetDesc = RomSetDesc {
    shortname: "columns",
    parent: None,
    bios: None,
    description: "Columns (World)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R91,
};
static LAY_COLUMNS: SetRomLayout = SetRomLayout { shortname: "columns", regions: RL91 };
static E285: &[RomEntry] = &[
    RomEntry {
        name: "epr-13116a.ic32",
        size: 0x20000,
        crc32: 0xA0284B16,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13115a.ic31",
        size: 0x20000,
        crc32: 0xE37496F3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R92: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E285 }];
static RL92: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O37 }];
static SET_COLUMNSU: RomSetDesc = RomSetDesc {
    shortname: "columnsu",
    parent: Some("columns"),
    bios: None,
    description: "Columns (US, cocktail, Rev A)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R92,
};
static LAY_COLUMNSU: SetRomLayout = SetRomLayout { shortname: "columnsu", regions: RL92 };
static E286: &[RomEntry] = &[
    RomEntry {
        name: "epr-13112.ic32",
        size: 0x20000,
        crc32: 0xBAE6E53E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13111.ic31",
        size: 0x20000,
        crc32: 0xAA5CCD6D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R93: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E286 }];
static RL93: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O37 }];
static SET_COLUMNSJ: RomSetDesc = RomSetDesc {
    shortname: "columnsj",
    parent: Some("columns"),
    bios: None,
    description: "Columns (Japan)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R93,
};
static LAY_COLUMNSJ: SetRomLayout = SetRomLayout { shortname: "columnsj", regions: RL93 };
static E287: &[RomEntry] = &[
    RomEntry {
        name: "epr-13363.ic32",
        size: 0x20000,
        crc32: 0xC99E4FFD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13362.ic31",
        size: 0x20000,
        crc32: 0x394E2419,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R94: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E287 }];
static RL94: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O37 }];
static SET_COLUMNS2: RomSetDesc = RomSetDesc {
    shortname: "columns2",
    parent: None,
    bios: None,
    description: "Columns II: The Voyage Through Time (World)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R94,
};
static LAY_COLUMNS2: SetRomLayout = SetRomLayout { shortname: "columns2", regions: RL94 };
static E288: &[RomEntry] = &[
    RomEntry {
        name: "epr-13361.ic32",
        size: 0x20000,
        crc32: 0xB54B5F12,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13360.ic31",
        size: 0x20000,
        crc32: 0xA59B1D4F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R95: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E288 }];
static RL95: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O37 }];
static SET_COLUMN2J: RomSetDesc = RomSetDesc {
    shortname: "column2j",
    parent: Some("columns2"),
    bios: None,
    description: "Columns II: The Voyage Through Time (Japan)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R95,
};
static LAY_COLUMN2J: SetRomLayout = SetRomLayout { shortname: "column2j", regions: RL95 };
static E289: &[RomEntry] = &[
    RomEntry {
        name: "epr-13675.ic32",
        size: 0x40000,
        crc32: 0x95ECF202,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13674.ic31",
        size: 0x40000,
        crc32: 0xE63D7F1A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13659.ic34",
        size: 0x40000,
        crc32: 0x29F23461,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13658.ic33",
        size: 0x40000,
        crc32: 0x9E23734F,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static O38: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x100000, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x100001, len: 0x40000, mode: ChunkMode::Byte16 },
];
static E290: &[RomEntry] = &[RomEntry {
    name: "epr-13655.ic4",
    size: 0x40000,
    crc32: 0xE09961F6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O39: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Linear }];
static R96: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E289 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E290 },
];
static RL96: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_TFRCEAC: RomSetDesc = RomSetDesc {
    shortname: "tfrceac",
    parent: None,
    bios: None,
    description: "Thunder Force AC",
    year: "1990",
    manufacturer: "Technosoft / Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R96,
};
static LAY_TFRCEAC: SetRomLayout = SetRomLayout { shortname: "tfrceac", regions: RL96 };
static E291: &[RomEntry] = &[
    RomEntry {
        name: "epr-13657.ic32",
        size: 0x40000,
        crc32: 0xA0F38FFD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13656.ic31",
        size: 0x40000,
        crc32: 0xB9438D1E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13659.ic34",
        size: 0x40000,
        crc32: 0x29F23461,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13658.ic33",
        size: 0x40000,
        crc32: 0x9E23734F,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static R97: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E291 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E290 },
];
static RL97: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_TFRCEACJ: RomSetDesc = RomSetDesc {
    shortname: "tfrceacj",
    parent: Some("tfrceac"),
    bios: None,
    description: "Thunder Force AC (Japan)",
    year: "1990",
    manufacturer: "Technosoft / Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R97,
};
static LAY_TFRCEACJ: SetRomLayout = SetRomLayout { shortname: "tfrceacj", regions: RL97 };
static E292: &[RomEntry] = &[
    RomEntry {
        name: "4.bin",
        size: 0x40000,
        crc32: 0xEBA059D3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x40000,
        crc32: 0x3E5DC542,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13659.ic34",
        size: 0x40000,
        crc32: 0x29F23461,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13658.ic33",
        size: 0x40000,
        crc32: 0x9E23734F,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static R98: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E292 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E290 },
];
static RL98: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_TFRCEACB: RomSetDesc = RomSetDesc {
    shortname: "tfrceacb",
    parent: Some("tfrceac"),
    bios: None,
    description: "Thunder Force AC (bootleg)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R98,
};
static LAY_TFRCEACB: SetRomLayout = SetRomLayout { shortname: "tfrceacb", regions: RL98 };
static E293: &[RomEntry] = &[
    RomEntry {
        name: "ic32_t.f.ac_075f.ic32",
        size: 0x40000,
        crc32: 0x2167DD93,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic31_t.f.ac_0d26.id31",
        size: 0x40000,
        crc32: 0xEBF02BBA,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic34_t.f.ac_549d.ic34",
        size: 0x40000,
        crc32: 0x902AD2EC,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic33_t.f.ac_d131.ic33",
        size: 0x40000,
        crc32: 0xB162219D,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static O40: &[RegionOp] = &[];
static R99: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0xFF, entries: E293 }];
static RL99: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O38 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O40 },
];
static SET_TFRCEACJPB: RomSetDesc = RomSetDesc {
    shortname: "tfrceacjpb",
    parent: Some("tfrceac"),
    bios: None,
    description: "Thunder Force AC (Japan, prototype, bootleg)",
    year: "1990",
    manufacturer: "Technosoft / Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R99,
};
static LAY_TFRCEACJPB: SetRomLayout = SetRomLayout { shortname: "tfrceacjpb", regions: RL99 };
static E294: &[RomEntry] = &[
    RomEntry {
        name: "ic32.bin",
        size: 0x40000,
        crc32: 0x2C54457D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic31.bin",
        size: 0x40000,
        crc32: 0xB46445FC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static O41: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte16 },
];
static E295: &[RomEntry] = &[RomEntry {
    name: "epr-13587.ic4",
    size: 0x20000,
    crc32: 0x62B85E56,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O42: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear }];
static R100: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E294 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E295 },
];
static RL100: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O41 },
    RegionLayout { name: "upd", logical_size: 0x20000, fill_byte: 0x00, ops: O42 },
];
static SET_BORENCH: RomSetDesc = RomSetDesc {
    shortname: "borench",
    parent: None,
    bios: None,
    description: "Borench (set 1)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R100,
};
static LAY_BORENCH: SetRomLayout = SetRomLayout { shortname: "borench", regions: RL100 };
static E296: &[RomEntry] = &[
    RomEntry {
        name: "epr-13591.ic32",
        size: 0x40000,
        crc32: 0x7851078B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13590.ic31",
        size: 0x40000,
        crc32: 0x01BC6FE6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R101: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E296 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E295 },
];
static RL101: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O41 },
    RegionLayout { name: "upd", logical_size: 0x20000, fill_byte: 0x00, ops: O42 },
];
static SET_BORENCHA: RomSetDesc = RomSetDesc {
    shortname: "borencha",
    parent: Some("borench"),
    bios: None,
    description: "Borench (set 2)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R101,
};
static LAY_BORENCHA: SetRomLayout = SetRomLayout { shortname: "borencha", regions: RL101 };
static E297: &[RomEntry] = &[
    RomEntry {
        name: "epr-13586.ic32",
        size: 0x40000,
        crc32: 0x62D7F8E8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13585.ic31",
        size: 0x40000,
        crc32: 0x087B9704,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R102: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E297 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E295 },
];
static RL102: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O41 },
    RegionLayout { name: "upd", logical_size: 0x20000, fill_byte: 0x00, ops: O42 },
];
static SET_BORENCHJ: RomSetDesc = RomSetDesc {
    shortname: "borenchj",
    parent: Some("borench"),
    bios: None,
    description: "Borench (Japan)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R102,
};
static LAY_BORENCHJ: SetRomLayout = SetRomLayout { shortname: "borenchj", regions: RL102 };
static E298: &[RomEntry] = &[
    RomEntry {
        name: "epr-13833.ic32",
        size: 0x40000,
        crc32: 0x5347F8CE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13832.ic31",
        size: 0x40000,
        crc32: 0x889C42C2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13838.ic34",
        size: 0x80000,
        crc32: 0xA5D62AC3,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13837.ic33",
        size: 0x80000,
        crc32: 0x434DE159,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];
static O43: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Copy { src_region: "maincpu", src_off: 0x0, dst_off: 0x80000, len: 0x80000 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x100000, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100001, len: 0x80000, mode: ChunkMode::Byte16 },
];
static E299: &[RomEntry] = &[RomEntry {
    name: "epr-13834.ic4",
    size: 0x20000,
    crc32: 0xAB0C1833,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R103: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x180000, fill_byte: 0x00, entries: E298 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E299 },
];
static RL103: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O43 },
    RegionLayout { name: "upd", logical_size: 0x80000, fill_byte: 0x00, ops: O42 },
];
static SET_RIBBIT: RomSetDesc = RomSetDesc {
    shortname: "ribbit",
    parent: None,
    bios: None,
    description: "Ribbit!",
    year: "1991",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R103,
};
static LAY_RIBBIT: SetRomLayout = SetRomLayout { shortname: "ribbit", regions: RL103 };
static E300: &[RomEntry] = &[
    RomEntry {
        name: "epr-13836.ic32",
        size: 0x40000,
        crc32: 0x21F222E2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13835.ic31",
        size: 0x40000,
        crc32: 0x1C4B291A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13838.ic34",
        size: 0x80000,
        crc32: 0xA5D62AC3,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13837.ic33",
        size: 0x80000,
        crc32: 0x434DE159,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];
static R104: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x180000, fill_byte: 0x00, entries: E300 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E299 },
];
static RL104: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O43 },
    RegionLayout { name: "upd", logical_size: 0x80000, fill_byte: 0x00, ops: O42 },
];
static SET_RIBBITJ: RomSetDesc = RomSetDesc {
    shortname: "ribbitj",
    parent: Some("ribbit"),
    bios: None,
    description: "Ribbit! (Japan)",
    year: "1991",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R104,
};
static LAY_RIBBITJ: SetRomLayout = SetRomLayout { shortname: "ribbitj", regions: RL104 };
static E301: &[RomEntry] = &[
    RomEntry {
        name: "epr-14657.ic32",
        size: 0x40000,
        crc32: 0xBECBB1A1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14656.ic31",
        size: 0x40000,
        crc32: 0x411906E7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E302: &[RomEntry] = &[RomEntry {
    name: "epr-14588.ic4",
    size: 0x20000,
    crc32: 0x5A9B6881,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R105: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E301 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E302 },
];
static RL105: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O41 },
    RegionLayout { name: "upd", logical_size: 0x20000, fill_byte: 0x00, ops: O42 },
];
static SET_TWINSQUA: RomSetDesc = RomSetDesc {
    shortname: "twinsqua",
    parent: None,
    bios: None,
    description: "Twin Squash",
    year: "1991",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R105,
};
static LAY_TWINSQUA: SetRomLayout = SetRomLayout { shortname: "twinsqua", regions: RL105 };
static E303: &[RomEntry] = &[
    RomEntry {
        name: "epr-14369.ic32",
        size: 0x40000,
        crc32: 0x2EA4C9A3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14395.ic31",
        size: 0x40000,
        crc32: 0x39622E18,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E304: &[RomEntry] = &[RomEntry {
    name: "epr-14394.ic4",
    size: 0x40000,
    crc32: 0x476E30DD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R106: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E303 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E304 },
];
static RL106: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O41 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_SONICCAR: RomSetDesc = RomSetDesc {
    shortname: "soniccar",
    parent: None,
    bios: None,
    description: "Waku Waku Sonic Patrol Car",
    year: "1991",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R106,
};
static LAY_SONICCAR: SetRomLayout = SetRomLayout { shortname: "soniccar", regions: RL106 };
static E305: &[RomEntry] = &[
    RomEntry {
        name: "ssonicbr.ic32",
        size: 0x40000,
        crc32: 0xCF254ECD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ssonicbr.ic31",
        size: 0x40000,
        crc32: 0x03709746,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E306: &[RomEntry] = &[RomEntry {
    name: "ssonicbr.ic4",
    size: 0x20000,
    crc32: 0x78E56A51,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R107: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E305 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E306 },
];
static RL107: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O41 },
    RegionLayout { name: "upd", logical_size: 0x20000, fill_byte: 0x00, ops: O42 },
];
static SET_SSONICBR: RomSetDesc = RomSetDesc {
    shortname: "ssonicbr",
    parent: None,
    bios: None,
    description: "SegaSonic Bros. (prototype, hack)",
    year: "1992",
    manufacturer: "hack",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R107,
};
static LAY_SSONICBR: SetRomLayout = SetRomLayout { shortname: "ssonicbr", regions: RL107 };
static E307: &[RomEntry] = &[
    RomEntry {
        name: "ooparts.ic32",
        size: 0x80000,
        crc32: 0x8DCF2940,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ooparts.ic31",
        size: 0x80000,
        crc32: 0x35381899,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ooparts.ic34",
        size: 0x80000,
        crc32: 0x7192AC29,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ooparts.ic33",
        size: 0x80000,
        crc32: 0x42755DC2,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static O44: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100000, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x100001, len: 0x80000, mode: ChunkMode::Byte16 },
];
static R108: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E307 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E290 },
];
static RL108: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_OOPARTS: RomSetDesc = RomSetDesc {
    shortname: "ooparts",
    parent: None,
    bios: None,
    description: "OOPArts (prototype, joystick hack)",
    year: "1992",
    manufacturer: "hack",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R108,
};
static LAY_OOPARTS: SetRomLayout = SetRomLayout { shortname: "ooparts", regions: RL108 };
static E308: &[RomEntry] = &[
    RomEntry {
        name: "epr-15198.ic32",
        size: 0x20000,
        crc32: 0x9610D80C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-15197.ic31",
        size: 0x20000,
        crc32: 0x7B1F3229,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-15200.ic34",
        size: 0x20000,
        crc32: 0x0A0692E5,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-15199.ic33",
        size: 0x20000,
        crc32: 0x353109B8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static O45: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E309: &[RomEntry] = &[RomEntry {
    name: "epr-15196.ic4",
    size: 0x20000,
    crc32: 0x79112B3B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R109: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E308 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E309 },
];
static RL109: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "upd", logical_size: 0x20000, fill_byte: 0x00, ops: O42 },
];
static SET_PUYO: RomSetDesc = RomSetDesc {
    shortname: "puyo",
    parent: None,
    bios: None,
    description: "Puyo Puyo (World)",
    year: "1992",
    manufacturer: "Compile / Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R109,
};
static LAY_PUYO: SetRomLayout = SetRomLayout { shortname: "puyo", regions: RL109 };
static E310: &[RomEntry] = &[
    RomEntry {
        name: "puyopuyb.4bo",
        size: 0x20000,
        crc32: 0x89EA4D33,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "puyopuyb.3bo",
        size: 0x20000,
        crc32: 0xC002E545,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "puyopuyb.6bo",
        size: 0x20000,
        crc32: 0x0A0692E5,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "puyopuyb.5bo",
        size: 0x20000,
        crc32: 0x353109B8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E311: &[RomEntry] = &[RomEntry {
    name: "puyopuyb.abo",
    size: 0x20000,
    crc32: 0x79112B3B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R110: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E310 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E311 },
];
static RL110: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "upd", logical_size: 0x20000, fill_byte: 0x00, ops: O42 },
];
static SET_PUYOBL: RomSetDesc = RomSetDesc {
    shortname: "puyobl",
    parent: Some("puyo"),
    bios: None,
    description: "Puyo Puyo (World, bootleg)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R110,
};
static LAY_PUYOBL: SetRomLayout = SetRomLayout { shortname: "puyobl", regions: RL110 };
static E312: &[RomEntry] = &[
    RomEntry {
        name: "epr-15036b.ic32",
        size: 0x20000,
        crc32: 0x5310CA1B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-15035b.ic31",
        size: 0x20000,
        crc32: 0xBC62E400,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-15038.ic34",
        size: 0x20000,
        crc32: 0x3B9EEA0C,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-15037.ic33",
        size: 0x20000,
        crc32: 0xBE2F7974,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E313: &[RomEntry] = &[RomEntry {
    name: "epr-15034.ic4",
    size: 0x20000,
    crc32: 0x5688213B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E314: &[RomEntry] = &[
    RomEntry {
        name: "315-5452.ic24",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "315-5394.ic25",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x1,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "315-5395.ic26",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x2,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "317-0203.ic27",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x3,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
];
static R111: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E312 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E313 },
    RomRegionDesc { name: "pals", total_size: 0x4, fill_byte: 0x00, entries: E314 },
];
static RL111: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "upd", logical_size: 0x20000, fill_byte: 0x00, ops: O42 },
    RegionLayout { name: "pals", logical_size: 0x4, fill_byte: 0x00, ops: O36 },
];
static SET_PUYOJ: RomSetDesc = RomSetDesc {
    shortname: "puyoj",
    parent: Some("puyo"),
    bios: None,
    description: "Puyo Puyo (Japan, Rev B)",
    year: "1992",
    manufacturer: "Compile / Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R111,
};
static LAY_PUYOJ: SetRomLayout = SetRomLayout { shortname: "puyoj", regions: RL111 };
static E315: &[RomEntry] = &[
    RomEntry {
        name: "epr-15036a.ic32",
        size: 0x20000,
        crc32: 0x61B35257,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-15035a.ic31",
        size: 0x20000,
        crc32: 0xDFEBB6D9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-15038.ic34",
        size: 0x20000,
        crc32: 0x3B9EEA0C,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-15037.ic33",
        size: 0x20000,
        crc32: 0xBE2F7974,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R112: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E315 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E313 },
    RomRegionDesc { name: "pals", total_size: 0x4, fill_byte: 0x00, entries: E314 },
];
static RL112: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "upd", logical_size: 0x20000, fill_byte: 0x00, ops: O42 },
    RegionLayout { name: "pals", logical_size: 0x4, fill_byte: 0x00, ops: O36 },
];
static SET_PUYOJA: RomSetDesc = RomSetDesc {
    shortname: "puyoja",
    parent: Some("puyo"),
    bios: None,
    description: "Puyo Puyo (Japan, Rev A)",
    year: "1992",
    manufacturer: "Compile / Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R112,
};
static LAY_PUYOJA: SetRomLayout = SetRomLayout { shortname: "puyoja", regions: RL112 };
static E316: &[RomEntry] = &[
    RomEntry {
        name: "epr-15614.ic32",
        size: 0x80000,
        crc32: 0x557782BC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-15613.ic31",
        size: 0x80000,
        crc32: 0x14BBB235,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-15616.ic34",
        size: 0x80000,
        crc32: 0x17B80202,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-15615.ic33",
        size: 0x80000,
        crc32: 0x36A88BD4,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E317: &[RomEntry] = &[RomEntry {
    name: "epr-15617.ic4",
    size: 0x40000,
    crc32: 0x338324A1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R113: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E316 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E317 },
];
static RL113: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_TANTR: RomSetDesc = RomSetDesc {
    shortname: "tantr",
    parent: None,
    bios: None,
    description: "Puzzle & Action: Tant-R (Japan)",
    year: "1992",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R113,
};
static LAY_TANTR: SetRomLayout = SetRomLayout { shortname: "tantr", regions: RL113 };
static E318: &[RomEntry] = &[
    RomEntry {
        name: "mpr-15592b.ic32",
        size: 0x80000,
        crc32: 0x7EFE26B3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-15592b.ic31",
        size: 0x80000,
        crc32: 0xAF5A860F,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-15992b.ic34",
        size: 0x80000,
        crc32: 0x6282A5D4,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-15592b.ic33",
        size: 0x80000,
        crc32: 0x82D78413,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static R114: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E318 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E317 },
];
static RL114: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_TANTRKOR: RomSetDesc = RomSetDesc {
    shortname: "tantrkor",
    parent: Some("tantr"),
    bios: None,
    description: "Puzzle & Action: Tant-R (Korea)",
    year: "1993",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R114,
};
static LAY_TANTRKOR: SetRomLayout = SetRomLayout { shortname: "tantrkor", regions: RL114 };
static E319: &[RomEntry] = &[
    RomEntry {
        name: "pa_e10.bin",
        size: 0x80000,
        crc32: 0x6C3F711F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa_f10.bin",
        size: 0x80000,
        crc32: 0x75526786,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-15616.ic34",
        size: 0x80000,
        crc32: 0x17B80202,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-15615.ic33",
        size: 0x80000,
        crc32: 0x36A88BD4,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E320: &[RomEntry] = &[
    RomEntry {
        name: "pa_e03.bin",
        size: 0x20000,
        crc32: 0x72918C58,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa_e02.bin",
        size: 0x20000,
        crc32: 0x4E85B2A3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static O46: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x20000, mode: ChunkMode::Linear },
];
static R115: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E319 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E320 },
];
static RL115: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O46 },
];
static SET_TANTRBL: RomSetDesc = RomSetDesc {
    shortname: "tantrbl",
    parent: Some("tantr"),
    bios: None,
    description: "Puzzle & Action: Tant-R (Japan) (bootleg set 1)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R115,
};
static LAY_TANTRBL: SetRomLayout = SetRomLayout { shortname: "tantrbl", regions: RL115 };
static E321: &[RomEntry] = &[
    RomEntry {
        name: "a.bin",
        size: 0x80000,
        crc32: 0x25CAFEC2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b.bin",
        size: 0x80000,
        crc32: 0x8CF5FFD5,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d.bin",
        size: 0x80000,
        crc32: 0x17B80202,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c.bin",
        size: 0x80000,
        crc32: 0x36A88BD4,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E322: &[RomEntry] = &[
    RomEntry {
        name: "2.bin",
        size: 0x20000,
        crc32: 0x72918C58,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.bin",
        size: 0x20000,
        crc32: 0x4E85B2A3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R116: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E321 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E322 },
];
static RL116: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O46 },
];
static SET_TANTRBL4: RomSetDesc = RomSetDesc {
    shortname: "tantrbl4",
    parent: Some("tantr"),
    bios: None,
    description: "Puzzle & Action: Tant-R (Japan) (bootleg set 4)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R116,
};
static LAY_TANTRBL4: SetRomLayout = SetRomLayout { shortname: "tantrbl4", regions: RL116 };
static E323: &[RomEntry] = &[
    RomEntry {
        name: "trb2_2.32",
        size: 0x80000,
        crc32: 0x8FC99C48,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "trb2_1.31",
        size: 0x80000,
        crc32: 0xC318D00D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-15616.ic34",
        size: 0x80000,
        crc32: 0x17B80202,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-15615.ic33",
        size: 0x80000,
        crc32: 0x36A88BD4,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static R117: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E323 }];
static RL117: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 }];
static SET_TANTRBL2: RomSetDesc = RomSetDesc {
    shortname: "tantrbl2",
    parent: Some("tantr"),
    bios: None,
    description: "Puzzle & Action: Tant-R (Japan) (bootleg set 2)",
    year: "1994",
    manufacturer: "bootleg",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R117,
};
static LAY_TANTRBL2: SetRomLayout = SetRomLayout { shortname: "tantrbl2", regions: RL117 };
static E324: &[RomEntry] = &[
    RomEntry {
        name: "2.u29",
        size: 0x80000,
        crc32: 0xFAECB7B1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.u28",
        size: 0x80000,
        crc32: 0x3304556D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.u31",
        size: 0x80000,
        crc32: 0x17B80202,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.u30",
        size: 0x80000,
        crc32: 0x36A88BD4,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static R118: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E324 }];
static RL118: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 }];
static SET_TANTRBL3: RomSetDesc = RomSetDesc {
    shortname: "tantrbl3",
    parent: Some("tantr"),
    bios: None,
    description: "Puzzle & Action: Tant-R (Japan) (bootleg set 3)",
    year: "1994",
    manufacturer: "bootleg",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R118,
};
static LAY_TANTRBL3: SetRomLayout = SetRomLayout { shortname: "tantrbl3", regions: RL118 };
static E325: &[RomEntry] = &[
    RomEntry {
        name: "epr-14123a.ic32",
        size: 0x40000,
        crc32: 0x0E4F38C6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14122a.ic31",
        size: 0x40000,
        crc32: 0x01B8FE20,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E326: &[RomEntry] = &[RomEntry {
    name: "epr-14121.ic4",
    size: 0x40000,
    crc32: 0x69ADF3A1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R119: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E325 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E326 },
];
static RL119: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O41 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_WWANPANM: RomSetDesc = RomSetDesc {
    shortname: "wwanpanm",
    parent: None,
    bios: None,
    description: "Waku Waku Anpanman (Rev A)",
    year: "1992",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R119,
};
static LAY_WWANPANM: SetRomLayout = SetRomLayout { shortname: "wwanpanm", regions: RL119 };
static E327: &[RomEntry] = &[
    RomEntry {
        name: "epr-14123.ic32",
        size: 0x40000,
        crc32: 0x0E4F38C6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14122.ic31",
        size: 0x40000,
        crc32: 0x20C0DB3B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R120: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E327 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E326 },
];
static RL120: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O41 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_WWANPANMO: RomSetDesc = RomSetDesc {
    shortname: "wwanpanmo",
    parent: Some("wwanpanm"),
    bios: None,
    description: "Waku Waku Anpanman",
    year: "1992",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R120,
};
static LAY_WWANPANMO: SetRomLayout = SetRomLayout { shortname: "wwanpanmo", regions: RL120 };
static E328: &[RomEntry] = &[
    RomEntry {
        name: "epr-15097.ic32",
        size: 0x40000,
        crc32: 0x1223A77A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-15096.ic31",
        size: 0x40000,
        crc32: 0x1B833932,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E329: &[RomEntry] = &[RomEntry {
    name: "epr-15095.ic4",
    size: 0x40000,
    crc32: 0xDF13755B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R121: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E328 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E329 },
];
static RL121: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O41 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_WWMARINE: RomSetDesc = RomSetDesc {
    shortname: "wwmarine",
    parent: None,
    bios: None,
    description: "Waku Waku Marine",
    year: "1992",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R121,
};
static LAY_WWMARINE: SetRomLayout = SetRomLayout { shortname: "wwmarine", regions: RL121 };
static E330: &[RomEntry] = &[
    RomEntry {
        name: "epr-17178.ic32",
        size: 0x40000,
        crc32: 0xE05B7388,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17177.ic31",
        size: 0x40000,
        crc32: 0x7C2EC4EB,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17180.ic34",
        size: 0x40000,
        crc32: 0x8933E91C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17179.ic33",
        size: 0x40000,
        crc32: 0x0AE979CD,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E331: &[RomEntry] = &[RomEntry {
    name: "epr-17176.ic4",
    size: 0x40000,
    crc32: 0x4211745D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R122: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E330 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E331 },
];
static RL122: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_SONICFGT: RomSetDesc = RomSetDesc {
    shortname: "sonicfgt",
    parent: None,
    bios: None,
    description: "SegaSonic Cosmo Fighter (World)",
    year: "1993",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R122,
};
static LAY_SONICFGT: SetRomLayout = SetRomLayout { shortname: "sonicfgt", regions: RL122 };
static E332: &[RomEntry] = &[
    RomEntry {
        name: "epr-16001.ic32",
        size: 0x40000,
        crc32: 0x8ED1DC11,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16000.ic31",
        size: 0x40000,
        crc32: 0x1440CAEC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16003.ic34",
        size: 0x40000,
        crc32: 0x8933E91C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16002.ic33",
        size: 0x40000,
        crc32: 0x0AE979CD,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E333: &[RomEntry] = &[RomEntry {
    name: "epr-16004.ic4",
    size: 0x40000,
    crc32: 0xE87E8433,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R123: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E332 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E333 },
];
static RL123: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_SONICFGTJ: RomSetDesc = RomSetDesc {
    shortname: "sonicfgtj",
    parent: Some("sonicfgt"),
    bios: None,
    description: "SegaSonic Cosmo Fighter (Japan)",
    year: "1993",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R123,
};
static LAY_SONICFGTJ: SetRomLayout = SetRomLayout { shortname: "sonicfgtj", regions: RL123 };
static E334: &[RomEntry] = &[
    RomEntry {
        name: "epr-16662a.ic32",
        size: 0x40000,
        crc32: 0xBBD305D6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16661a.ic31",
        size: 0x40000,
        crc32: 0x5A7D14F4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E335: &[RomEntry] = &[RomEntry {
    name: "epr-16660.ic4",
    size: 0x40000,
    crc32: 0x8251C61C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R124: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E334 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E335 },
];
static RL124: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O41 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_POTOPOTO: RomSetDesc = RomSetDesc {
    shortname: "potopoto",
    parent: None,
    bios: None,
    description: "Poto Poto (Japan, Rev A)",
    year: "1994",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R124,
};
static LAY_POTOPOTO: SetRomLayout = SetRomLayout { shortname: "potopoto", regions: RL124 };
static E336: &[RomEntry] = &[
    RomEntry {
        name: "epr-16874.ic32",
        size: 0x80000,
        crc32: 0xD78A871C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16873.ic31",
        size: 0x80000,
        crc32: 0x1DEF1DA4,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-16797.ic34",
        size: 0x80000,
        crc32: 0xB28E9BD5,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-16796.ic33",
        size: 0x80000,
        crc32: 0xEC7DE52D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E337: &[RomEntry] = &[RomEntry {
    name: "epr-16793.ic4",
    size: 0x20000,
    crc32: 0xEBB2D057,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R125: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E336 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E337 },
];
static RL125: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x20000, fill_byte: 0x00, ops: O42 },
];
static SET_STKCLMNS: RomSetDesc = RomSetDesc {
    shortname: "stkclmns",
    parent: None,
    bios: None,
    description: "Stack Columns (World)",
    year: "1994",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R125,
};
static LAY_STKCLMNS: SetRomLayout = SetRomLayout { shortname: "stkclmns", regions: RL125 };
static E338: &[RomEntry] = &[
    RomEntry {
        name: "epr-16795.ic32",
        size: 0x80000,
        crc32: 0xB478FD02,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16794.ic31",
        size: 0x80000,
        crc32: 0x6D0E8C56,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-16797.ic34",
        size: 0x80000,
        crc32: 0xB28E9BD5,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-16796.ic33",
        size: 0x80000,
        crc32: 0xEC7DE52D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static R126: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E338 },
    RomRegionDesc { name: "upd", total_size: 0x20000, fill_byte: 0x00, entries: E337 },
];
static RL126: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x20000, fill_byte: 0x00, ops: O42 },
];
static SET_STKCLMNSJ: RomSetDesc = RomSetDesc {
    shortname: "stkclmnsj",
    parent: Some("stkclmns"),
    bios: None,
    description: "Stack Columns (Japan)",
    year: "1994",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R126,
};
static LAY_STKCLMNSJ: SetRomLayout = SetRomLayout { shortname: "stkclmnsj", regions: RL126 };
static E339: &[RomEntry] = &[
    RomEntry {
        name: "pa2_32.bin",
        size: 0x80000,
        crc32: 0x7BA0C025,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pa2_31.bin",
        size: 0x80000,
        crc32: 0x5F86E5CC,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16888.ic34",
        size: 0x80000,
        crc32: 0x85D73722,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16887.ic33",
        size: 0x80000,
        crc32: 0xBC3BBF25,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E340: &[RomEntry] = &[RomEntry {
    name: "pa2_02.bin",
    size: 0x80000,
    crc32: 0xFC7B0DA5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O47: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Linear }];
static R127: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E339 },
    RomRegionDesc { name: "upd", total_size: 0x80000, fill_byte: 0x00, entries: E340 },
];
static RL127: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x80000, fill_byte: 0x00, ops: O47 },
];
static SET_ICHIR: RomSetDesc = RomSetDesc {
    shortname: "ichir",
    parent: None,
    bios: None,
    description: "Puzzle & Action: Ichidant-R (World)",
    year: "1994",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R127,
};
static LAY_ICHIR: SetRomLayout = SetRomLayout { shortname: "ichir", regions: RL127 };
static E341: &[RomEntry] = &[
    RomEntry {
        name: "2.f11",
        size: 0x80000,
        crc32: 0xB8201C2E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.f10",
        size: 0x80000,
        crc32: 0xAF0DD811,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.f8",
        size: 0x80000,
        crc32: 0x85D73722,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.f9",
        size: 0x80000,
        crc32: 0xBC3BBF25,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E342: &[RomEntry] = &[RomEntry {
    name: "2.e3",
    size: 0x80000,
    crc32: 0xFC7B0DA5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R128: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E341 },
    RomRegionDesc { name: "upd", total_size: 0x80000, fill_byte: 0x00, entries: E342 },
];
static RL128: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x80000, fill_byte: 0x00, ops: O47 },
];
static SET_ICHIRBL: RomSetDesc = RomSetDesc {
    shortname: "ichirbl",
    parent: Some("ichir"),
    bios: None,
    description: "Puzzle & Action: Ichidant-R (World) (bootleg)",
    year: "1994",
    manufacturer: "bootleg",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R128,
};
static LAY_ICHIRBL: SetRomLayout = SetRomLayout { shortname: "ichirbl", regions: RL128 };
static E343: &[RomEntry] = &[
    RomEntry {
        name: "epr_ichi.32",
        size: 0x80000,
        crc32: 0x804DEA11,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr_ichi.31",
        size: 0x80000,
        crc32: 0x92452353,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16888.ic34",
        size: 0x80000,
        crc32: 0x85D73722,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16887.ic33",
        size: 0x80000,
        crc32: 0xBC3BBF25,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static R129: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E343 },
    RomRegionDesc { name: "upd", total_size: 0x80000, fill_byte: 0x00, entries: E340 },
];
static RL129: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x80000, fill_byte: 0x00, ops: O47 },
];
static SET_ICHIRK: RomSetDesc = RomSetDesc {
    shortname: "ichirk",
    parent: Some("ichir"),
    bios: None,
    description: "Puzzle & Action: Ichidant-R (Korea)",
    year: "1994",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R129,
};
static LAY_ICHIRK: SetRomLayout = SetRomLayout { shortname: "ichirk", regions: RL129 };
static E344: &[RomEntry] = &[
    RomEntry {
        name: "epr-16886.ic32",
        size: 0x80000,
        crc32: 0x38208E28,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16885.ic31",
        size: 0x80000,
        crc32: 0x1CE4E837,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16888.ic34",
        size: 0x80000,
        crc32: 0x85D73722,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16887.ic33",
        size: 0x80000,
        crc32: 0xBC3BBF25,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E345: &[RomEntry] = &[RomEntry {
    name: "epr-16884.ic4",
    size: 0x80000,
    crc32: 0xFD9DCDD6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R130: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E344 },
    RomRegionDesc { name: "upd", total_size: 0x80000, fill_byte: 0x00, entries: E345 },
];
static RL130: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x80000, fill_byte: 0x00, ops: O47 },
];
static SET_ICHIRJ: RomSetDesc = RomSetDesc {
    shortname: "ichirj",
    parent: Some("ichir"),
    bios: None,
    description: "Puzzle & Action: Ichidant-R (Japan)",
    year: "1994",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R130,
};
static LAY_ICHIRJ: SetRomLayout = SetRomLayout { shortname: "ichirj", regions: RL130 };
static E346: &[RomEntry] = &[
    RomEntry {
        name: "27c4000.2",
        size: 0x80000,
        crc32: 0x5A194F44,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c4000.1",
        size: 0x80000,
        crc32: 0xDE209F84,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16888",
        size: 0x80000,
        crc32: 0x85D73722,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16887",
        size: 0x80000,
        crc32: 0xBC3BBF25,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static R131: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E346 }];
static RL131: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 }];
static SET_ICHIRJBL: RomSetDesc = RomSetDesc {
    shortname: "ichirjbl",
    parent: Some("ichir"),
    bios: None,
    description: "Puzzle & Action: Ichidant-R (Japan) (bootleg)",
    year: "1994",
    manufacturer: "bootleg",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R131,
};
static LAY_ICHIRJBL: SetRomLayout = SetRomLayout { shortname: "ichirjbl", regions: RL131 };
static E347: &[RomEntry] = &[
    RomEntry {
        name: "epr-17241.ic32",
        size: 0x80000,
        crc32: 0x1CAD1149,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17240.ic31",
        size: 0x80000,
        crc32: 0xBEECF96D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static O48: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte16 },
];
static E348: &[RomEntry] = &[RomEntry {
    name: "epr-17239.ic4",
    size: 0x80000,
    crc32: 0x020FF6EF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R132: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E347 },
    RomRegionDesc { name: "upd", total_size: 0x80000, fill_byte: 0x00, entries: E348 },
];
static RL132: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O48 },
    RegionLayout { name: "upd", logical_size: 0x80000, fill_byte: 0x00, ops: O47 },
];
static SET_PUYOPUY2: RomSetDesc = RomSetDesc {
    shortname: "puyopuy2",
    parent: None,
    bios: None,
    description: "Puyo Puyo 2 (Japan)",
    year: "1994",
    manufacturer: "Compile (Sega license)",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R132,
};
static LAY_PUYOPUY2: SetRomLayout = SetRomLayout { shortname: "puyopuy2", regions: RL132 };
static E349: &[RomEntry] = &[
    RomEntry {
        name: "epr-16812.ic32",
        size: 0x80000,
        crc32: 0xEB088FB0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16811.ic31",
        size: 0x80000,
        crc32: 0x9AC7035B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16814.ic34",
        size: 0x80000,
        crc32: 0x821B3B77,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-16813.ic33",
        size: 0x80000,
        crc32: 0x3CBA9E8F,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E350: &[RomEntry] = &[RomEntry {
    name: "epr-16810.ic4",
    size: 0x80000,
    crc32: 0xD542F0FE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R133: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E349 },
    RomRegionDesc { name: "upd", total_size: 0x80000, fill_byte: 0x00, entries: E350 },
];
static RL133: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x80000, fill_byte: 0x00, ops: O47 },
];
static SET_ZUNKYOU: RomSetDesc = RomSetDesc {
    shortname: "zunkyou",
    parent: None,
    bios: None,
    description: "Zunzunkyou no Yabou (Japan)",
    year: "1994",
    manufacturer: "Sega",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R133,
};
static LAY_ZUNKYOU: SetRomLayout = SetRomLayout { shortname: "zunkyou", regions: RL133 };
static E351: &[RomEntry] = &[
    RomEntry {
        name: "headonch.ic32",
        size: 0x80000,
        crc32: 0x091CF538,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "headonch.ic31",
        size: 0x80000,
        crc32: 0x91F3B5F1,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "headonch.ic34",
        size: 0x80000,
        crc32: 0xD8DC6323,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "headonch.ic33",
        size: 0x80000,
        crc32: 0x3268E38B,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E352: &[RomEntry] = &[RomEntry {
    name: "headonch.ic4",
    size: 0x40000,
    crc32: 0x90AF7301,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R134: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E351 },
    RomRegionDesc { name: "upd", total_size: 0x40000, fill_byte: 0x00, entries: E352 },
];
static RL134: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "upd", logical_size: 0x40000, fill_byte: 0x00, ops: O39 },
];
static SET_HEADONCH: RomSetDesc = RomSetDesc {
    shortname: "headonch",
    parent: None,
    bios: None,
    description: "Monita to Rimoko no Head On Channel (prototype, hack)",
    year: "1994",
    manufacturer: "hack",
    driver_id: "sega_c2",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R134,
};
static LAY_HEADONCH: SetRomLayout = SetRomLayout { shortname: "headonch", regions: RL134 };
static E353: &[RomEntry] = &[
    RomEntry {
        name: "epr-7257b.ic7",
        size: 0x8000,
        crc32: 0xD63925A7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7258.ic5",
        size: 0x8000,
        crc32: 0xEE3CAAB3,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7259.ic4",
        size: 0x8000,
        crc32: 0xD2BA9BC9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7260.ic3",
        size: 0x8000,
        crc32: 0xE14DA070,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7261.ic2",
        size: 0x8000,
        crc32: 0x3810CBF5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static O49: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x18000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x28000, len: 0x8000, mode: ChunkMode::Linear },
];
static R135: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x28000, fill_byte: 0x00, entries: E353 }];
static RL135: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O49 }];
static SET_HANGONJR: RomSetDesc = RomSetDesc {
    shortname: "hangonjr",
    parent: None,
    bios: None,
    description: "Hang-On Jr. (Rev. B)",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_syse",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: true,
    regions: R135,
};
static LAY_HANGONJR: SetRomLayout = SetRomLayout { shortname: "hangonjr", regions: RL135 };
static E354: &[RomEntry] = &[
    RomEntry {
        name: "epr-7351.ic7",
        size: 0x8000,
        crc32: 0x894ADB04,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7352.ic5",
        size: 0x8000,
        crc32: 0x61C938B6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7353.ic4",
        size: 0x8000,
        crc32: 0x8EE2951A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7354.ic3",
        size: 0x8000,
        crc32: 0x41482AA0,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7355.ic2",
        size: 0x8000,
        crc32: 0xC67E1AEF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R136: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x28000, fill_byte: 0x00, entries: E354 }];
static RL136: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O49 }];
static SET_SLAPSHTR: RomSetDesc = RomSetDesc {
    shortname: "slapshtr",
    parent: None,
    bios: None,
    description: "Slap Shooter",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_syse",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R136,
};
static LAY_SLAPSHTR: SetRomLayout = SetRomLayout { shortname: "slapshtr", regions: RL136 };
static E355: &[RomEntry] = &[
    RomEntry {
        name: "epr-7605.ic7",
        size: 0x8000,
        crc32: 0xCCF1D123,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7347.ic5",
        size: 0x8000,
        crc32: 0xDF0F639F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7348.ic4",
        size: 0x8000,
        crc32: 0x0F38EA96,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7606.ic3",
        size: 0x8000,
        crc32: 0x9D485DF6,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7350.ic2",
        size: 0x8000,
        crc32: 0x0052165D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R137: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x28000, fill_byte: 0x00, entries: E355 }];
static RL137: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O49 }];
static SET_TRANSFRM: RomSetDesc = RomSetDesc {
    shortname: "transfrm",
    parent: None,
    bios: None,
    description: "Transformer",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_syse",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R137,
};
static LAY_TRANSFRM: SetRomLayout = SetRomLayout { shortname: "transfrm", regions: RL137 };
static E356: &[RomEntry] = &[
    RomEntry {
        name: "epr-7723.ic7",
        size: 0x8000,
        crc32: 0x66061137,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7347.ic5",
        size: 0x8000,
        crc32: 0xDF0F639F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7348.ic4",
        size: 0x8000,
        crc32: 0x0F38EA96,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7349.ic3",
        size: 0x8000,
        crc32: 0xF8C352D5,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7350.ic2",
        size: 0x8000,
        crc32: 0x0052165D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R138: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x28000, fill_byte: 0x00, entries: E356 }];
static RL138: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x50000, fill_byte: 0x00, ops: O49 }];
static SET_ASTROFL: RomSetDesc = RomSetDesc {
    shortname: "astrofl",
    parent: Some("transfrm"),
    bios: None,
    description: "Astro Flash (Japan)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_syse",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R138,
};
static LAY_ASTROFL: SetRomLayout = SetRomLayout { shortname: "astrofl", regions: RL138 };
static E357: &[RomEntry] = &[
    RomEntry {
        name: "epr-10426.bin",
        size: 0x8000,
        crc32: 0x4404C7E7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10425.bin",
        size: 0x8000,
        crc32: 0x35964109,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10424.bin",
        size: 0x8000,
        crc32: 0xFCDA1DFA,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10423.bin",
        size: 0x8000,
        crc32: 0x0B87244F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10422.bin",
        size: 0x8000,
        crc32: 0x14781E56,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R139: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x28000, fill_byte: 0x00, entries: E357 }];
static RL139: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O49 }];
static SET_RIDLEOFP: RomSetDesc = RomSetDesc {
    shortname: "ridleofp",
    parent: None,
    bios: None,
    description: "Riddle of Pythagoras (Japan)",
    year: "1986",
    manufacturer: "Sega / Nasco",
    driver_id: "sega_syse",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R139,
};
static LAY_RIDLEOFP: SetRomLayout = SetRomLayout { shortname: "ridleofp", regions: RL139 };
static E358: &[RomEntry] = &[
    RomEntry {
        name: "epr-11054.ic7",
        size: 0x8000,
        crc32: 0x024B1244,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11053.ic5",
        size: 0x8000,
        crc32: 0x6BC41D6E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11052.ic4",
        size: 0x8000,
        crc32: 0x395C1D0A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11051.ic3",
        size: 0x8000,
        crc32: 0x4CA132A2,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11050.ic2",
        size: 0x8000,
        crc32: 0xA165E2EF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E359: &[RomEntry] = &[RomEntry {
    name: "317-0042.key",
    size: 0x2000,
    crc32: 0xD6312538,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R140: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x28000, fill_byte: 0x00, entries: E358 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E359 },
];
static RL140: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x50000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O1 },
];
static SET_OPAOPA: RomSetDesc = RomSetDesc {
    shortname: "opaopa",
    parent: None,
    bios: None,
    description: "Opa Opa (MC-8123, 317-0042)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_syse",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R140,
};
static LAY_OPAOPA: SetRomLayout = SetRomLayout { shortname: "opaopa", regions: RL140 };
static E360: &[RomEntry] = &[
    RomEntry {
        name: "epr-11023a.ic7",
        size: 0x8000,
        crc32: 0x101C5C6A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11022.ic5",
        size: 0x8000,
        crc32: 0x15203A42,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11021.ic4",
        size: 0x8000,
        crc32: 0xB4E83340,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11020.ic3",
        size: 0x8000,
        crc32: 0xC51AAD27,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11019.ic2",
        size: 0x8000,
        crc32: 0xBD0A6248,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R141: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x28000, fill_byte: 0x00, entries: E360 }];
static RL141: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x50000, fill_byte: 0x00, ops: O49 }];
static SET_OPAOPAN: RomSetDesc = RomSetDesc {
    shortname: "opaopan",
    parent: Some("opaopa"),
    bios: None,
    description: "Opa Opa (Rev A, unprotected)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_syse",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R141,
};
static LAY_OPAOPAN: SetRomLayout = SetRomLayout { shortname: "opaopan", regions: RL141 };
static E361: &[RomEntry] = &[
    RomEntry {
        name: "epr-11416.ic7",
        size: 0x8000,
        crc32: 0x76DB7B7B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11415.ic5",
        size: 0x10000,
        crc32: 0x57B45681,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11413.ic3",
        size: 0x10000,
        crc32: 0xA231DC85,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11414.ic4",
        size: 0x10000,
        crc32: 0x6F7A9F5F,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11412.ic2",
        size: 0x10000,
        crc32: 0xB14DB5AF,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static O50: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x30000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x38000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Linear },
];
static E362: &[RomEntry] = &[RomEntry {
    name: "317-0057.key",
    size: 0x2000,
    crc32: 0xEE43D0F0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R142: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x48000, fill_byte: 0x00, entries: E361 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E362 },
];
static RL142: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x50000, fill_byte: 0x00, ops: O50 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O1 },
];
static SET_FANTZN2: RomSetDesc = RomSetDesc {
    shortname: "fantzn2",
    parent: None,
    bios: None,
    description: "Fantasy Zone II - The Tears of Opa-Opa (MC-8123, 317-0057)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_syse",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R142,
};
static LAY_FANTZN2: SetRomLayout = SetRomLayout { shortname: "fantzn2", regions: RL142 };
static E363: &[RomEntry] = &[
    RomEntry {
        name: "epr-12213.7",
        size: 0x8000,
        crc32: 0xEF3C7A38,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12212.5",
        size: 0x8000,
        crc32: 0x28B550BF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12211.4",
        size: 0x8000,
        crc32: 0x5AA114E9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R143: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x18000, fill_byte: 0x00, entries: E363 }];
static RL143: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O7 }];
static SET_TETRISSE: RomSetDesc = RomSetDesc {
    shortname: "tetrisse",
    parent: None,
    bios: None,
    description: "Tetris (Japan, System E)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_syse",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R143,
};
static LAY_TETRISSE: SetRomLayout = SetRomLayout { shortname: "tetrisse", regions: RL143 };
static E364: &[RomEntry] = &[
    RomEntry {
        name: "megumi_rescue_version_10.30_final_version_ic-7.ic7",
        size: 0x8000,
        crc32: 0x490D0059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "megumi_rescue_version_10.30_final_version_ic-5.ic5",
        size: 0x8000,
        crc32: 0x278CABA8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "megumi_rescue_version_10.30_final_version_ic-4.ic4",
        size: 0x8000,
        crc32: 0xBDA242D1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "megumi_rescue_version_10.30_final_version_ic-3.ic3",
        size: 0x8000,
        crc32: 0x56E36F85,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "megumi_rescue_version_10.30_final_version_ic-2.ic2",
        size: 0x8000,
        crc32: 0x5B74C767,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R144: &[RomRegionDesc] =
    &[RomRegionDesc { name: "maincpu", total_size: 0x28000, fill_byte: 0x00, entries: E364 }];
static RL144: &[RegionLayout] =
    &[RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O49 }];
static SET_MEGRESCU: RomSetDesc = RomSetDesc {
    shortname: "megrescu",
    parent: None,
    bios: None,
    description: "Megumi Rescue",
    year: "1987",
    manufacturer: "Sega / Exa",
    driver_id: "sega_syse",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 59.9227_f64,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R144,
};
static LAY_MEGRESCU: SetRomLayout = SetRomLayout { shortname: "megrescu", regions: RL144 };

/// All registered ROM set manifests in this Sega subgroup.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &SET_STARJACK,
    &SET_STARJACKS,
    &SET_UPNDOWN,
    &SET_UPNDOWNU,
    &SET_REGULUS,
    &SET_REGULUSO,
    &SET_REGULUSU,
    &SET_MRVIKING,
    &SET_MRVIKINGJ,
    &SET_SWAT,
    &SET_FLICKYO,
    &SET_FLICKYS1,
    &SET_FLICKYUP,
    &SET_FLICKYUPA,
    &SET_WMATCH,
    &SET_BULLFGT,
    &SET_NPRINCES,
    &SET_NPRINCESU,
    &SET_WBOY2,
    &SET_WBOY2U,
    &SET_WBOY6,
    &SET_WBDELUXE,
    &SET_NOB,
    &SET_NOBB,
    &SET_RAFLESIAU,
    &SET_FLICKY,
    &SET_FLICKYA,
    &SET_FLICKYB,
    &SET_FLICKYS2,
    &SET_THETOGYU,
    &SET_SPATTER,
    &SET_SPATTERA,
    &SET_SSANCHAN,
    &SET_PITFALL2,
    &SET_PITFALL2A,
    &SET_PITFALL2U,
    &SET_SEGANINJ,
    &SET_SEGANINJU,
    &SET_SEGANINJA,
    &SET_NINJA,
    &SET_NPRINCESO,
    &SET_NPRINCESB,
    &SET_IMSORRY,
    &SET_IMSORRYJ,
    &SET_TEDDYBB,
    &SET_TEDDYBBO,
    &SET_TEDDYBBOA,
    &SET_TEDDYBBOBL,
    &SET_MYHERO,
    &SET_SSCANDAL,
    &SET_MYHEROBL,
    &SET_MYHEROK,
    &SET_4DWARRIO,
    &SET_RAFLESIA,
    &SET_WBOY,
    &SET_WBOYO,
    &SET_WBOY3,
    &SET_WBOY4,
    &SET_WBOYU,
    &SET_WBOY5,
    &SET_WBOYUB,
    &SET_WBOYBLT,
    &SET_BLOCKGAL,
    &SET_HVYMETAL,
    &SET_GARDIA,
    &SET_BRAIN,
    &SET_CHOPLIFT,
    &SET_CHOPLIFTU,
    &SET_CHOPLIFTBL,
    &SET_SHTNGMST,
    &SET_GARDIAB,
    &SET_GARDIAJ,
    &SET_WBOYSYS2,
    &SET_WBOYSYS2A,
    &SET_TOKISENS,
    &SET_TOKISENSA,
    &SET_WBML,
    &SET_WBMLJO,
    &SET_WBMLJB,
    &SET_WBMLB,
    &SET_WBMLB2,
    &SET_WBMLBG,
    &SET_WBMLBGE,
    &SET_WBMLVC,
    &SET_WBMLVCD,
    &SET_WBMLD,
    &SET_WBMLJOD,
    &SET_WBMLH,
    &SET_UFOSENSI,
    &SET_BLOXEEDC,
    &SET_BLOXEEDU,
    &SET_COLUMNS,
    &SET_COLUMNSU,
    &SET_COLUMNSJ,
    &SET_COLUMNS2,
    &SET_COLUMN2J,
    &SET_TFRCEAC,
    &SET_TFRCEACJ,
    &SET_TFRCEACB,
    &SET_TFRCEACJPB,
    &SET_BORENCH,
    &SET_BORENCHA,
    &SET_BORENCHJ,
    &SET_RIBBIT,
    &SET_RIBBITJ,
    &SET_TWINSQUA,
    &SET_SONICCAR,
    &SET_SSONICBR,
    &SET_OOPARTS,
    &SET_PUYO,
    &SET_PUYOBL,
    &SET_PUYOJ,
    &SET_PUYOJA,
    &SET_TANTR,
    &SET_TANTRKOR,
    &SET_TANTRBL,
    &SET_TANTRBL4,
    &SET_TANTRBL2,
    &SET_TANTRBL3,
    &SET_WWANPANM,
    &SET_WWANPANMO,
    &SET_WWMARINE,
    &SET_SONICFGT,
    &SET_SONICFGTJ,
    &SET_POTOPOTO,
    &SET_STKCLMNS,
    &SET_STKCLMNSJ,
    &SET_ICHIR,
    &SET_ICHIRBL,
    &SET_ICHIRK,
    &SET_ICHIRJ,
    &SET_ICHIRJBL,
    &SET_PUYOPUY2,
    &SET_ZUNKYOU,
    &SET_HEADONCH,
    &SET_HANGONJR,
    &SET_SLAPSHTR,
    &SET_TRANSFRM,
    &SET_ASTROFL,
    &SET_RIDLEOFP,
    &SET_OPAOPA,
    &SET_OPAOPAN,
    &SET_FANTZN2,
    &SET_TETRISSE,
    &SET_MEGRESCU,
];

/// All logical ROM unpacking recipes in this Sega subgroup.
pub static ROM_LAYOUTS: &[&SetRomLayout] = &[
    &LAY_STARJACK,
    &LAY_STARJACKS,
    &LAY_UPNDOWN,
    &LAY_UPNDOWNU,
    &LAY_REGULUS,
    &LAY_REGULUSO,
    &LAY_REGULUSU,
    &LAY_MRVIKING,
    &LAY_MRVIKINGJ,
    &LAY_SWAT,
    &LAY_FLICKYO,
    &LAY_FLICKYS1,
    &LAY_FLICKYUP,
    &LAY_FLICKYUPA,
    &LAY_WMATCH,
    &LAY_BULLFGT,
    &LAY_NPRINCES,
    &LAY_NPRINCESU,
    &LAY_WBOY2,
    &LAY_WBOY2U,
    &LAY_WBOY6,
    &LAY_WBDELUXE,
    &LAY_NOB,
    &LAY_NOBB,
    &LAY_RAFLESIAU,
    &LAY_FLICKY,
    &LAY_FLICKYA,
    &LAY_FLICKYB,
    &LAY_FLICKYS2,
    &LAY_THETOGYU,
    &LAY_SPATTER,
    &LAY_SPATTERA,
    &LAY_SSANCHAN,
    &LAY_PITFALL2,
    &LAY_PITFALL2A,
    &LAY_PITFALL2U,
    &LAY_SEGANINJ,
    &LAY_SEGANINJU,
    &LAY_SEGANINJA,
    &LAY_NINJA,
    &LAY_NPRINCESO,
    &LAY_NPRINCESB,
    &LAY_IMSORRY,
    &LAY_IMSORRYJ,
    &LAY_TEDDYBB,
    &LAY_TEDDYBBO,
    &LAY_TEDDYBBOA,
    &LAY_TEDDYBBOBL,
    &LAY_MYHERO,
    &LAY_SSCANDAL,
    &LAY_MYHEROBL,
    &LAY_MYHEROK,
    &LAY_4DWARRIO,
    &LAY_RAFLESIA,
    &LAY_WBOY,
    &LAY_WBOYO,
    &LAY_WBOY3,
    &LAY_WBOY4,
    &LAY_WBOYU,
    &LAY_WBOY5,
    &LAY_WBOYUB,
    &LAY_WBOYBLT,
    &LAY_BLOCKGAL,
    &LAY_HVYMETAL,
    &LAY_GARDIA,
    &LAY_BRAIN,
    &LAY_CHOPLIFT,
    &LAY_CHOPLIFTU,
    &LAY_CHOPLIFTBL,
    &LAY_SHTNGMST,
    &LAY_GARDIAB,
    &LAY_GARDIAJ,
    &LAY_WBOYSYS2,
    &LAY_WBOYSYS2A,
    &LAY_TOKISENS,
    &LAY_TOKISENSA,
    &LAY_WBML,
    &LAY_WBMLJO,
    &LAY_WBMLJB,
    &LAY_WBMLB,
    &LAY_WBMLB2,
    &LAY_WBMLBG,
    &LAY_WBMLBGE,
    &LAY_WBMLVC,
    &LAY_WBMLVCD,
    &LAY_WBMLD,
    &LAY_WBMLJOD,
    &LAY_WBMLH,
    &LAY_UFOSENSI,
    &LAY_BLOXEEDC,
    &LAY_BLOXEEDU,
    &LAY_COLUMNS,
    &LAY_COLUMNSU,
    &LAY_COLUMNSJ,
    &LAY_COLUMNS2,
    &LAY_COLUMN2J,
    &LAY_TFRCEAC,
    &LAY_TFRCEACJ,
    &LAY_TFRCEACB,
    &LAY_TFRCEACJPB,
    &LAY_BORENCH,
    &LAY_BORENCHA,
    &LAY_BORENCHJ,
    &LAY_RIBBIT,
    &LAY_RIBBITJ,
    &LAY_TWINSQUA,
    &LAY_SONICCAR,
    &LAY_SSONICBR,
    &LAY_OOPARTS,
    &LAY_PUYO,
    &LAY_PUYOBL,
    &LAY_PUYOJ,
    &LAY_PUYOJA,
    &LAY_TANTR,
    &LAY_TANTRKOR,
    &LAY_TANTRBL,
    &LAY_TANTRBL4,
    &LAY_TANTRBL2,
    &LAY_TANTRBL3,
    &LAY_WWANPANM,
    &LAY_WWANPANMO,
    &LAY_WWMARINE,
    &LAY_SONICFGT,
    &LAY_SONICFGTJ,
    &LAY_POTOPOTO,
    &LAY_STKCLMNS,
    &LAY_STKCLMNSJ,
    &LAY_ICHIR,
    &LAY_ICHIRBL,
    &LAY_ICHIRK,
    &LAY_ICHIRJ,
    &LAY_ICHIRJBL,
    &LAY_PUYOPUY2,
    &LAY_ZUNKYOU,
    &LAY_HEADONCH,
    &LAY_HANGONJR,
    &LAY_SLAPSHTR,
    &LAY_TRANSFRM,
    &LAY_ASTROFL,
    &LAY_RIDLEOFP,
    &LAY_OPAOPA,
    &LAY_OPAOPAN,
    &LAY_FANTZN2,
    &LAY_TETRISSE,
    &LAY_MEGRESCU,
];

/// Per-set MAME machine/input/init metadata.
pub static GAME_META: &[SegaGameMeta] = &[
    SegaGameMeta {
        shortname: "starjack",
        machine: "starjack",
        input: "starjack",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "starjacks",
        machine: "starjack",
        input: "starjacks",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "upndown",
        machine: "upndown",
        input: "upndown",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "upndownu",
        machine: "sys1ppi",
        input: "upndown",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "regulus",
        machine: "regulus",
        input: "regulus",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "reguluso",
        machine: "regulus",
        input: "reguluso",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "regulusu",
        machine: "sys1ppi",
        input: "regulus",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "mrviking",
        machine: "mrviking",
        input: "mrviking",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "mrvikingj",
        machine: "mrviking",
        input: "mrvikingj",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "swat",
        machine: "swat",
        input: "swat",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "flickyo",
        machine: "flickyo",
        input: "flicky",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "flickys1",
        machine: "flickyo",
        input: "flickys1",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "flickyup",
        machine: "flickyo",
        input: "flicky",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "flickyupa",
        machine: "flickyo",
        input: "flicky",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wmatch",
        machine: "wmatch",
        input: "wmatch",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "bullfgt",
        machine: "bullfgt",
        input: "bullfgt",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "nprinces",
        machine: "flickyo",
        input: "seganinj",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "nprincesu",
        machine: "sys1ppi",
        input: "seganinj",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboy2",
        machine: "wboy2",
        input: "wboy",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboy2u",
        machine: "sys1ppi",
        input: "wboy",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboy6",
        machine: "wboy6",
        input: "wboy",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbdeluxe",
        machine: "sys1ppi",
        input: "wbdeluxe",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "nob",
        machine: "nob",
        input: "nob",
        init: "init_nob",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "nobb",
        machine: "nobb",
        input: "nob",
        init: "init_nobb",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "raflesiau",
        machine: "sys1ppi",
        input: "raflesia",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "flicky",
        machine: "flicky",
        input: "flicky",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "flickya",
        machine: "flicky",
        input: "flicky",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "flickyb",
        machine: "flicky",
        input: "flickyb",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "flickys2",
        machine: "sys1pio",
        input: "flickys2",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "thetogyu",
        machine: "thetogyu",
        input: "bullfgt",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "spatter",
        machine: "spatter",
        input: "spatter",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "spattera",
        machine: "spattera",
        input: "spatter",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "ssanchan",
        machine: "spatter",
        input: "spatter",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "pitfall2",
        machine: "pitfall2",
        input: "pitfall2",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "pitfall2a",
        machine: "pitfall2",
        input: "pitfall2",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "pitfall2u",
        machine: "sys1pio",
        input: "pitfall2u",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "seganinj",
        machine: "seganinj",
        input: "seganinj",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "seganinju",
        machine: "sys1pio",
        input: "seganinj",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "seganinja",
        machine: "seganinja",
        input: "seganinj",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "ninja",
        machine: "seganinj",
        input: "seganinj",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "nprinceso",
        machine: "nprinceso",
        input: "seganinj",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "nprincesb",
        machine: "flicky",
        input: "seganinj",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "imsorry",
        machine: "imsorry",
        input: "imsorry",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "imsorryj",
        machine: "imsorry",
        input: "imsorry",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "teddybb",
        machine: "teddybb",
        input: "teddybb",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "teddybbo",
        machine: "teddybb",
        input: "teddybb",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "teddybboa",
        machine: "teddybboa",
        input: "teddybb",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "teddybbobl",
        machine: "teddybb",
        input: "teddybb",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "myhero",
        machine: "sys1pio",
        input: "myhero",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "sscandal",
        machine: "myheroj",
        input: "myhero",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "myherobl",
        machine: "myheroj",
        input: "myhero",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "myherok",
        machine: "myheroj",
        input: "myhero",
        init: "init_myherok",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "4dwarrio",
        machine: "_4dwarrio",
        input: "4dwarrio",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "raflesia",
        machine: "_4dwarrio",
        input: "raflesia",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboy",
        machine: "wboy",
        input: "wboy",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboyo",
        machine: "wboyo",
        input: "wboy",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboy3",
        machine: "wboyo",
        input: "wboy3",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboy4",
        machine: "_4dwarrio",
        input: "wboy",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboyu",
        machine: "sys1pio",
        input: "wboyu",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboy5",
        machine: "wboyo",
        input: "wboy3",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboyub",
        machine: "wboy",
        input: "wboy",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboyblt",
        machine: "wboyo",
        input: "wboy3",
        init: "empty_init",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "blockgal",
        machine: "blockgal",
        input: "blockgal",
        init: "init_blockgal",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "hvymetal",
        machine: "wboyo",
        input: "hvymetal",
        init: "init_bank44",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "gardia",
        machine: "gardia",
        input: "gardia",
        init: "init_bank44",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "brain",
        machine: "sys1pio",
        input: "brain",
        init: "init_bank44",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "choplift",
        machine: "choplift",
        input: "choplift",
        init: "init_bank0c",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "chopliftu",
        machine: "sys2row",
        input: "choplift",
        init: "init_bank0c",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "chopliftbl",
        machine: "sys2row",
        input: "choplift",
        init: "init_bank0c",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "shtngmst",
        machine: "shtngmst",
        input: "shtngmst",
        init: "init_bank0c",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "gardiab",
        machine: "gardiab",
        input: "gardia",
        init: "init_bank44",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "gardiaj",
        machine: "gardiaj",
        input: "gardia",
        init: "init_bank44",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboysys2",
        machine: "wboysys2",
        input: "wboysys2",
        init: "init_bank0c",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wboysys2a",
        machine: "wboysys2a",
        input: "wboysys2",
        init: "init_bank0c",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "tokisens",
        machine: "sys2x",
        input: "tokisens",
        init: "init_wbml",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "tokisensa",
        machine: "sys2",
        input: "tokisensa",
        init: "init_bank0c",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbml",
        machine: "sys2x",
        input: "wbml",
        init: "init_wbml",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbmljo",
        machine: "sys2x",
        input: "wbml",
        init: "init_wbml",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbmljb",
        machine: "wbmlb",
        input: "wbml",
        init: "init_bootsys2",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbmlb",
        machine: "wbmlb",
        input: "wbml",
        init: "init_bootsys2",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbmlb2",
        machine: "wbmlb",
        input: "wbml",
        init: "init_bootsys2",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbmlbg",
        machine: "wbmlb",
        input: "wbml",
        init: "init_bootsys2",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbmlbge",
        machine: "wbmlb",
        input: "wbml",
        init: "init_bootsys2",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbmlvc",
        machine: "wbmlb",
        input: "wbml",
        init: "init_bootsys2",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbmlvcd",
        machine: "wbmlb",
        input: "wbml",
        init: "init_bootsys2d",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbmld",
        machine: "wbmlb",
        input: "wbml",
        init: "init_bootsys2d",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbmljod",
        machine: "wbmlb",
        input: "wbml",
        init: "init_bootsys2d",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "wbmlh",
        machine: "wbmlb",
        input: "wbml",
        init: "init_bootsys2",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "ufosensi",
        machine: "ufosensi",
        input: "ufosensi",
        init: "init_wbml",
        source_driver: "system1",
    },
    SegaGameMeta {
        shortname: "bloxeedc",
        machine: "segac",
        input: "bloxeedc",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "bloxeedu",
        machine: "segac",
        input: "bloxeedu",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "columns",
        machine: "segac",
        input: "columns",
        init: "init_columns",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "columnsu",
        machine: "segac",
        input: "columnsu",
        init: "init_columns",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "columnsj",
        machine: "segac",
        input: "columns",
        init: "init_columns",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "columns2",
        machine: "segac",
        input: "columns2",
        init: "init_columns2",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "column2j",
        machine: "segac",
        input: "columns2",
        init: "init_columns2",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "tfrceac",
        machine: "segac2",
        input: "tfrceac",
        init: "init_tfrceac",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "tfrceacj",
        machine: "segac2",
        input: "tfrceac",
        init: "init_tfrceac",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "tfrceacb",
        machine: "segac2",
        input: "tfrceac",
        init: "init_tfrceacb",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "tfrceacjpb",
        machine: "tfrceacjpb",
        input: "tfrceac",
        init: "init_tfrceac",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "borench",
        machine: "segac2",
        input: "borench",
        init: "init_borench",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "borencha",
        machine: "segac2",
        input: "borench",
        init: "init_borench",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "borenchj",
        machine: "segac2",
        input: "borench",
        init: "init_borench",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "ribbit",
        machine: "ribbit",
        input: "ribbit",
        init: "init_ribbit",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "ribbitj",
        machine: "ribbit",
        input: "ribbitj",
        init: "init_ribbit",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "twinsqua",
        machine: "c2m50dass",
        input: "twinsqua",
        init: "init_twinsqua",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "soniccar",
        machine: "segac2",
        input: "soniccar",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "ssonicbr",
        machine: "segac2",
        input: "ssonicbr",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "ooparts",
        machine: "segac2",
        input: "ooparts",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "puyo",
        machine: "c2m50dass",
        input: "puyo",
        init: "init_puyo",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "puyobl",
        machine: "c2m50dass",
        input: "puyo",
        init: "init_puyo",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "puyoj",
        machine: "c2m50dass",
        input: "puyo",
        init: "init_puyo",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "puyoja",
        machine: "c2m50dass",
        input: "puyo",
        init: "init_puyo",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "tantr",
        machine: "segac2",
        input: "ichir",
        init: "init_tantr",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "tantrkor",
        machine: "segac2",
        input: "ichir",
        init: "init_tantrkor",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "tantrbl",
        machine: "segac2",
        input: "ichir",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "tantrbl4",
        machine: "segac2",
        input: "ichir",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "tantrbl2",
        machine: "segac",
        input: "ichir",
        init: "init_tantr",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "tantrbl3",
        machine: "segac",
        input: "ichir",
        init: "init_tantr",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "wwanpanm",
        machine: "segac2",
        input: "wwmarine",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "wwanpanmo",
        machine: "segac2",
        input: "wwmarine",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "wwmarine",
        machine: "segac2",
        input: "wwmarine",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "sonicfgt",
        machine: "segac2",
        input: "sonicfgt",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "sonicfgtj",
        machine: "segac2",
        input: "sonicfgt",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "potopoto",
        machine: "c2m50dass",
        input: "potopoto",
        init: "init_potopoto",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "stkclmns",
        machine: "segac2",
        input: "stkclmns",
        init: "init_stkclmns",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "stkclmnsj",
        machine: "segac2",
        input: "stkclmns",
        init: "init_stkclmnj",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "ichir",
        machine: "segac2",
        input: "ichir",
        init: "init_ichir",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "ichirbl",
        machine: "segac2",
        input: "ichir",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "ichirk",
        machine: "segac2",
        input: "ichir",
        init: "init_ichirk",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "ichirj",
        machine: "segac2",
        input: "ichir",
        init: "init_ichirj",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "ichirjbl",
        machine: "segac",
        input: "ichir",
        init: "init_ichirjbl",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "puyopuy2",
        machine: "segac2",
        input: "puyopuy2",
        init: "init_puyopuy2",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "zunkyou",
        machine: "segac2",
        input: "zunkyou",
        init: "init_zunkyou",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "headonch",
        machine: "segac2",
        input: "headonch",
        init: "init_noprot",
        source_driver: "segac2",
    },
    SegaGameMeta {
        shortname: "hangonjr",
        machine: "hangonjr",
        input: "hangonjr",
        init: "empty_init",
        source_driver: "segae",
    },
    SegaGameMeta {
        shortname: "slapshtr",
        machine: "systeme",
        input: "slapshtr",
        init: "empty_init",
        source_driver: "segae",
    },
    SegaGameMeta {
        shortname: "transfrm",
        machine: "systeme",
        input: "transfrm",
        init: "empty_init",
        source_driver: "segae",
    },
    SegaGameMeta {
        shortname: "astrofl",
        machine: "systemex_315_5177",
        input: "transfrm",
        init: "empty_init",
        source_driver: "segae",
    },
    SegaGameMeta {
        shortname: "ridleofp",
        machine: "ridleofp",
        input: "ridleofp",
        init: "empty_init",
        source_driver: "segae",
    },
    SegaGameMeta {
        shortname: "opaopa",
        machine: "systemeb",
        input: "opaopa",
        init: "init_opaopa",
        source_driver: "segae",
    },
    SegaGameMeta {
        shortname: "opaopan",
        machine: "systeme",
        input: "opaopa",
        init: "empty_init",
        source_driver: "segae",
    },
    SegaGameMeta {
        shortname: "fantzn2",
        machine: "systemex",
        input: "fantzn2",
        init: "init_fantzn2",
        source_driver: "segae",
    },
    SegaGameMeta {
        shortname: "tetrisse",
        machine: "systeme",
        input: "tetrisse",
        init: "empty_init",
        source_driver: "segae",
    },
    SegaGameMeta {
        shortname: "megrescu",
        machine: "ridleofp",
        input: "megrescu",
        init: "empty_init",
        source_driver: "segae",
    },
];

/// Looks up the logical ROM unpacking layout for `shortname`.
#[must_use]
pub fn find_rom_layout(shortname: &str) -> Option<&'static SetRomLayout> {
    ROM_LAYOUTS.iter().copied().find(|l| l.shortname.eq_ignore_ascii_case(shortname))
}

/// Looks up MAME hardware/init metadata for `shortname`.
#[must_use]
pub fn find_game_meta(shortname: &str) -> Option<&'static SegaGameMeta> {
    GAME_META.iter().find(|m| m.shortname.eq_ignore_ascii_case(shortname))
}
