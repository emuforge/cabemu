//! Auto-extracted Sega ROM manifests and unpacking recipes (manifests_s16.rs).
//!
//! Extracted from audited MAME `mame0289` (`src/mame/sega/`, BSD-3-Clause).

#![allow(clippy::unreadable_literal, clippy::too_many_lines)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use crate::sega16::rom_layout::{ChunkMode, RegionLayout, RegionOp, SegaGameMeta, SetRomLayout};

static E0: &[RomEntry] = &[
    RomEntry {
        name: "epr-10066.b9",
        size: 0x8000,
        crc32: 0x6CD53290,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10063.b6",
        size: 0x8000,
        crc32: 0xDD849A16,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10067.b10",
        size: 0x8000,
        crc32: 0xDB22A5CE,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10064.b7",
        size: 0x8000,
        crc32: 0x53D6B7E0,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10068.b11",
        size: 0x8000,
        crc32: 0x15CCC665,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10065.b8",
        size: 0x8000,
        crc32: 0x0E5FA314,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static O0: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x10001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x20001, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E1: &[RomEntry] = &[
    RomEntry {
        name: "epr-10321.c9",
        size: 0x8000,
        crc32: 0xCD3E7CBA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10322.c10",
        size: 0x8000,
        crc32: 0xB53D3217,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10323.c11",
        size: 0x8000,
        crc32: 0x915A3E61,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static O1: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
];
static E2: &[RomEntry] = &[
    RomEntry {
        name: "epr-10012.c5",
        size: 0x8000,
        crc32: 0x990824E8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10016.b2",
        size: 0x8000,
        crc32: 0xAF5DC72F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10013.c6",
        size: 0x8000,
        crc32: 0x9A0919C5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10017.b3",
        size: 0x8000,
        crc32: 0x62AAFD95,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10027.c7",
        size: 0x8000,
        crc32: 0x3F1C57C7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10028.b4",
        size: 0x8000,
        crc32: 0x80D4946D,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10015.c8",
        size: 0x8000,
        crc32: 0x582D3B6A,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10019.b5",
        size: 0x8000,
        crc32: 0xE020C38B,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static O2: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x30001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x38000, dst_off: 0x30000, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E3: &[RomEntry] = &[RomEntry {
    name: "epr-10026.b1",
    size: 0x8000,
    crc32: 0x123B69B8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O3: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear }];
static E4: &[RomEntry] = &[RomEntry {
    name: "7751.bin",
    size: 0x400,
    crc32: 0x6A9534FC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O4: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x400, mode: ChunkMode::Linear }];
static E5: &[RomEntry] = &[
    RomEntry {
        name: "epr-10029.c1",
        size: 0x8000,
        crc32: 0x7E4ACA83,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10030.c2",
        size: 0x8000,
        crc32: 0xDCC1DF0B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10031.c3",
        size: 0x8000,
        crc32: 0xEA3C4472,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10032.c4",
        size: 0x8000,
        crc32: 0x0AABEBCE,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static O5: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x18000, len: 0x8000, mode: ChunkMode::Linear },
];
static E6: &[RomEntry] = &[RomEntry {
    name: "317-0015.bin",
    size: 0x1000,
    crc32: 0x833869E2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O6: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x1000, mode: ChunkMode::Linear }];
static R0: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E0 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E1 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E2 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E3 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x20000, fill_byte: 0x00, entries: E5 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E6 },
];
static RL0: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x30000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x20000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
];
static SET_BODYSLAM: RomSetDesc = RomSetDesc {
    shortname: "bodyslam",
    parent: None,
    bios: None,
    description: "Body Slam (8751 317-0015)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R0,
};
static LAY_BODYSLAM: SetRomLayout = SetRomLayout { shortname: "bodyslam", regions: RL0 };
static E7: &[RomEntry] = &[
    RomEntry {
        name: "epr-7704a.b9",
        size: 0x8000,
        crc32: 0x96DE6C7B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7701a.b6",
        size: 0x8000,
        crc32: 0x786D1009,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7705a.b10",
        size: 0x8000,
        crc32: 0xFC584391,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7702a.b7",
        size: 0x8000,
        crc32: 0x2241A8FD,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7706a.b11",
        size: 0x8000,
        crc32: 0x6BBCC9D0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7703a.b8",
        size: 0x8000,
        crc32: 0xFCB0CD40,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E8: &[RomEntry] = &[
    RomEntry {
        name: "epr-7707a.c9",
        size: 0x8000,
        crc32: 0x45318738,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7708a.c10",
        size: 0x8000,
        crc32: 0x411BE9A4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7709a.c11",
        size: 0x8000,
        crc32: 0x74CEB5A8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E9: &[RomEntry] = &[
    RomEntry {
        name: "epr-7715.c5",
        size: 0x8000,
        crc32: 0xBF47E040,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7719.b2",
        size: 0x8000,
        crc32: 0xFA5C5D6C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10013.c6",
        size: 0x8000,
        crc32: 0x9A0919C5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10017.b3",
        size: 0x8000,
        crc32: 0x62AAFD95,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7717.c7",
        size: 0x8000,
        crc32: 0xFA64C86D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7721.b4",
        size: 0x8000,
        crc32: 0x62A9143E,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10015.c8",
        size: 0x8000,
        crc32: 0x582D3B6A,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10019.b5",
        size: 0x8000,
        crc32: 0xE020C38B,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static E10: &[RomEntry] = &[RomEntry {
    name: "epr-7710a.b1",
    size: 0x8000,
    crc32: 0xA19B8BA8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E11: &[RomEntry] = &[
    RomEntry {
        name: "epr-7711.c1",
        size: 0x8000,
        crc32: 0xEFA9AABD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7712.c2",
        size: 0x8000,
        crc32: 0x7BCD85CF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7713.c3",
        size: 0x8000,
        crc32: 0x33F292E7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7714.c4",
        size: 0x8000,
        crc32: 0x8FD48C47,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E12: &[RomEntry] = &[RomEntry {
    name: "317-0011a.mcu",
    size: 0x1000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
}];
static R1: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E7 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E8 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E9 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E10 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x20000, fill_byte: 0x00, entries: E11 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E12 },
];
static RL1: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x30000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x20000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
];
static SET_DUMPMTMT: RomSetDesc = RomSetDesc {
    shortname: "dumpmtmt",
    parent: Some("bodyslam"),
    bios: None,
    description: "Dump Matsumoto (Japan, 8751 317-0011a)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R1,
};
static LAY_DUMPMTMT: SetRomLayout = SetRomLayout { shortname: "dumpmtmt", regions: RL1 };
static E13: &[RomEntry] = &[
    RomEntry {
        name: "epr-7404.9b",
        size: 0x8000,
        crc32: 0xEC1655B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7401.6b",
        size: 0x8000,
        crc32: 0x2BEFA5E0,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7405.10b",
        size: 0x8000,
        crc32: 0x7A4F4E38,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7402.7b",
        size: 0x8000,
        crc32: 0xB7BEF762,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7406a.11b",
        size: 0x8000,
        crc32: 0xBB743639,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7403a.8b",
        size: 0x8000,
        crc32: 0x0A39A4D0,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E14: &[RomEntry] = &[
    RomEntry {
        name: "epr-7051.9a",
        size: 0x8000,
        crc32: 0x10CA255A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7052.10a",
        size: 0x8000,
        crc32: 0x2550DB0E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7053.11a",
        size: 0x8000,
        crc32: 0x5BFEA038,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E15: &[RomEntry] = &[
    RomEntry {
        name: "epr-7055.5a",
        size: 0x8000,
        crc32: 0x1FB860BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7059.2b",
        size: 0x8000,
        crc32: 0x3D14091D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7056.6a",
        size: 0x8000,
        crc32: 0xB35DD968,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7060.3b",
        size: 0x8000,
        crc32: 0x61BB3757,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7057.7a",
        size: 0x8000,
        crc32: 0x3E5A2B6F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7061.4b",
        size: 0x8000,
        crc32: 0xC808DAD5,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7058.8a",
        size: 0x8000,
        crc32: 0xB543675F,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7062.5b",
        size: 0x8000,
        crc32: 0x9168EB47,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static E16: &[RomEntry] = &[RomEntry {
    name: "epr-7054c.1b",
    size: 0x8000,
    crc32: 0x4443B744,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E17: &[RomEntry] = &[
    RomEntry {
        name: "epr-7063.1a",
        size: 0x8000,
        crc32: 0x45D8908A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7065.2a",
        size: 0x8000,
        crc32: 0x8C8F8CFF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7064.3a",
        size: 0x8000,
        crc32: 0x159F6636,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7066.4a",
        size: 0x8000,
        crc32: 0xF5CFA91F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static R2: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E13 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E14 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E15 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E16 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x20000, fill_byte: 0x00, entries: E17 },
];
static RL2: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x20000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x20000, fill_byte: 0x00, ops: O5 },
];
static SET_MJLEAGUE: RomSetDesc = RomSetDesc {
    shortname: "mjleague",
    parent: None,
    bios: None,
    description: "Major League",
    year: "1985",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R2,
};
static LAY_MJLEAGUE: SetRomLayout = SetRomLayout { shortname: "mjleague", regions: RL2 };
static E18: &[RomEntry] = &[
    RomEntry {
        name: "epr-7458a.9b",
        size: 0x8000,
        crc32: 0x42E7B23E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7455a.6b",
        size: 0x8000,
        crc32: 0x01631AB2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7459a.10b",
        size: 0x8000,
        crc32: 0x6B540637,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7456a.7b",
        size: 0x8000,
        crc32: 0x31CA583E,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7460.11b",
        size: 0x8000,
        crc32: 0xA444EA13,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7457.8b",
        size: 0x8000,
        crc32: 0x3B282C23,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E19: &[RomEntry] = &[
    RomEntry {
        name: "epr-7461.9c",
        size: 0x8000,
        crc32: 0xF6AF07F2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7462.10c",
        size: 0x8000,
        crc32: 0x7914AF28,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7463.11c",
        size: 0x8000,
        crc32: 0x827C5603,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E20: &[RomEntry] = &[
    RomEntry {
        name: "epr-7465.5c",
        size: 0x8000,
        crc32: 0x8A1AB7D7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7469.2b",
        size: 0x8000,
        crc32: 0xCB65AE4F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7466.6c",
        size: 0x8000,
        crc32: 0xB2D3F4F3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7470.3b",
        size: 0x8000,
        crc32: 0x16FC67B1,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7467.7c",
        size: 0x8000,
        crc32: 0x0AF68DE2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7471.4b",
        size: 0x8000,
        crc32: 0x13FAD5AC,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7468.8c",
        size: 0x8000,
        crc32: 0xDDFD40C0,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7472.5b",
        size: 0x8000,
        crc32: 0x8E2762EC,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static E21: &[RomEntry] = &[RomEntry {
    name: "epr-7464.1b",
    size: 0x8000,
    crc32: 0x9F291306,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E22: &[RomEntry] = &[
    RomEntry {
        name: "epr-7473.1c",
        size: 0x8000,
        crc32: 0x06EC75FA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7475.2c",
        size: 0x8000,
        crc32: 0x7ABD1206,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7474.3c",
        size: 0x8000,
        crc32: 0xDBF853B8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7476.4c",
        size: 0x8000,
        crc32: 0x5EBA655A,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E23: &[RomEntry] = &[RomEntry {
    name: "315-5194.mcu",
    size: 0x1000,
    crc32: 0xB7298F66,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E24: &[RomEntry] = &[
    RomEntry {
        name: "315-5147.pal16r6a.23g",
        size: 0x104,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "315-5143.pal16r6a.24g",
        size: 0x104,
        crc32: 0x00000000,
        offset: 0x104,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
    RomEntry {
        name: "315-5193.pls153.8j",
        size: 0xEB,
        crc32: 0x0FE1EEFD,
        offset: 0x208,
        flags: RomFlags::OPTIONAL,
    },
];
static O7: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x104, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x104, dst_off: 0x200, len: 0x104, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x208, dst_off: 0x400, len: 0xEB, mode: ChunkMode::Linear },
];
static R3: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E18 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E19 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E20 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E21 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x20000, fill_byte: 0x00, entries: E22 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E23 },
    RomRegionDesc { name: "plds", total_size: 0x2F3, fill_byte: 0x00, entries: E24 },
];
static RL3: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x20000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "plds", logical_size: 0x500, fill_byte: 0x00, ops: O7 },
];
static SET_QUARTET: RomSetDesc = RomSetDesc {
    shortname: "quartet",
    parent: None,
    bios: None,
    description: "Quartet (Rev A, 8751 315-5194)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R3,
};
static LAY_QUARTET: SetRomLayout = SetRomLayout { shortname: "quartet", regions: RL3 };
static E25: &[RomEntry] = &[
    RomEntry {
        name: "epr-7458.9b",
        size: 0x8000,
        crc32: 0x0096499F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7455.6b",
        size: 0x8000,
        crc32: 0xDA934390,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7459.10b",
        size: 0x8000,
        crc32: 0xD130CF61,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7456.7b",
        size: 0x8000,
        crc32: 0x7847149F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7460.11b",
        size: 0x8000,
        crc32: 0xA444EA13,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7457.8b",
        size: 0x8000,
        crc32: 0x3B282C23,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R4: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E25 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E19 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E20 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E21 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x20000, fill_byte: 0x00, entries: E22 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E23 },
    RomRegionDesc { name: "plds", total_size: 0x2F3, fill_byte: 0x00, entries: E24 },
];
static RL4: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x20000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "plds", logical_size: 0x500, fill_byte: 0x00, ops: O7 },
];
static SET_QUARTETA: RomSetDesc = RomSetDesc {
    shortname: "quarteta",
    parent: Some("quartet"),
    bios: None,
    description: "Quartet (8751 315-5194)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R4,
};
static LAY_QUARTETA: SetRomLayout = SetRomLayout { shortname: "quarteta", regions: RL4 };
static E26: &[RomEntry] = &[
    RomEntry {
        name: "epr-7695.b9",
        size: 0x8000,
        crc32: 0x67177CD8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7692.b6",
        size: 0x8000,
        crc32: 0x50F50B08,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7696.b10",
        size: 0x8000,
        crc32: 0x4273C3B7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7693.b7",
        size: 0x8000,
        crc32: 0x0AA337BB,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7697.b11",
        size: 0x8000,
        crc32: 0x3A6A375D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7694.b8",
        size: 0x8000,
        crc32: 0xD87B2CA2,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E27: &[RomEntry] = &[
    RomEntry {
        name: "epr-7698.c9",
        size: 0x8000,
        crc32: 0x547A6058,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7699.c10",
        size: 0x8000,
        crc32: 0x77EC901D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7700.c11",
        size: 0x8000,
        crc32: 0x7E348CCE,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E28: &[RomEntry] = &[RomEntry {
    name: "317-0010.bin",
    size: 0x1000,
    crc32: 0x8C2033EA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R5: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E26 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E27 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E20 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E21 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x20000, fill_byte: 0x00, entries: E22 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E28 },
];
static RL5: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x20000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
];
static SET_QUARTET2: RomSetDesc = RomSetDesc {
    shortname: "quartet2",
    parent: Some("quartet"),
    bios: None,
    description: "Quartet 2 (8751 317-0010)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R5,
};
static LAY_QUARTET2: SetRomLayout = SetRomLayout { shortname: "quartet2", regions: RL5 };
static E29: &[RomEntry] = &[
    RomEntry {
        name: "epr-7728.b9",
        size: 0x8000,
        crc32: 0x56A8C88E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7725.b6",
        size: 0x8000,
        crc32: 0xEE15FCC9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7729.b10",
        size: 0x8000,
        crc32: 0xBC242123,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7726.b7",
        size: 0x8000,
        crc32: 0x9D1C48E7,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7697.b11",
        size: 0x8000,
        crc32: 0x3A6A375D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7694.b8",
        size: 0x8000,
        crc32: 0xD87B2CA2,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R6: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E29 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E27 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E20 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E21 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x20000, fill_byte: 0x00, entries: E22 },
];
static RL6: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x20000, fill_byte: 0x00, ops: O5 },
];
static SET_QUARTET2A: RomSetDesc = RomSetDesc {
    shortname: "quartet2a",
    parent: Some("quartet"),
    bios: None,
    description: "Quartet 2 (unprotected)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R6,
};
static LAY_QUARTET2A: SetRomLayout = SetRomLayout { shortname: "quartet2a", regions: RL6 };
static E30: &[RomEntry] = &[
    RomEntry {
        name: "epr-10804.43",
        size: 0x8000,
        crc32: 0x23F78B83,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10802.26",
        size: 0x8000,
        crc32: 0x996768BD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10805.42",
        size: 0x8000,
        crc32: 0x53D7FE50,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10803.25",
        size: 0x8000,
        crc32: 0x0536DD33,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10732.41",
        size: 0x8000,
        crc32: 0xC5712BFC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10729.24",
        size: 0x8000,
        crc32: 0x3E520E30,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E31: &[RomEntry] = &[
    RomEntry {
        name: "epr-10739.95",
        size: 0x10000,
        crc32: 0xA29EC207,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10740.94",
        size: 0x10000,
        crc32: 0x47F93015,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10741.93",
        size: 0x10000,
        crc32: 0x4970739C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static O8: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Linear },
];
static E32: &[RomEntry] = &[
    RomEntry {
        name: "epr-10709.10",
        size: 0x10000,
        crc32: 0xADDF0A90,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10713.11",
        size: 0x10000,
        crc32: 0xECECDE3A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10710.17",
        size: 0x10000,
        crc32: 0x992369EB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10714.18",
        size: 0x10000,
        crc32: 0x91BF42FB,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10711.23",
        size: 0x10000,
        crc32: 0x29166EF6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10715.24",
        size: 0x10000,
        crc32: 0xA7C57384,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10712.29",
        size: 0x10000,
        crc32: 0x876AD019,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10716.30",
        size: 0x10000,
        crc32: 0x40BA1D48,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static O9: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x40001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x40000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x10001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x50001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x38000, dst_off: 0x50000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x20001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x48000, dst_off: 0x60001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x58000, dst_off: 0x60000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x30001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x68000, dst_off: 0x70001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0x30000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x78000, dst_off: 0x70000, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E33: &[RomEntry] = &[RomEntry {
    name: "epr-10705.12",
    size: 0x8000,
    crc32: 0x777B749E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E34: &[RomEntry] = &[
    RomEntry {
        name: "epr-10706.1",
        size: 0x8000,
        crc32: 0xAA114ACC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10707.2",
        size: 0x8000,
        crc32: 0x800C1D82,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10708.4",
        size: 0x8000,
        crc32: 0x5921EF52,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E35: &[RomEntry] = &[RomEntry {
    name: "317-0037.key",
    size: 0x2000,
    crc32: 0x68BB7745,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O10: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x2000, mode: ChunkMode::Linear }];
static R7: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E30 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E31 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E32 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E33 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x18000, fill_byte: 0x00, entries: E34 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E35 },
];
static RL7: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_ALIENSYN5: RomSetDesc = RomSetDesc {
    shortname: "aliensyn5",
    parent: Some("aliensyn"),
    bios: None,
    description: "Alien Syndrome (set 5, System 16A, FD1089B 317-0037)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R7,
};
static LAY_ALIENSYN5: SetRomLayout = SetRomLayout { shortname: "aliensyn5", regions: RL7 };
static E36: &[RomEntry] = &[
    RomEntry {
        name: "epr-10808.b9",
        size: 0x8000,
        crc32: 0xE669929F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10806.b6",
        size: 0x8000,
        crc32: 0x9F7F8FDD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10809.b10",
        size: 0x8000,
        crc32: 0x9A424919,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10807.b7",
        size: 0x8000,
        crc32: 0x3D2C3530,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10701.b11",
        size: 0x8000,
        crc32: 0x92171751,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10698.b8",
        size: 0x8000,
        crc32: 0xC1E4FDC0,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E37: &[RomEntry] = &[
    RomEntry {
        name: "epr-10739.c9",
        size: 0x10000,
        crc32: 0xA29EC207,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10740.c10",
        size: 0x10000,
        crc32: 0x47F93015,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10741.c11",
        size: 0x10000,
        crc32: 0x4970739C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E38: &[RomEntry] = &[
    RomEntry {
        name: "epr-10709.c5",
        size: 0x10000,
        crc32: 0xADDF0A90,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10713.b2",
        size: 0x10000,
        crc32: 0xECECDE3A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10710.c6",
        size: 0x10000,
        crc32: 0x992369EB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10714.b3",
        size: 0x10000,
        crc32: 0x91BF42FB,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10711.c7",
        size: 0x10000,
        crc32: 0x29166EF6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10715.b4",
        size: 0x10000,
        crc32: 0xA7C57384,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10712.c8",
        size: 0x10000,
        crc32: 0x876AD019,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10716.b5",
        size: 0x10000,
        crc32: 0x40BA1D48,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E39: &[RomEntry] = &[RomEntry {
    name: "epr-10705.b1",
    size: 0x8000,
    crc32: 0x777B749E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E40: &[RomEntry] = &[
    RomEntry {
        name: "epr-10706.c1",
        size: 0x8000,
        crc32: 0xAA114ACC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10707.c2",
        size: 0x8000,
        crc32: 0x800C1D82,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10708.c3",
        size: 0x8000,
        crc32: 0x5921EF52,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E41: &[RomEntry] = &[RomEntry {
    name: "317-0033.key",
    size: 0x2000,
    crc32: 0x68BB7745,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R8: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E36 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E37 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E38 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E39 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x18000, fill_byte: 0x00, entries: E40 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E41 },
];
static RL8: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_ALIENSYN2: RomSetDesc = RomSetDesc {
    shortname: "aliensyn2",
    parent: Some("aliensyn"),
    bios: None,
    description: "Alien Syndrome (set 2, System 16A, FD1089A 317-0033)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R8,
};
static LAY_ALIENSYN2: SetRomLayout = SetRomLayout { shortname: "aliensyn2", regions: RL8 };
static E42: &[RomEntry] = &[
    RomEntry {
        name: "epr-10699.43",
        size: 0x8000,
        crc32: 0x3FD38D17,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10696.26",
        size: 0x8000,
        crc32: 0xD734F19F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10700.42",
        size: 0x8000,
        crc32: 0x3B04B252,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10697.25",
        size: 0x8000,
        crc32: 0xF2BC123D,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10701.41",
        size: 0x8000,
        crc32: 0x92171751,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10698.24",
        size: 0x8000,
        crc32: 0xC1E4FDC0,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R9: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E42 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E31 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E32 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E33 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x18000, fill_byte: 0x00, entries: E34 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E41 },
];
static RL9: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_ALIENSYNJO: RomSetDesc = RomSetDesc {
    shortname: "aliensynjo",
    parent: Some("aliensyn"),
    bios: None,
    description: "Alien Syndrome (set 1, Japan, old, System 16A, FD1089A 317-0033)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R9,
};
static LAY_ALIENSYNJO: SetRomLayout = SetRomLayout { shortname: "aliensynjo", regions: RL9 };
static E43: &[RomEntry] = &[
    RomEntry {
        name: "epr-11573.43",
        size: 0x10000,
        crc32: 0xCA116367,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11571.26",
        size: 0x10000,
        crc32: 0x5631D1D6,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11574.42",
        size: 0x10000,
        crc32: 0x8D3ED7BD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11572.25",
        size: 0x10000,
        crc32: 0x35C27C25,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static O11: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E44: &[RomEntry] = &[RomEntry {
    name: "317-0060.key",
    size: 0x2000,
    crc32: 0xF4EE940F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E45: &[RomEntry] = &[
    RomEntry {
        name: "epr-11575.95",
        size: 0x10000,
        crc32: 0xBAB9FBF3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11576.94",
        size: 0x10000,
        crc32: 0x067ED682,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11577.93",
        size: 0x10000,
        crc32: 0xF67CF331,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E46: &[RomEntry] = &[
    RomEntry {
        name: "epr-11501.10",
        size: 0x10000,
        crc32: 0x09179EAD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11505.11",
        size: 0x10000,
        crc32: 0xB67F1ECF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11502.17",
        size: 0x10000,
        crc32: 0x7464BAE4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11506.18",
        size: 0x10000,
        crc32: 0xB0104DEF,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11503.23",
        size: 0x10000,
        crc32: 0x344C0692,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11507.24",
        size: 0x10000,
        crc32: 0xA2AF710A,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11504.29",
        size: 0x10000,
        crc32: 0x42B4A5F8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11508.30",
        size: 0x10000,
        crc32: 0x5CBB833C,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E47: &[RomEntry] = &[RomEntry {
    name: "epr-11578.12",
    size: 0x8000,
    crc32: 0x3D58E39A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E48: &[RomEntry] = &[
    RomEntry {
        name: "epr-11579.1",
        size: 0x8000,
        crc32: 0x1A994135,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11580.2",
        size: 0x8000,
        crc32: 0x961646ED,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11581.4",
        size: 0x8000,
        crc32: 0xD271A6E5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11582.5",
        size: 0x8000,
        crc32: 0xBCBE3D8A,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static R10: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E43 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E44 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E45 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E46 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E47 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x20000, fill_byte: 0x00, entries: E48 },
];
static RL10: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x20000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x20000, fill_byte: 0x00, ops: O5 },
];
static SET_ACEATTACA: RomSetDesc = RomSetDesc {
    shortname: "aceattaca",
    parent: Some("aceattac"),
    bios: None,
    description: "Ace Attacker (Japan, System 16A, FD1094 317-0060)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R10,
};
static LAY_ACEATTACA: SetRomLayout = SetRomLayout { shortname: "aceattaca", regions: RL10 };
static E49: &[RomEntry] = &[
    RomEntry {
        name: "epr-10350",
        size: 0x8000,
        crc32: 0xF2CD6B3F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10353",
        size: 0x8000,
        crc32: 0x5A757DC9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10349",
        size: 0x8000,
        crc32: 0x4B434C37,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10352",
        size: 0x8000,
        crc32: 0xF8ABB143,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10348",
        size: 0x8000,
        crc32: 0xE51E3012,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10351",
        size: 0x8000,
        crc32: 0xEDE21D8D,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static O12: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E50: &[RomEntry] = &[
    RomEntry {
        name: "epr-10281.95",
        size: 0x10000,
        crc32: 0x30E92CDA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10282.94",
        size: 0x10000,
        crc32: 0xB67B8910,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10283.93",
        size: 0x10000,
        crc32: 0xE7DBFD2D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E51: &[RomEntry] = &[
    RomEntry {
        name: "epr-10285",
        size: 0x8000,
        crc32: 0x98AA3D04,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10286",
        size: 0x8000,
        crc32: 0x8DA050CF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10287",
        size: 0x8000,
        crc32: 0x7989B74A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10288",
        size: 0x8000,
        crc32: 0xD3CE551A,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10289",
        size: 0x8000,
        crc32: 0xC59D1B98,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10290",
        size: 0x8000,
        crc32: 0x39354223,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10291",
        size: 0x8000,
        crc32: 0x6E4B245C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10292",
        size: 0x8000,
        crc32: 0xCEF289A3,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static O13: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x20001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x30001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x38000, dst_off: 0x30000, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E52: &[RomEntry] = &[RomEntry {
    name: "epr-10284.12",
    size: 0x8000,
    crc32: 0x8FF09116,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E53: &[RomEntry] = &[RomEntry {
    name: "317-0018.key",
    size: 0x2000,
    crc32: 0x65B5B1AF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R11: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E49 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E50 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E51 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E52 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E53 },
];
static RL11: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_AFIGHTER: RomSetDesc = RomSetDesc {
    shortname: "afighter",
    parent: None,
    bios: None,
    description: "Action Fighter (FD1089A 317-0018)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R11,
};
static LAY_AFIGHTER: SetRomLayout = SetRomLayout { shortname: "afighter", regions: RL11 };
static E54: &[RomEntry] = &[
    RomEntry {
        name: "epr10315.bin",
        size: 0x8000,
        crc32: 0x2EA55EAE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10318.bin",
        size: 0x8000,
        crc32: 0xD05B240D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10316.bin",
        size: 0x8000,
        crc32: 0x07522474,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10319.bin",
        size: 0x8000,
        crc32: 0xE48C4D80,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10317.bin",
        size: 0x8000,
        crc32: 0x6E00DB36,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10320.bin",
        size: 0x8000,
        crc32: 0x5F97C2FA,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R12: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E54 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E50 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E51 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E52 },
];
static RL12: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_AFIGHTERA: RomSetDesc = RomSetDesc {
    shortname: "afightera",
    parent: Some("afighter"),
    bios: None,
    description: "Action Fighter (unprotected)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R12,
};
static LAY_AFIGHTERA: SetRomLayout = SetRomLayout { shortname: "afightera", regions: RL12 };
static E55: &[RomEntry] = &[
    RomEntry {
        name: "epr10293.bin",
        size: 0x8000,
        crc32: 0x186AE21A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10296.bin",
        size: 0x8000,
        crc32: 0x7370E889,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10294.bin",
        size: 0x8000,
        crc32: 0x07522474,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10297.bin",
        size: 0x8000,
        crc32: 0xE48C4D80,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10295.bin",
        size: 0x8000,
        crc32: 0xA940FDE6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10298.bin",
        size: 0x8000,
        crc32: 0xF6BAB36E,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R13: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E55 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E50 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E51 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E52 },
];
static RL13: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_AFIGHTERB: RomSetDesc = RomSetDesc {
    shortname: "afighterb",
    parent: Some("afighter"),
    bios: None,
    description: "Action Fighter (unprotected, analog controls)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R13,
};
static LAY_AFIGHTERB: SetRomLayout = SetRomLayout { shortname: "afighterb", regions: RL13 };
static E56: &[RomEntry] = &[
    RomEntry {
        name: "epr10299.bin",
        size: 0x8000,
        crc32: 0xD57B0955,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10302.bin",
        size: 0x8000,
        crc32: 0xE4CCEFA2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10300.bin",
        size: 0x8000,
        crc32: 0x1C91BAA1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10303.bin",
        size: 0x8000,
        crc32: 0xFB67BDCE,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10301.bin",
        size: 0x8000,
        crc32: 0x6B4EF29B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10304.bin",
        size: 0x8000,
        crc32: 0x756F5472,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R14: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E56 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E50 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E51 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E52 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E53 },
];
static RL14: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_AFIGHTERC: RomSetDesc = RomSetDesc {
    shortname: "afighterc",
    parent: Some("afighter"),
    bios: None,
    description: "Action Fighter (FD1089B 317-unknown)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R14,
};
static LAY_AFIGHTERC: SetRomLayout = SetRomLayout { shortname: "afighterc", regions: RL14 };
static E57: &[RomEntry] = &[
    RomEntry {
        name: "epr10275.bin",
        size: 0x8000,
        crc32: 0x964C1985,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10278.bin",
        size: 0x8000,
        crc32: 0x13C6BBAD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10276.bin",
        size: 0x8000,
        crc32: 0x1C91BAA1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10279.bin",
        size: 0x8000,
        crc32: 0xFB67BDCE,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10277.bin",
        size: 0x8000,
        crc32: 0xA1534A1B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10280.bin",
        size: 0x8000,
        crc32: 0x9BC5496C,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R15: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E57 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E50 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E51 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E52 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E53 },
];
static RL15: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O13 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_AFIGHTERD: RomSetDesc = RomSetDesc {
    shortname: "afighterd",
    parent: Some("afighter"),
    bios: None,
    description: "Action Fighter (FD1089B 317-unknown, analog controls)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R15,
};
static LAY_AFIGHTERD: SetRomLayout = SetRomLayout { shortname: "afighterd", regions: RL15 };
static E58: &[RomEntry] = &[
    RomEntry {
        name: "epr-10447.43",
        size: 0x10000,
        crc32: 0x29E87F71,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10445.26",
        size: 0x10000,
        crc32: 0x25CE5B6F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10448.42",
        size: 0x10000,
        crc32: 0x05BAEDB5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10446.25",
        size: 0x10000,
        crc32: 0xCD61D23C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E59: &[RomEntry] = &[
    RomEntry {
        name: "epr-10431.95",
        size: 0x8000,
        crc32: 0xA7962C39,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10432.94",
        size: 0x8000,
        crc32: 0xDB8CD24E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10433.93",
        size: 0x8000,
        crc32: 0xE163C8C2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E60: &[RomEntry] = &[
    RomEntry {
        name: "epr-10437.10",
        size: 0x8000,
        crc32: 0x522F7618,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10441.11",
        size: 0x8000,
        crc32: 0x74E3A35C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10438.17",
        size: 0x8000,
        crc32: 0x738A6362,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10442.18",
        size: 0x8000,
        crc32: 0x86CB9C14,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10439.23",
        size: 0x8000,
        crc32: 0xB391ACA7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10443.24",
        size: 0x8000,
        crc32: 0x95D32635,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10440.29",
        size: 0x8000,
        crc32: 0x23939508,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10444.30",
        size: 0x8000,
        crc32: 0x82115823,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static E61: &[RomEntry] = &[RomEntry {
    name: "epr-10434.12",
    size: 0x8000,
    crc32: 0x77141CCE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E62: &[RomEntry] = &[
    RomEntry {
        name: "epr-10435.1",
        size: 0x8000,
        crc32: 0xAD89F6E3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10436.2",
        size: 0x8000,
        crc32: 0x96C76613,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static O14: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x8000, mode: ChunkMode::Linear },
];
static R16: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E58 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E59 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E60 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E61 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x10000, fill_byte: 0x00, entries: E62 },
];
static RL16: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x10000, fill_byte: 0x00, ops: O14 },
];
static SET_ALEXKIDD: RomSetDesc = RomSetDesc {
    shortname: "alexkidd",
    parent: None,
    bios: None,
    description: "Alex Kidd: The Lost Stars (set 2, unprotected)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R16,
};
static LAY_ALEXKIDD: SetRomLayout = SetRomLayout { shortname: "alexkidd", regions: RL16 };
static E63: &[RomEntry] = &[
    RomEntry {
        name: "epr-10429.43",
        size: 0x10000,
        crc32: 0xBDF49ECA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10427.26",
        size: 0x10000,
        crc32: 0xF6E3DD29,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10430.42",
        size: 0x10000,
        crc32: 0x89E3439F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10428.25",
        size: 0x10000,
        crc32: 0xDBED3210,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E64: &[RomEntry] = &[RomEntry {
    name: "317-0021.key",
    size: 0x2000,
    crc32: 0x504388A3,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static R17: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E63 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E59 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E60 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E61 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x10000, fill_byte: 0x00, entries: E62 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E64 },
];
static RL17: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x10000, fill_byte: 0x00, ops: O14 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_ALEXKIDD1: RomSetDesc = RomSetDesc {
    shortname: "alexkidd1",
    parent: Some("alexkidd"),
    bios: None,
    description: "Alex Kidd: The Lost Stars (set 1, FD1089A 317-0021)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R17,
};
static LAY_ALEXKIDD1: SetRomLayout = SetRomLayout { shortname: "alexkidd1", regions: RL17 };
static E65: &[RomEntry] = &[
    RomEntry {
        name: "epr-7385a.43",
        size: 0x8000,
        crc32: 0x4091AF42,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7382a.26",
        size: 0x8000,
        crc32: 0x77D67BFD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7386a.42",
        size: 0x8000,
        crc32: 0xB0A67CD0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7383a.25",
        size: 0x8000,
        crc32: 0x5F79B2A9,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7387.41",
        size: 0x8000,
        crc32: 0x0ACD335D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7384.24",
        size: 0x8000,
        crc32: 0xFD909341,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E66: &[RomEntry] = &[
    RomEntry {
        name: "epr-7388.95",
        size: 0x8000,
        crc32: 0x8EB02F6B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7389.94",
        size: 0x8000,
        crc32: 0x2F4F71B8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7390.93",
        size: 0x8000,
        crc32: 0xD90609C6,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E67: &[RomEntry] = &[
    RomEntry {
        name: "epr-7392.10",
        size: 0x8000,
        crc32: 0x5BB7C8B6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7396.11",
        size: 0x8000,
        crc32: 0x74AE4B57,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7393.17",
        size: 0x8000,
        crc32: 0x14FC7E82,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7397.18",
        size: 0x8000,
        crc32: 0xE05A1E25,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7394.23",
        size: 0x8000,
        crc32: 0x531CA13F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7398.24",
        size: 0x8000,
        crc32: 0x68807B49,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E68: &[RomEntry] = &[RomEntry {
    name: "epr-7535a.12",
    size: 0x8000,
    crc32: 0xBC1374FA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R18: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E65 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E66 },
    RomRegionDesc { name: "sprites", total_size: 0x30000, fill_byte: 0x00, entries: E67 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E68 },
];
static RL18: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x30000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_FANTZONE: RomSetDesc = RomSetDesc {
    shortname: "fantzone",
    parent: None,
    bios: None,
    description: "Fantasy Zone (Rev A, unprotected)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R18,
};
static LAY_FANTZONE: SetRomLayout = SetRomLayout { shortname: "fantzone", regions: RL18 };
static E69: &[RomEntry] = &[
    RomEntry {
        name: "epr-7385.43",
        size: 0x8000,
        crc32: 0x5CB64450,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7382.26",
        size: 0x8000,
        crc32: 0x3FDA7416,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7386.42",
        size: 0x8000,
        crc32: 0x15810ACE,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7383.25",
        size: 0x8000,
        crc32: 0xA001E10A,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7387.41",
        size: 0x8000,
        crc32: 0x0ACD335D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7384.24",
        size: 0x8000,
        crc32: 0xFD909341,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E70: &[RomEntry] = &[RomEntry {
    name: "epr-7535.12",
    size: 0x8000,
    crc32: 0x0CB2126A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R19: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E69 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E66 },
    RomRegionDesc { name: "sprites", total_size: 0x30000, fill_byte: 0x00, entries: E67 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E70 },
];
static RL19: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x30000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_FANTZONE1: RomSetDesc = RomSetDesc {
    shortname: "fantzone1",
    parent: Some("fantzone"),
    bios: None,
    description: "Fantasy Zone (unprotected)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R19,
};
static LAY_FANTZONE1: SetRomLayout = SetRomLayout { shortname: "fantzone1", regions: RL19 };
static E71: &[RomEntry] = &[RomEntry {
    name: "epr-7391.12",
    size: 0x8000,
    crc32: 0xC03E155E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R20: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E69 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E66 },
    RomRegionDesc { name: "sprites", total_size: 0x30000, fill_byte: 0x00, entries: E67 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E71 },
];
static RL20: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x30000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_FANTZONEP: RomSetDesc = RomSetDesc {
    shortname: "fantzonep",
    parent: Some("fantzone"),
    bios: None,
    description: "Fantasy Zone (317-5000)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R20,
};
static LAY_FANTZONEP: SetRomLayout = SetRomLayout { shortname: "fantzonep", regions: RL20 };
static E72: &[RomEntry] = &[
    RomEntry {
        name: "epr-10170.43",
        size: 0x8000,
        crc32: 0x063C6D76,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10167.26",
        size: 0x8000,
        crc32: 0x0EE190B0,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10171.42",
        size: 0x8000,
        crc32: 0x2CA92D64,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10168.25",
        size: 0x8000,
        crc32: 0x850964AD,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10172.41",
        size: 0x8000,
        crc32: 0xB5B624F0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10169.24",
        size: 0x8000,
        crc32: 0x9C57D613,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E73: &[RomEntry] = &[RomEntry {
    name: "317-0016.key",
    size: 0x2000,
    crc32: 0x16869A2C,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static R21: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E72 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E66 },
    RomRegionDesc { name: "sprites", total_size: 0x30000, fill_byte: 0x00, entries: E67 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E68 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E73 },
];
static RL21: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x30000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_FANTZONEE: RomSetDesc = RomSetDesc {
    shortname: "fantzonee",
    parent: Some("fantzone"),
    bios: None,
    description: "Fantasy Zone (FD1089B 317-0016)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R21,
};
static LAY_FANTZONEE: SetRomLayout = SetRomLayout { shortname: "fantzonee", regions: RL21 };
static E74: &[RomEntry] = &[
    RomEntry {
        name: "ic43-prg-dd2c.bin",
        size: 0x8000,
        crc32: 0x895436E1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic26-prg20-658q.bin",
        size: 0x8000,
        crc32: 0xA0D53B86,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic42-prg13-eb1f.bin",
        size: 0x8000,
        crc32: 0xA08E9D65,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic25-prg15-2b8c.bin",
        size: 0x8000,
        crc32: 0x7E6FDAE0,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7387.41",
        size: 0x8000,
        crc32: 0x0ACD335D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic24-prg20-2f57.bin",
        size: 0x8000,
        crc32: 0xFD909341,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E75: &[RomEntry] = &[
    RomEntry {
        name: "ic95-1413.bin",
        size: 0x8000,
        crc32: 0x158AF770,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic94-3e96.bin",
        size: 0x8000,
        crc32: 0x2FEA4FE7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic93-de1b.bin",
        size: 0x8000,
        crc32: 0x335FE57A,
        offset: 0x10000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "epr-7390.93",
        size: 0x8000,
        crc32: 0xD90609C6,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static O15: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x8000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
];
static E76: &[RomEntry] = &[
    RomEntry {
        name: "epr-7392.10",
        size: 0x8000,
        crc32: 0x5BB7C8B6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic11-6235.bin",
        size: 0x8000,
        crc32: 0x74AE4B57,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic17-5f7c.bin",
        size: 0x8000,
        crc32: 0x9D5B5BE8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-7393.17",
        size: 0x8000,
        crc32: 0x14FC7E82,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic18-2614.bin",
        size: 0x8000,
        crc32: 0xE05A1E25,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic23",
        size: 0x8000,
        crc32: 0x531CA13F,
        offset: 0x28000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "ic24",
        size: 0x8000,
        crc32: 0x68807B49,
        offset: 0x30000,
        flags: RomFlags::BAD_DUMP,
    },
];
static O16: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x10001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x20001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E77: &[RomEntry] = &[RomEntry {
    name: "ic12-sound-56-5.bin",
    size: 0x8000,
    crc32: 0xE62DDFF6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E78: &[RomEntry] = &[RomEntry {
    name: "8751.bin",
    size: 0x1000,
    crc32: 0xC0D325E6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R22: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E74 },
    RomRegionDesc { name: "gfx1", total_size: 0x20000, fill_byte: 0x00, entries: E75 },
    RomRegionDesc { name: "sprites", total_size: 0x38000, fill_byte: 0xFF, entries: E76 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E77 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E78 },
];
static RL22: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O15 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0xFF, ops: O16 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
];
static SET_FANTZONEPR: RomSetDesc = RomSetDesc {
    shortname: "fantzonepr",
    parent: Some("fantzone"),
    bios: None,
    description: "Fantasy Zone (prototype)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R22,
};
static LAY_FANTZONEPR: SetRomLayout = SetRomLayout { shortname: "fantzonepr", regions: RL22 };
static E79: &[RomEntry] = &[
    RomEntry {
        name: "epr-11833.43",
        size: 0x10000,
        crc32: 0x5EB1405C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11832.26",
        size: 0x10000,
        crc32: 0x718A3FE4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static O17: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E80: &[RomEntry] = &[RomEntry {
    name: "317-0071.key",
    size: 0x2000,
    crc32: 0xC69949EC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E81: &[RomEntry] = &[
    RomEntry {
        name: "epr-11834.95",
        size: 0x10000,
        crc32: 0xDF4E18AB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11835.94",
        size: 0x10000,
        crc32: 0x6A07ACC0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11836.93",
        size: 0x10000,
        crc32: 0x93C74928,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E82: &[RomEntry] = &[
    RomEntry {
        name: "epr-11842.10",
        size: 0x10000,
        crc32: 0xB6E94727,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11845.11",
        size: 0x10000,
        crc32: 0x17E8D5D5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11843.17",
        size: 0x10000,
        crc32: 0x3E670098,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11846.18",
        size: 0x10000,
        crc32: 0x50EB71CC,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11844.23",
        size: 0x10000,
        crc32: 0x05733CA8,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11847.24",
        size: 0x10000,
        crc32: 0x81E49697,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static O18: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x40001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x40000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x10001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x50001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x38000, dst_off: 0x50000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x20001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x48000, dst_off: 0x60001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x58000, dst_off: 0x60000, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E83: &[RomEntry] = &[RomEntry {
    name: "epr-11837.12",
    size: 0x8000,
    crc32: 0x74D11552,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E84: &[RomEntry] = &[
    RomEntry {
        name: "epr-11838.1",
        size: 0x8000,
        crc32: 0xA465CD69,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11839.2",
        size: 0x8000,
        crc32: 0x99DE6197,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11840.4",
        size: 0x8000,
        crc32: 0x9854E8B3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11841.5",
        size: 0x8000,
        crc32: 0x1E89877E,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static R23: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E79 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E80 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E81 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E82 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E83 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x20000, fill_byte: 0x00, entries: E84 },
];
static RL23: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O18 },
    RegionLayout { name: "soundcpu", logical_size: 0x20000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x20000, fill_byte: 0x00, ops: O5 },
];
static SET_PASSSHT16A: RomSetDesc = RomSetDesc {
    shortname: "passsht16a",
    parent: Some("passsht"),
    bios: None,
    description: "Passing Shot (Japan, 4 Players, System 16A) (FD1094 317-0071)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R23,
};
static LAY_PASSSHT16A: SetRomLayout = SetRomLayout { shortname: "passsht16a", regions: RL23 };
static E85: &[RomEntry] = &[
    RomEntry {
        name: "epr-10970.43",
        size: 0x8000,
        crc32: 0xB8FA4A2C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10968.26",
        size: 0x8000,
        crc32: 0xA3F97793,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10971.42",
        size: 0x8000,
        crc32: 0xC44A0328,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10969.25",
        size: 0x8000,
        crc32: 0x455D15BD,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10755.41",
        size: 0x8000,
        crc32: 0x405E3969,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10752.24",
        size: 0x8000,
        crc32: 0x77453740,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E86: &[RomEntry] = &[
    RomEntry {
        name: "epr-10756.95",
        size: 0x10000,
        crc32: 0x44D8A506,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10757.94",
        size: 0x10000,
        crc32: 0x497E1740,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10758.93",
        size: 0x10000,
        crc32: 0x61D61486,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E87: &[RomEntry] = &[
    RomEntry {
        name: "epr-10760.10",
        size: 0x10000,
        crc32: 0x30E2C50A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10763.11",
        size: 0x10000,
        crc32: 0x794E3E8B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10761.17",
        size: 0x10000,
        crc32: 0x6A8B3FD0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10764.18",
        size: 0x10000,
        crc32: 0x602DA5D5,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10762.23",
        size: 0x10000,
        crc32: 0xB9DE3AEB,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10765.24",
        size: 0x10000,
        crc32: 0x0A73A057,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E88: &[RomEntry] = &[RomEntry {
    name: "epr-10759.12",
    size: 0x8000,
    crc32: 0xD7F9649F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E89: &[RomEntry] = &[RomEntry {
    name: "317-0027.key",
    size: 0x2000,
    crc32: 0x7BDEED05,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R24: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E85 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E86 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E87 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E88 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E89 },
];
static RL24: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x70000, fill_byte: 0x00, ops: O18 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_SDI: RomSetDesc = RomSetDesc {
    shortname: "sdi",
    parent: None,
    bios: None,
    description: "SDI - Strategic Defense Initiative (Japan, newer, System 16A, FD1089B 317-0027)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R24,
};
static LAY_SDI: SetRomLayout = SetRomLayout { shortname: "sdi", regions: RL24 };
static E90: &[RomEntry] = &[
    RomEntry {
        name: "epr-10881.43",
        size: 0x8000,
        crc32: 0x3455A6A0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10879.26",
        size: 0x8000,
        crc32: 0x3EC416DE,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10882.42",
        size: 0x8000,
        crc32: 0xF2AC1CEC,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10880.25",
        size: 0x8000,
        crc32: 0x67E088A2,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10755.41",
        size: 0x8000,
        crc32: 0x405E3969,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10752.24",
        size: 0x8000,
        crc32: 0x77453740,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R25: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E90 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E86 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E87 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E88 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E89 },
];
static RL25: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x70000, fill_byte: 0x00, ops: O18 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_SDIA: RomSetDesc = RomSetDesc {
    shortname: "sdia",
    parent: Some("sdi"),
    bios: None,
    description: "SDI - Strategic Defense Initiative (Japan, old, System 16A, FD1089B 317-0027)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R25,
};
static LAY_SDIA: SetRomLayout = SetRomLayout { shortname: "sdia", regions: RL25 };
static E91: &[RomEntry] = &[
    RomEntry {
        name: "epr-12010.43",
        size: 0x10000,
        crc32: 0x7DF7F4A2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12008.26",
        size: 0x10000,
        crc32: 0xF5AE64CD,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12011.42",
        size: 0x10000,
        crc32: 0x9D46E707,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12009.25",
        size: 0x10000,
        crc32: 0x7961D07E,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E92: &[RomEntry] = &[
    RomEntry {
        name: "epr-11264.95",
        size: 0x10000,
        crc32: 0x46627E7D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11265.94",
        size: 0x10000,
        crc32: 0x87D0F321,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11266.93",
        size: 0x10000,
        crc32: 0xEFB4AF87,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E93: &[RomEntry] = &[
    RomEntry {
        name: "epr-11290.10",
        size: 0x10000,
        crc32: 0x611F413A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11294.11",
        size: 0x10000,
        crc32: 0x5EB00FC1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11291.17",
        size: 0x10000,
        crc32: 0x3C0797C0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11295.18",
        size: 0x10000,
        crc32: 0x25307EF8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11292.23",
        size: 0x10000,
        crc32: 0xC29AC34E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11296.24",
        size: 0x10000,
        crc32: 0x04A437F8,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11293.29",
        size: 0x10000,
        crc32: 0x41F41063,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11297.30",
        size: 0x10000,
        crc32: 0xB6E1FD72,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E94: &[RomEntry] = &[RomEntry {
    name: "epr-11267.12",
    size: 0x8000,
    crc32: 0xDD50B745,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E95: &[RomEntry] = &[RomEntry {
    name: "epr-11268.1",
    size: 0x8000,
    crc32: 0x6D7966DA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R26: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E91 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E92 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E93 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E94 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x8000, fill_byte: 0x00, entries: E95 },
];
static RL26: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x20000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x8000, fill_byte: 0x00, ops: O3 },
];
static SET_SHINOBI: RomSetDesc = RomSetDesc {
    shortname: "shinobi",
    parent: None,
    bios: None,
    description: "Shinobi (set 6, System 16A) (unprotected)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R26,
};
static LAY_SHINOBI: SetRomLayout = SetRomLayout { shortname: "shinobi", regions: RL26 };
static E96: &[RomEntry] = &[
    RomEntry {
        name: "epr-11262.42",
        size: 0x10000,
        crc32: 0xD4B8DF12,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11260.27",
        size: 0x10000,
        crc32: 0x2835C95D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11263.43",
        size: 0x10000,
        crc32: 0xA2A620BD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11261.25",
        size: 0x10000,
        crc32: 0xA3CEDA52,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E97: &[RomEntry] = &[RomEntry {
    name: "317-0050.key",
    size: 0x2000,
    crc32: 0x82C39CED,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R27: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E96 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E97 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E92 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E93 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E94 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x8000, fill_byte: 0x00, entries: E95 },
];
static RL27: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x20000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x8000, fill_byte: 0x00, ops: O3 },
];
static SET_SHINOBI1: RomSetDesc = RomSetDesc {
    shortname: "shinobi1",
    parent: Some("shinobi"),
    bios: None,
    description: "Shinobi (set 1, System 16A) (FD1094 317-0050)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R27,
};
static LAY_SHINOBI1: SetRomLayout = SetRomLayout { shortname: "shinobi1", regions: RL27 };
static E98: &[RomEntry] = &[
    RomEntry { name: "b3", size: 0x10000, crc32: 0x38E59646, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b1",
        size: 0x10000,
        crc32: 0x8529D192,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b4",
        size: 0x10000,
        crc32: 0xA2A620BD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b2",
        size: 0x10000,
        crc32: 0xA3CEDA52,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E99: &[RomEntry] = &[
    RomEntry { name: "b5", size: 0x10000, crc32: 0x46627E7D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b6",
        size: 0x10000,
        crc32: 0x87D0F321,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b7",
        size: 0x10000,
        crc32: 0xEFB4AF87,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E100: &[RomEntry] = &[
    RomEntry { name: "b10", size: 0x10000, crc32: 0x611F413A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b14",
        size: 0x10000,
        crc32: 0x5EB00FC1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b11",
        size: 0x10000,
        crc32: 0x3C0797C0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b15",
        size: 0x10000,
        crc32: 0x25307EF8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b12",
        size: 0x10000,
        crc32: 0xC29AC34E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b16",
        size: 0x10000,
        crc32: 0x04A437F8,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b13",
        size: 0x10000,
        crc32: 0x7E98BD36,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b17",
        size: 0x10000,
        crc32: 0x0315CF42,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E101: &[RomEntry] =
    &[RomEntry { name: "b8", size: 0x8000, crc32: 0xDD50B745, offset: 0x0, flags: RomFlags::NONE }];
static E102: &[RomEntry] =
    &[RomEntry { name: "b9", size: 0x8000, crc32: 0x6D7966DA, offset: 0x0, flags: RomFlags::NONE }];
static R28: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E98 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E99 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E100 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E101 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x8000, fill_byte: 0x00, entries: E102 },
];
static RL28: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x20000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x8000, fill_byte: 0x00, ops: O3 },
];
static SET_SHINOBLS: RomSetDesc = RomSetDesc {
    shortname: "shinobls",
    parent: Some("shinobi"),
    bios: None,
    description: "Shinobi (Star bootleg, System 16A)",
    year: "1987",
    manufacturer: "bootleg (Star)",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R28,
};
static LAY_SHINOBLS: SetRomLayout = SetRomLayout { shortname: "shinobls", regions: RL28 };
static E103: &[RomEntry] = &[
    RomEntry { name: "4.3k", size: 0x10000, crc32: 0xC178A39C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.3n",
        size: 0x10000,
        crc32: 0x5AD8EBF2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.2k",
        size: 0x10000,
        crc32: 0xA2A620BD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.2n",
        size: 0x10000,
        crc32: 0xA3CEDA52,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E104: &[RomEntry] = &[
    RomEntry { name: "8.3b", size: 0x10000, crc32: 0x46627E7D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "7.4b",
        size: 0x10000,
        crc32: 0x87D0F321,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.5b",
        size: 0x10000,
        crc32: 0xEFB4AF87,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E105: &[RomEntry] = &[
    RomEntry { name: "9.6r", size: 0x10000, crc32: 0x611F413A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "13.8r",
        size: 0x10000,
        crc32: 0x5EB00FC1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.6q",
        size: 0x10000,
        crc32: 0x3C0797C0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.8q",
        size: 0x10000,
        crc32: 0x25307EF8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.6p",
        size: 0x10000,
        crc32: 0xC29AC34E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.8p",
        size: 0x10000,
        crc32: 0x04A437F8,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.6n",
        size: 0x10000,
        crc32: 0x41F41063,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.8n",
        size: 0x10000,
        crc32: 0xB6E1FD72,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E106: &[RomEntry] = &[RomEntry {
    name: "1.5s",
    size: 0x8000,
    crc32: 0xDD50B745,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E107: &[RomEntry] = &[RomEntry {
    name: "17.6u",
    size: 0x8000,
    crc32: 0xB7A6890C,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static R29: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E103 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E104 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E105 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E106 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x8000, fill_byte: 0x00, entries: E102 },
    RomRegionDesc { name: "samples", total_size: 0x8000, fill_byte: 0x00, entries: E107 },
];
static RL29: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x20000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x8000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "samples", logical_size: 0x8000, fill_byte: 0x00, ops: O3 },
];
static SET_SHINOBLB: RomSetDesc = RomSetDesc {
    shortname: "shinoblb",
    parent: Some("shinobi"),
    bios: None,
    description: "Shinobi (Beta bootleg)",
    year: "1987",
    manufacturer: "bootleg (Beta)",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R29,
};
static LAY_SHINOBLB: SetRomLayout = SetRomLayout { shortname: "shinoblb", regions: RL29 };
static E108: &[RomEntry] = &[
    RomEntry {
        name: "epr-12251.43",
        size: 0x8000,
        crc32: 0x1AF3CD0B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12249.26",
        size: 0x8000,
        crc32: 0x743D467D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12252.42",
        size: 0x8000,
        crc32: 0x7AE309D6,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12250.25",
        size: 0x8000,
        crc32: 0x52C40F19,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static O19: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x10001, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E109: &[RomEntry] = &[
    RomEntry {
        name: "12224-95.b9",
        size: 0x8000,
        crc32: 0xEAC17BA1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12225-94.b10",
        size: 0x8000,
        crc32: 0x2310FC98,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12226-93.b11",
        size: 0x8000,
        crc32: 0x210E6999,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E110: &[RomEntry] = &[
    RomEntry {
        name: "12232-10.b1",
        size: 0x10000,
        crc32: 0x0ADEC62B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12236-11.b5",
        size: 0x10000,
        crc32: 0x286B9AF8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12233-17.b2",
        size: 0x10000,
        crc32: 0x3E45969C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12237-18.b6",
        size: 0x10000,
        crc32: 0xE5058E96,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12234-23.b3",
        size: 0x10000,
        crc32: 0x8C8D54EF,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12238-24.b7",
        size: 0x10000,
        crc32: 0x7ADA3304,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12235-29.b4",
        size: 0x10000,
        crc32: 0xFA45D511,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12239-30.b8",
        size: 0x10000,
        crc32: 0x91F70C8B,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E111: &[RomEntry] = &[RomEntry {
    name: "epr-12227.12",
    size: 0x8000,
    crc32: 0x5B12409D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E112: &[RomEntry] = &[
    RomEntry {
        name: "epr-12228.1",
        size: 0x8000,
        crc32: 0x6B2E6AEF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12229.2",
        size: 0x8000,
        crc32: 0xB7AA015C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12230.4",
        size: 0x8000,
        crc32: 0xD0F61FD4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12231.5",
        size: 0x8000,
        crc32: 0x780BDC57,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E113: &[RomEntry] = &[RomEntry {
    name: "317-5021.key",
    size: 0x2000,
    crc32: 0x8E40B2AB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R30: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E108 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E109 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E110 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E111 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x20000, fill_byte: 0x00, entries: E112 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E113 },
];
static RL30: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O19 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x20000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x20000, fill_byte: 0x00, ops: O5 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_SJRYUKO1: RomSetDesc = RomSetDesc {
    shortname: "sjryuko1",
    parent: Some("sjryuko"),
    bios: None,
    description: "Sukeban Jansi Ryuko (set 1, System 16A, FD1089B 317-5021)",
    year: "1987",
    manufacturer: "White Board",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R30,
};
static LAY_SJRYUKO1: SetRomLayout = SetRomLayout { shortname: "sjryuko1", regions: RL30 };
static E114: &[RomEntry] = &[
    RomEntry {
        name: "epr-12201.rom",
        size: 0x8000,
        crc32: 0x338E9B51,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12200.rom",
        size: 0x8000,
        crc32: 0xFB058779,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static O20: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E115: &[RomEntry] = &[RomEntry {
    name: "317-0093.key",
    size: 0x2000,
    crc32: 0xE0064442,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E116: &[RomEntry] = &[
    RomEntry {
        name: "epr-12202.rom",
        size: 0x10000,
        crc32: 0x2F7DA741,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12203.rom",
        size: 0x10000,
        crc32: 0xA6E58EC5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12204.rom",
        size: 0x10000,
        crc32: 0x0AE98E23,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E117: &[RomEntry] = &[
    RomEntry {
        name: "epr-12169.b1",
        size: 0x8000,
        crc32: 0xDACC6165,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12170.b5",
        size: 0x8000,
        crc32: 0x87354E42,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static O21: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E118: &[RomEntry] = &[RomEntry {
    name: "epr-12205.rom",
    size: 0x8000,
    crc32: 0x6695DC99,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R31: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: E114 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E115 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E116 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E117 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E118 },
];
static RL31: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0xFF, ops: O20 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O21 },
    RegionLayout { name: "soundcpu", logical_size: 0x40000, fill_byte: 0x00, ops: O3 },
];
static SET_TETRIS: RomSetDesc = RomSetDesc {
    shortname: "tetris",
    parent: None,
    bios: None,
    description: "Tetris (set 4, Japan, System 16A) (FD1094 317-0093)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R31,
};
static LAY_TETRIS: SetRomLayout = SetRomLayout { shortname: "tetris", regions: RL31 };
static E119: &[RomEntry] = &[
    RomEntry {
        name: "epr-12201a.43",
        size: 0x8000,
        crc32: 0x9250E5CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12200a.26",
        size: 0x8000,
        crc32: 0x85D4B0FF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E120: &[RomEntry] = &[RomEntry {
    name: "317-0093a.key",
    size: 0x2000,
    crc32: 0x7CA4A8EE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R32: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: E119 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E120 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E116 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E117 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E118 },
];
static RL32: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0xFF, ops: O20 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O21 },
    RegionLayout { name: "soundcpu", logical_size: 0x40000, fill_byte: 0x00, ops: O3 },
];
static SET_TETRIS3: RomSetDesc = RomSetDesc {
    shortname: "tetris3",
    parent: Some("tetris"),
    bios: None,
    description: "Tetris (set 3, Japan, System 16A) (FD1094 317-0093a)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R32,
};
static LAY_TETRIS3: SetRomLayout = SetRomLayout { shortname: "tetris3", regions: RL32 };
static E121: &[RomEntry] = &[
    RomEntry {
        name: "epr-10540a.43",
        size: 0x8000,
        crc32: 0x76848B0B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10537a.26",
        size: 0x8000,
        crc32: 0x4DDC434A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10541.42",
        size: 0x8000,
        crc32: 0xCC6D945E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10538.25",
        size: 0x8000,
        crc32: 0x68379473,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10542.41",
        size: 0x8000,
        crc32: 0x10217DFA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10539.24",
        size: 0x8000,
        crc32: 0x10943B2E,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E122: &[RomEntry] = &[
    RomEntry {
        name: "epr-10543.95",
        size: 0x8000,
        crc32: 0x07DCCC37,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10544.94",
        size: 0x8000,
        crc32: 0x84FB9A3A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10545.93",
        size: 0x8000,
        crc32: 0xC8694BC0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E123: &[RomEntry] = &[
    RomEntry {
        name: "epr-10548.10",
        size: 0x8000,
        crc32: 0xAA150735,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10552.11",
        size: 0x8000,
        crc32: 0x6FCBB9F7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10549.17",
        size: 0x8000,
        crc32: 0x2F59F067,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10553.18",
        size: 0x8000,
        crc32: 0x8A220A9F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10550.23",
        size: 0x8000,
        crc32: 0xF05069FF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10554.24",
        size: 0x8000,
        crc32: 0xDC64F809,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10551.29",
        size: 0x8000,
        crc32: 0x435D811F,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10555.30",
        size: 0x8000,
        crc32: 0x2143C471,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static E124: &[RomEntry] = &[RomEntry {
    name: "epr-10546.12",
    size: 0x8000,
    crc32: 0x1EBEE5CC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E125: &[RomEntry] = &[RomEntry {
    name: "epr-10547.1",
    size: 0x8000,
    crc32: 0xD24FFC4B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E126: &[RomEntry] = &[RomEntry {
    name: "317-0024.key",
    size: 0x2000,
    crc32: 0xDCD41D24,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R33: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E121 },
    RomRegionDesc { name: "gfx1", total_size: 0x18000, fill_byte: 0x00, entries: E122 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E123 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E124 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x8000, fill_byte: 0x00, entries: E125 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E126 },
];
static RL33: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "gfx1", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x40000, fill_byte: 0x00, ops: O2 },
    RegionLayout { name: "soundcpu", logical_size: 0x20000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x8000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_TIMESCAN1: RomSetDesc = RomSetDesc {
    shortname: "timescan1",
    parent: Some("timescan"),
    bios: None,
    description: "Time Scanner (set 1, System 16A, FD1089B 317-0024)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R33,
};
static LAY_TIMESCAN1: SetRomLayout = SetRomLayout { shortname: "timescan1", regions: RL33 };
static E127: &[RomEntry] = &[
    RomEntry {
        name: "epr-12084.43",
        size: 0x10000,
        crc32: 0xB6DEB654,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12082.26",
        size: 0x10000,
        crc32: 0x38DC5B15,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12085.42",
        size: 0x10000,
        crc32: 0x0962098B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12083.25",
        size: 0x10000,
        crc32: 0x3D631A8E,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E128: &[RomEntry] = &[RomEntry {
    name: "317-0084.key",
    size: 0x2000,
    crc32: 0x2C58DAFA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E129: &[RomEntry] = &[
    RomEntry {
        name: "epr-12086.95",
        size: 0x10000,
        crc32: 0x45B949DF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12087.94",
        size: 0x10000,
        crc32: 0x6F0396B7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12088.83",
        size: 0x10000,
        crc32: 0xBA8C0749,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E130: &[RomEntry] = &[
    RomEntry {
        name: "epr-12090.10",
        size: 0x10000,
        crc32: 0xAEEECFCA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12094.11",
        size: 0x10000,
        crc32: 0x615E4927,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12091.17",
        size: 0x10000,
        crc32: 0x8409A243,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12095.18",
        size: 0x10000,
        crc32: 0xE774EC2C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12092.23",
        size: 0x10000,
        crc32: 0x5C2F0D90,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12096.24",
        size: 0x10000,
        crc32: 0x0CD59D6E,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12093.29",
        size: 0x10000,
        crc32: 0x4891E7BB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12097.30",
        size: 0x10000,
        crc32: 0xE645902C,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E131: &[RomEntry] = &[RomEntry {
    name: "epr-12089.12",
    size: 0x8000,
    crc32: 0x8321EB0B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R34: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E127 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E128 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E129 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E130 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E131 },
];
static RL34: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_WB31: RomSetDesc = RomSetDesc {
    shortname: "wb31",
    parent: Some("wb3"),
    bios: None,
    description: "Wonder Boy III - Monster Lair (set 1, Japan, System 16A) (FD1094 317-0084)",
    year: "1988",
    manufacturer: "Sega / Westone",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R34,
};
static LAY_WB31: SetRomLayout = SetRomLayout { shortname: "wb31", regions: RL34 };
static E132: &[RomEntry] = &[
    RomEntry {
        name: "epr-12120.43",
        size: 0x10000,
        crc32: 0xCBD8C99B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12118.26",
        size: 0x10000,
        crc32: 0xE9A3280C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12121.42",
        size: 0x10000,
        crc32: 0x5E44C0A9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12119.25",
        size: 0x10000,
        crc32: 0x01ED3EF9,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E133: &[RomEntry] = &[RomEntry {
    name: "317-0086.key",
    size: 0x2000,
    crc32: 0x5B8E7076,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static R35: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E132 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E129 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E130 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E131 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E133 },
];
static RL35: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_WB35: RomSetDesc = RomSetDesc {
    shortname: "wb35",
    parent: Some("wb3"),
    bios: None,
    description: "Wonder Boy III - Monster Lair (set 5, Japan, System 16A) (FD1089A 317-0086)",
    year: "1988",
    manufacturer: "Sega / Westone",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R35,
};
static LAY_WB35: SetRomLayout = SetRomLayout { shortname: "wb35", regions: RL35 };
static E134: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr12084.bin",
        size: 0x10000,
        crc32: 0x0CFE1B00,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr12082.bin",
        size: 0x10000,
        crc32: 0x9E324162,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12085.bin",
        size: 0x10000,
        crc32: 0x0962098B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12083.bin",
        size: 0x10000,
        crc32: 0x3D631A8E,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E135: &[RomEntry] = &[
    RomEntry {
        name: "epr-12086.bin",
        size: 0x10000,
        crc32: 0x45B949DF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12087.bin",
        size: 0x10000,
        crc32: 0x6F0396B7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12088.bin",
        size: 0x10000,
        crc32: 0xBA8C0749,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E136: &[RomEntry] = &[
    RomEntry {
        name: "epr-12090.b1",
        size: 0x10000,
        crc32: 0xAEEECFCA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12094.b5",
        size: 0x10000,
        crc32: 0x615E4927,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12091.b2",
        size: 0x10000,
        crc32: 0x8409A243,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12095.b6",
        size: 0x10000,
        crc32: 0xE774EC2C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12092.b3",
        size: 0x10000,
        crc32: 0x5C2F0D90,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12096.b7",
        size: 0x10000,
        crc32: 0x0CD59D6E,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12093.b4",
        size: 0x10000,
        crc32: 0x4891E7BB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12097.b8",
        size: 0x10000,
        crc32: 0xE645902C,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E137: &[RomEntry] = &[RomEntry {
    name: "epr-12089.bin",
    size: 0x8000,
    crc32: 0x8321EB0B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R36: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E134 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E135 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E136 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E137 },
];
static RL36: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_WB31D: RomSetDesc = RomSetDesc {
    shortname: "wb31d",
    parent: Some("wb3"),
    bios: None,
    description: "Wonder Boy III - Monster Lair (set 1, Japan, System 16A) (bootleg of FD1094 317-0084 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R36,
};
static LAY_WB31D: SetRomLayout = SetRomLayout { shortname: "wb31d", regions: RL36 };
static E138: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12120.43",
        size: 0x10000,
        crc32: 0x47E62031,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12118.26",
        size: 0x10000,
        crc32: 0xD2F74BE8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12121.42",
        size: 0x10000,
        crc32: 0x0962098B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12119.25",
        size: 0x10000,
        crc32: 0x3D631A8E,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static R37: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E138 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E129 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E130 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E131 },
];
static RL37: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_WB35D: RomSetDesc = RomSetDesc {
    shortname: "wb35d",
    parent: Some("wb3"),
    bios: None,
    description: "Wonder Boy III - Monster Lair (set 5, Japan, System 16A) (bootleg of FD1089A 317-0086 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R37,
};
static LAY_WB35D: SetRomLayout = SetRomLayout { shortname: "wb35d", regions: RL37 };
static E139: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-11262.42",
        size: 0x10000,
        crc32: 0x9A54A498,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11260.27",
        size: 0x10000,
        crc32: 0x8F571C5F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11263.43",
        size: 0x10000,
        crc32: 0xA2A620BD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11261.25",
        size: 0x10000,
        crc32: 0xA3CEDA52,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static R38: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E139 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E92 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E93 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E94 },
    RomRegionDesc { name: "upd7751", total_size: 0x400, fill_byte: 0x00, entries: E4 },
    RomRegionDesc { name: "upd7751data", total_size: 0x8000, fill_byte: 0x00, entries: E95 },
];
static RL38: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O9 },
    RegionLayout { name: "soundcpu", logical_size: 0x20000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "upd7751", logical_size: 0x1000, fill_byte: 0x00, ops: O4 },
    RegionLayout { name: "upd7751data", logical_size: 0x8000, fill_byte: 0x00, ops: O3 },
];
static SET_SHINOBI1D: RomSetDesc = RomSetDesc {
    shortname: "shinobi1d",
    parent: Some("shinobi"),
    bios: None,
    description: "Shinobi (set 1, System 16A) (bootleg of FD1094 317-0050 set)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R38,
};
static LAY_SHINOBI1D: SetRomLayout = SetRomLayout { shortname: "shinobi1d", regions: RL38 };
static E140: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12201.rom",
        size: 0x8000,
        crc32: 0x0B694740,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12200.rom",
        size: 0x8000,
        crc32: 0x343C0670,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R39: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: E140 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E116 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E117 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E118 },
];
static RL39: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0xFF, ops: O20 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O21 },
    RegionLayout { name: "soundcpu", logical_size: 0x40000, fill_byte: 0x00, ops: O3 },
];
static SET_TETRISD: RomSetDesc = RomSetDesc {
    shortname: "tetrisd",
    parent: Some("tetris"),
    bios: None,
    description: "Tetris (set 4, Japan, System 16A) (bootleg of FD1094 317-0093 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R39,
};
static LAY_TETRISD: SetRomLayout = SetRomLayout { shortname: "tetrisd", regions: RL39 };
static E141: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12201a.43",
        size: 0x8000,
        crc32: 0x1D88BD84,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12200a.26",
        size: 0x8000,
        crc32: 0x1BA35F78,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R40: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: E141 },
    RomRegionDesc { name: "gfx1", total_size: 0x30000, fill_byte: 0x00, entries: E116 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E117 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E118 },
];
static RL40: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0xFF, ops: O20 },
    RegionLayout { name: "gfx1", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O21 },
    RegionLayout { name: "soundcpu", logical_size: 0x40000, fill_byte: 0x00, ops: O3 },
];
static SET_TETRIS3D: RomSetDesc = RomSetDesc {
    shortname: "tetris3d",
    parent: Some("tetris"),
    bios: None,
    description: "Tetris (set 3, Japan, System 16A) (bootleg of FD1094 317-0093a set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16a",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R40,
};
static LAY_TETRIS3D: SetRomLayout = SetRomLayout { shortname: "tetris3d", regions: RL40 };
static E142: &[RomEntry] = &[
    RomEntry {
        name: "epr-11491.a4",
        size: 0x10000,
        crc32: 0xF3C19C36,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11489.a1",
        size: 0x10000,
        crc32: 0xBBE623C5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11492.a5",
        size: 0x10000,
        crc32: 0xD8BD3139,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11490.a2",
        size: 0x10000,
        crc32: 0x38CB3A41,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E143: &[RomEntry] = &[RomEntry {
    name: "317-0059.key",
    size: 0x2000,
    crc32: 0x4512E2FA,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static E144: &[RomEntry] = &[
    RomEntry {
        name: "epr-11493.b9",
        size: 0x10000,
        crc32: 0x654485D9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11494.b10",
        size: 0x10000,
        crc32: 0xB67971AB,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11495.b11",
        size: 0x10000,
        crc32: 0xB687AB61,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E145: &[RomEntry] = &[
    RomEntry {
        name: "epr-11501.b1",
        size: 0x10000,
        crc32: 0x09179EAD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11505.b5",
        size: 0x10000,
        crc32: 0xB67F1ECF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11502.b2",
        size: 0x10000,
        crc32: 0x7464BAE4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11506.b6",
        size: 0x10000,
        crc32: 0xB0104DEF,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11503.b3",
        size: 0x10000,
        crc32: 0x344C0692,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11507.b7",
        size: 0x10000,
        crc32: 0xA2AF710A,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11504.b4",
        size: 0x10000,
        crc32: 0x42B4A5F8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11508.b8",
        size: 0x10000,
        crc32: 0x5CBB833C,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static O22: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x60001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0x60000, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E146: &[RomEntry] = &[
    RomEntry {
        name: "epr-11496.a7",
        size: 0x8000,
        crc32: 0x82CB40A9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11497.a8",
        size: 0x8000,
        crc32: 0xB04F62CC,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11498.a9",
        size: 0x8000,
        crc32: 0x97BAF52B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11499.a10",
        size: 0x8000,
        crc32: 0xEA332866,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11500.a11",
        size: 0x8000,
        crc32: 0x2DDF1C31,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static O23: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x30000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x40000, len: 0x8000, mode: ChunkMode::Linear },
];
static R41: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E142 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E143 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E144 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E145 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E146 },
];
static RL41: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
];
static SET_ACEATTAC: RomSetDesc = RomSetDesc {
    shortname: "aceattac",
    parent: None,
    bios: None,
    description: "Ace Attacker (FD1094 317-0059)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R41,
};
static LAY_ACEATTAC: SetRomLayout = SetRomLayout { shortname: "aceattac", regions: RL41 };
static E147: &[RomEntry] = &[
    RomEntry {
        name: "epr-11083.a4",
        size: 0x8000,
        crc32: 0xCB2AD9B3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11080.a1",
        size: 0x8000,
        crc32: 0xFE7378D9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11084.a5",
        size: 0x8000,
        crc32: 0x2E1EC7B1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11081.a2",
        size: 0x8000,
        crc32: 0x1308EE63,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11085.a6",
        size: 0x8000,
        crc32: 0xCFF78F39,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11082.a3",
        size: 0x8000,
        crc32: 0x9CDC2A14,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E148: &[RomEntry] = &[
    RomEntry {
        name: "epr-10702.b9",
        size: 0x10000,
        crc32: 0x393BC813,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10703.b10",
        size: 0x10000,
        crc32: 0x6B6DD9F5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10704.b11",
        size: 0x10000,
        crc32: 0x911E7EBC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E149: &[RomEntry] = &[
    RomEntry {
        name: "epr-10709.b1",
        size: 0x10000,
        crc32: 0xADDF0A90,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10713.b5",
        size: 0x10000,
        crc32: 0xECECDE3A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10710.b2",
        size: 0x10000,
        crc32: 0x992369EB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10714.b6",
        size: 0x10000,
        crc32: 0x91BF42FB,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10711.b3",
        size: 0x10000,
        crc32: 0x29166EF6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10715.b7",
        size: 0x10000,
        crc32: 0xA7C57384,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10712.b4",
        size: 0x10000,
        crc32: 0x876AD019,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10716.b8",
        size: 0x10000,
        crc32: 0x40BA1D48,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E150: &[RomEntry] = &[
    RomEntry {
        name: "epr-10723.a7",
        size: 0x8000,
        crc32: 0x99953526,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10724.a8",
        size: 0x8000,
        crc32: 0xF971A817,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10725.a9",
        size: 0x8000,
        crc32: 0x6A50E08F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10726.a10",
        size: 0x8000,
        crc32: 0xD50B7736,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static O24: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x30000, len: 0x8000, mode: ChunkMode::Linear },
];
static R42: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E147 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E148 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E149 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: E150 },
];
static RL42: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O24 },
];
static SET_ALIENSYN: RomSetDesc = RomSetDesc {
    shortname: "aliensyn",
    parent: None,
    bios: None,
    description: "Alien Syndrome (set 4, System 16B, unprotected)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R42,
};
static LAY_ALIENSYN: SetRomLayout = SetRomLayout { shortname: "aliensyn", regions: RL42 };
static E151: &[RomEntry] = &[
    RomEntry {
        name: "epr-11086.a7",
        size: 0x8000,
        crc32: 0xC7FDDC28,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10724.a8",
        size: 0x8000,
        crc32: 0xF971A817,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10725.a9",
        size: 0x8000,
        crc32: 0x6A50E08F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10726.a10",
        size: 0x8000,
        crc32: 0xD50B7736,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E152: &[RomEntry] = &[RomEntry {
    name: "317-00xx.key",
    size: 0x2000,
    crc32: 0x76B370CD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R43: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E147 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E148 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E149 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: E151 },
    RomRegionDesc { name: "soundcpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E152 },
];
static RL43: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O24 },
    RegionLayout { name: "soundcpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_ALIENSYN7: RomSetDesc = RomSetDesc {
    shortname: "aliensyn7",
    parent: Some("aliensyn"),
    bios: None,
    description: "Alien Syndrome (set 7, System 16B, MC-8123B 317-00xx)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R43,
};
static LAY_ALIENSYN7: SetRomLayout = SetRomLayout { shortname: "aliensyn7", regions: RL43 };
static E153: &[RomEntry] = &[
    RomEntry {
        name: "epr-10816.a4",
        size: 0x8000,
        crc32: 0x17BF5304,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10814.a1",
        size: 0x8000,
        crc32: 0x4CD134DF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10817.a5",
        size: 0x8000,
        crc32: 0xC8B791B0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10815.a2",
        size: 0x8000,
        crc32: 0xBDCF4A30,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10822a.a6",
        size: 0x8000,
        crc32: 0x1D0790AA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10819a.a3",
        size: 0x8000,
        crc32: 0x1E7586B7,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R44: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E153 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E148 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E149 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: E150 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E41 },
];
static RL44: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O24 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_ALIENSYN3: RomSetDesc = RomSetDesc {
    shortname: "aliensyn3",
    parent: Some("aliensyn"),
    bios: None,
    description: "Alien Syndrome (set 3, System 16B, FD1089A 317-0033)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R44,
};
static LAY_ALIENSYN3: SetRomLayout = SetRomLayout { shortname: "aliensyn3", regions: RL44 };
static E154: &[RomEntry] = &[
    RomEntry {
        name: "epr-10720a.a4",
        size: 0x8000,
        crc32: 0x1B920893,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10717a.a1",
        size: 0x8000,
        crc32: 0x972AE358,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10721a.a5",
        size: 0x8000,
        crc32: 0xF4D2D1C3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10718a.a2",
        size: 0x8000,
        crc32: 0xC79BF61B,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10722a.a6",
        size: 0x8000,
        crc32: 0x1D0790AA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10719a.a3",
        size: 0x8000,
        crc32: 0x1E7586B7,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R45: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E154 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E148 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E149 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: E150 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E41 },
];
static RL45: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O24 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_ALIENSYNJ: RomSetDesc = RomSetDesc {
    shortname: "aliensynj",
    parent: Some("aliensyn"),
    bios: None,
    description: "Alien Syndrome (set 6, Japan, new, System 16B, FD1089A 317-0033)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R45,
};
static LAY_ALIENSYNJ: SetRomLayout = SetRomLayout { shortname: "aliensynj", regions: RL45 };
static E155: &[RomEntry] = &[
    RomEntry {
        name: "epr10269.bin",
        size: 0x8000,
        crc32: 0x688B4FF7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10272.bin",
        size: 0x8000,
        crc32: 0xBC3B75B6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10270.bin",
        size: 0x8000,
        crc32: 0x53FAB467,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10273.bin",
        size: 0x8000,
        crc32: 0x0CA74019,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10271.bin",
        size: 0x8000,
        crc32: 0xD0D73AF5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10274.bin",
        size: 0x8000,
        crc32: 0xD2601561,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E156: &[RomEntry] = &[
    RomEntry {
        name: "epr10048.bin",
        size: 0x10000,
        crc32: 0x643CA883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10049.bin",
        size: 0x10000,
        crc32: 0xF8B5058B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10050.bin",
        size: 0x10000,
        crc32: 0x0FFB48DD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E157: &[RomEntry] = &[
    RomEntry {
        name: "epr10044.bin",
        size: 0x8000,
        crc32: 0x71D0DB1F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10040.bin",
        size: 0x8000,
        crc32: 0x5A9F81F9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10045.bin",
        size: 0x8000,
        crc32: 0x39354223,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10041.bin",
        size: 0x8000,
        crc32: 0x8DA050CF,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10046.bin",
        size: 0x8000,
        crc32: 0xB49B3136,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10042.bin",
        size: 0x8000,
        crc32: 0xDD706D18,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10047.bin",
        size: 0x8000,
        crc32: 0x84A49518,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10043.bin",
        size: 0x8000,
        crc32: 0x645CCFB9,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static O25: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x20001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x40000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x40001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x60000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x38000, dst_off: 0x60001, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E158: &[RomEntry] = &[RomEntry {
    name: "epr10039.bin",
    size: 0x8000,
    crc32: 0xB04757B0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R46: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E155 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E156 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E157 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E158 },
];
static RL46: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O25 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O3 },
];
static SET_AFIGHTERE: RomSetDesc = RomSetDesc {
    shortname: "afightere",
    parent: Some("afighter"),
    bios: None,
    description: "Action Fighter (System 16B, unprotected, analog controls)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R46,
};
static LAY_AFIGHTERE: SetRomLayout = SetRomLayout { shortname: "afightere", regions: RL46 };
static E159: &[RomEntry] = &[
    RomEntry {
        name: "epr10033.bin",
        size: 0x8000,
        crc32: 0x1B836A91,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10036.bin",
        size: 0x8000,
        crc32: 0xD0589391,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10034.bin",
        size: 0x8000,
        crc32: 0x423E983E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10037.bin",
        size: 0x8000,
        crc32: 0x3A312B9E,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10035.bin",
        size: 0x8000,
        crc32: 0x68177755,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10038.bin",
        size: 0x8000,
        crc32: 0x22C2B533,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R47: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E159 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E156 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E157 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E158 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E53 },
];
static RL47: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O25 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_AFIGHTERF: RomSetDesc = RomSetDesc {
    shortname: "afighterf",
    parent: Some("afighter"),
    bios: None,
    description: "Action Fighter (System 16B, FD1089B 317-unknown, analog controls)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R47,
};
static LAY_AFIGHTERF: SetRomLayout = SetRomLayout { shortname: "afighterf", regions: RL47 };
static E160: &[RomEntry] = &[
    RomEntry {
        name: "epr10160.bin",
        size: 0x8000,
        crc32: 0x86F020DA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10163.bin",
        size: 0x8000,
        crc32: 0x6D62ECCD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10161.bin",
        size: 0x8000,
        crc32: 0x423E983E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10164.bin",
        size: 0x8000,
        crc32: 0x3A312B9E,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10162.bin",
        size: 0x8000,
        crc32: 0xA20ACFD5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10165.bin",
        size: 0x8000,
        crc32: 0xCC68A82D,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R48: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E160 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E156 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E157 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E158 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E53 },
];
static RL48: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O25 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_AFIGHTERG: RomSetDesc = RomSetDesc {
    shortname: "afighterg",
    parent: Some("afighter"),
    bios: None,
    description: "Action Fighter (System 16B, FD1089B 317-unknown)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R48,
};
static LAY_AFIGHTERG: SetRomLayout = SetRomLayout { shortname: "afighterg", regions: RL48 };
static E161: &[RomEntry] = &[
    RomEntry {
        name: "epr10354.bin",
        size: 0x8000,
        crc32: 0x6DAD6DD1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10357.bin",
        size: 0x8000,
        crc32: 0x69777A15,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10355.bin",
        size: 0x8000,
        crc32: 0xAC865097,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10358.bin",
        size: 0x8000,
        crc32: 0x8F9DA9A0,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10356.bin",
        size: 0x8000,
        crc32: 0xDA7F05F2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr10359.bin",
        size: 0x8000,
        crc32: 0x1DC12296,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R49: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E161 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E156 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E157 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E158 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E53 },
];
static RL49: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O25 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_AFIGHTERH: RomSetDesc = RomSetDesc {
    shortname: "afighterh",
    parent: Some("afighter"),
    bios: None,
    description: "Action Fighter (System 16B, FD1089A 317-0018)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R49,
};
static LAY_AFIGHTERH: SetRomLayout = SetRomLayout { shortname: "afighterh", regions: RL49 };
static E162: &[RomEntry] = &[
    RomEntry {
        name: "epr-11907.a7",
        size: 0x20000,
        crc32: 0x29E0C3AD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11906.a5",
        size: 0x20000,
        crc32: 0x4C9E9CD8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static O26: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E163: &[RomEntry] = &[
    RomEntry {
        name: "opr-11674.a14",
        size: 0x20000,
        crc32: 0xA57A66D5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11675.a15",
        size: 0x20000,
        crc32: 0x2EF2F144,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11676.a16",
        size: 0x20000,
        crc32: 0x0C04ACAC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static O27: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Linear },
];
static E164: &[RomEntry] = &[
    RomEntry {
        name: "epr-11677.b1",
        size: 0x20000,
        crc32: 0xA01425CD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11681.b5",
        size: 0x20000,
        crc32: 0xD9E03363,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11678.b2",
        size: 0x20000,
        crc32: 0x17A9FC53,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11682.b6",
        size: 0x20000,
        crc32: 0xE3F77C5E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11679.b3",
        size: 0x20000,
        crc32: 0x14DCC245,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11683.b7",
        size: 0x20000,
        crc32: 0xF9A60F06,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11680.b4",
        size: 0x20000,
        crc32: 0xF43DCDEC,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11684.b8",
        size: 0x20000,
        crc32: 0xB20C0EDB,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static O28: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xC0000, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E165: &[RomEntry] = &[
    RomEntry {
        name: "epr-11671.a10",
        size: 0x8000,
        crc32: 0x2B71343B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11672.a11",
        size: 0x20000,
        crc32: 0xBBD7F460,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11673.a12",
        size: 0x20000,
        crc32: 0x400C4A36,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static O29: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x30000, len: 0x20000, mode: ChunkMode::Linear },
];
static E166: &[RomEntry] = &[RomEntry {
    name: "317-0078.c2",
    size: 0x1000,
    crc32: 0x8101925F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E167: &[RomEntry] = &[RomEntry {
    name: "315-5298.b9",
    size: 0xEB,
    crc32: 0x39B47212,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static O30: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0xEB, mode: ChunkMode::Linear }];
static R50: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E162 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E163 },
    RomRegionDesc { name: "sprites", total_size: 0x100000, fill_byte: 0x00, entries: E164 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E165 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E166 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL50: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O28 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ALTBEAST: RomSetDesc = RomSetDesc {
    shortname: "altbeast",
    parent: None,
    bios: None,
    description: "Altered Beast (set 8) (8751 317-0078)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R50,
};
static LAY_ALTBEAST: SetRomLayout = SetRomLayout { shortname: "altbeast", regions: RL50 };
static E168: &[RomEntry] = &[
    RomEntry {
        name: "epr-11885.a7",
        size: 0x20000,
        crc32: 0x5BB715AA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11884.a5",
        size: 0x20000,
        crc32: 0xE1707090,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E169: &[RomEntry] = &[
    RomEntry {
        name: "epr-11722.a14",
        size: 0x10000,
        crc32: 0xADAA8DB5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11736.b14",
        size: 0x10000,
        crc32: 0xE9AD5E89,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11723.a15",
        size: 0x10000,
        crc32: 0x131A3F9A,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11737.b15",
        size: 0x10000,
        crc32: 0x2E420023,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11724.a16",
        size: 0x10000,
        crc32: 0x6F2ED50A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11738.b16",
        size: 0x10000,
        crc32: 0xDE3D6D02,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static O31: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x60000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x80000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0xA0000, len: 0x10000, mode: ChunkMode::Linear },
];
static E170: &[RomEntry] = &[
    RomEntry {
        name: "epr-11725.b1",
        size: 0x10000,
        crc32: 0xF8B3684E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11729.b5",
        size: 0x10000,
        crc32: 0xAE3C2793,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11726.b2",
        size: 0x10000,
        crc32: 0x3CCE5419,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11730.b6",
        size: 0x10000,
        crc32: 0x3AF62B55,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11727.b3",
        size: 0x10000,
        crc32: 0xB0390078,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11731.b7",
        size: 0x10000,
        crc32: 0x2A87744A,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11728.b4",
        size: 0x10000,
        crc32: 0xF3A43FD8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11732.b8",
        size: 0x10000,
        crc32: 0x2FB3E355,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11717.a1",
        size: 0x10000,
        crc32: 0x676BE0CB,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11733.b10",
        size: 0x10000,
        crc32: 0x802CAC94,
        offset: 0x90000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11718.a2",
        size: 0x10000,
        crc32: 0x882864C2,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11734.b11",
        size: 0x10000,
        crc32: 0x76C704D2,
        offset: 0xB0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11719.a3",
        size: 0x10000,
        crc32: 0x339987F7,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11735.b12",
        size: 0x10000,
        crc32: 0x4FE406AA,
        offset: 0xD0000,
        flags: RomFlags::NONE,
    },
];
static O32: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x80001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x80000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0xC0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0xC0000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x100001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x90000, dst_off: 0x100000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x140001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xB0000, dst_off: 0x140000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x180001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xD0000, dst_off: 0x180000, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E171: &[RomEntry] = &[RomEntry {
    name: "317-0077.c2",
    size: 0x1000,
    crc32: 0xEEF80D68,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R51: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E168 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E169 },
    RomRegionDesc { name: "sprites", total_size: 0xE0000, fill_byte: 0x00, entries: E170 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E165 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E171 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL51: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ALTBEASTJ: RomSetDesc = RomSetDesc {
    shortname: "altbeastj",
    parent: Some("altbeast"),
    bios: None,
    description: "Juuouki (set 7, Japan) (8751 317-0077)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R51,
};
static LAY_ALTBEASTJ: SetRomLayout = SetRomLayout { shortname: "altbeastj", regions: RL51 };
static E172: &[RomEntry] = &[
    RomEntry {
        name: "epr-11883.a7",
        size: 0x20000,
        crc32: 0xC5B3E8F7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11882.a5",
        size: 0x20000,
        crc32: 0x9C01170B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E173: &[RomEntry] = &[RomEntry {
    name: "317-0076.c2",
    size: 0x1000,
    crc32: 0x32C91F89,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R52: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E172 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E169 },
    RomRegionDesc { name: "sprites", total_size: 0xE0000, fill_byte: 0x00, entries: E170 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E165 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E173 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL52: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ALTBEAST6: RomSetDesc = RomSetDesc {
    shortname: "altbeast6",
    parent: Some("altbeast"),
    bios: None,
    description: "Altered Beast (set 6) (8751 317-0076)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R52,
};
static LAY_ALTBEAST6: SetRomLayout = SetRomLayout { shortname: "altbeast6", regions: RL52 };
static E174: &[RomEntry] = &[
    RomEntry {
        name: "epr-11742.a7",
        size: 0x20000,
        crc32: 0x61839534,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11741.a5",
        size: 0x20000,
        crc32: 0x9B2159CB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E175: &[RomEntry] = &[RomEntry {
    name: "317-0069.key",
    size: 0x2000,
    crc32: 0x959E256A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R53: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E174 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E175 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E169 },
    RomRegionDesc { name: "sprites", total_size: 0xE0000, fill_byte: 0x00, entries: E170 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E165 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL53: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ALTBEAST5: RomSetDesc = RomSetDesc {
    shortname: "altbeast5",
    parent: Some("altbeast"),
    bios: None,
    description: "Altered Beast (set 5) (FD1094 317-0069)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R53,
};
static LAY_ALTBEAST5: SetRomLayout = SetRomLayout { shortname: "altbeast5", regions: RL53 };
static E176: &[RomEntry] = &[
    RomEntry {
        name: "epr-11740.a7",
        size: 0x20000,
        crc32: 0xCE227542,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11739.a5",
        size: 0x20000,
        crc32: 0xE466EB65,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E177: &[RomEntry] = &[
    RomEntry {
        name: "epr-11686.a10",
        size: 0x8000,
        crc32: 0x828A45B3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11672.a11",
        size: 0x20000,
        crc32: 0xBBD7F460,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11673.a12",
        size: 0x20000,
        crc32: 0x400C4A36,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E178: &[RomEntry] = &[RomEntry {
    name: "317-0066.key",
    size: 0x2000,
    crc32: 0xED85A054,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R54: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E176 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E169 },
    RomRegionDesc { name: "sprites", total_size: 0xE0000, fill_byte: 0x00, entries: E170 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E177 },
    RomRegionDesc { name: "soundcpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E178 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL54: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "soundcpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ALTBEAST4: RomSetDesc = RomSetDesc {
    shortname: "altbeast4",
    parent: Some("altbeast"),
    bios: None,
    description: "Altered Beast (set 4) (MC-8123B 317-0066)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R54,
};
static LAY_ALTBEAST4: SetRomLayout = SetRomLayout { shortname: "altbeast4", regions: RL54 };
static E179: &[RomEntry] = &[
    RomEntry {
        name: "epr-11721.a7",
        size: 0x20000,
        crc32: 0x1C5D11DE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11720.a5",
        size: 0x20000,
        crc32: 0x735350CF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E180: &[RomEntry] = &[RomEntry {
    name: "317-0068.key",
    size: 0x2000,
    crc32: 0xC1ED4310,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R55: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E179 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E180 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E169 },
    RomRegionDesc { name: "sprites", total_size: 0xE0000, fill_byte: 0x00, entries: E170 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E165 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL55: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ALTBEASTJ3: RomSetDesc = RomSetDesc {
    shortname: "altbeastj3",
    parent: Some("altbeast"),
    bios: None,
    description: "Juuouki (set 3, Japan) (FD1094 317-0068)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R55,
};
static LAY_ALTBEASTJ3: SetRomLayout = SetRomLayout { shortname: "altbeastj3", regions: RL55 };
static E181: &[RomEntry] = &[
    RomEntry {
        name: "epr-11705.a7",
        size: 0x20000,
        crc32: 0x57DC5C7A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11704.a5",
        size: 0x20000,
        crc32: 0x33BBCF07,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R56: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E181 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E163 },
    RomRegionDesc { name: "sprites", total_size: 0x100000, fill_byte: 0x00, entries: E164 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E177 },
    RomRegionDesc { name: "soundcpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E178 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL56: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O28 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "soundcpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ALTBEAST2: RomSetDesc = RomSetDesc {
    shortname: "altbeast2",
    parent: Some("altbeast"),
    bios: None,
    description: "Altered Beast (set 2) (MC-8123B 317-0066)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R56,
};
static LAY_ALTBEAST2: SetRomLayout = SetRomLayout { shortname: "altbeast2", regions: RL56 };
static E182: &[RomEntry] = &[
    RomEntry {
        name: "epr-11670.a7",
        size: 0x20000,
        crc32: 0xB748EB07,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11669.a5",
        size: 0x20000,
        crc32: 0x005ECD11,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E183: &[RomEntry] = &[RomEntry {
    name: "317-0065.key",
    size: 0x2000,
    crc32: 0x9E0F619D,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static R57: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E182 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E183 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E163 },
    RomRegionDesc { name: "sprites", total_size: 0x100000, fill_byte: 0x00, entries: E164 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E165 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL57: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O28 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ALTBEASTJ1: RomSetDesc = RomSetDesc {
    shortname: "altbeastj1",
    parent: Some("altbeast"),
    bios: None,
    description: "Juuouki (set 1, Japan) (FD1094 317-0065)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R57,
};
static LAY_ALTBEASTJ1: SetRomLayout = SetRomLayout { shortname: "altbeastj1", regions: RL57 };
static E184: &[RomEntry] = &[
    RomEntry {
        name: "epr-13577.a7",
        size: 0x20000,
        crc32: 0x6701B686,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13576.a5",
        size: 0x20000,
        crc32: 0x1E428D94,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13447.a8",
        size: 0x20000,
        crc32: 0x70A52167,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13445.a6",
        size: 0x20000,
        crc32: 0x28DFC3DD,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static O33: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E185: &[RomEntry] = &[
    RomEntry {
        name: "mpr-13450.a14",
        size: 0x20000,
        crc32: 0x0FC4A7A8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13465.b14",
        size: 0x20000,
        crc32: 0xE08135E0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13451.a15",
        size: 0x20000,
        crc32: 0x1C49852F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13466.b15",
        size: 0x20000,
        crc32: 0xE14C6684,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13452.a16",
        size: 0x20000,
        crc32: 0x047BDE5E,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13467.b16",
        size: 0x20000,
        crc32: 0x6309FEC4,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static O34: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x60000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0xA0000, len: 0x20000, mode: ChunkMode::Linear },
];
static E186: &[RomEntry] = &[
    RomEntry {
        name: "mpr-13453.b1",
        size: 0x20000,
        crc32: 0x5FA0A9F8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13457.b5",
        size: 0x20000,
        crc32: 0x0D1B54DA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13454.b2",
        size: 0x20000,
        crc32: 0x5F6B33B1,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13458.b6",
        size: 0x20000,
        crc32: 0xBAD340C3,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13455.b3",
        size: 0x20000,
        crc32: 0x4E80520B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13459.b7",
        size: 0x20000,
        crc32: 0x7E9165AC,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13456.b4",
        size: 0x20000,
        crc32: 0x5733C428,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13460.b8",
        size: 0x20000,
        crc32: 0x66B8F9B3,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13440.a1",
        size: 0x20000,
        crc32: 0x4F370B2B,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13461.b10",
        size: 0x20000,
        crc32: 0xF76014BF,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13441.a2",
        size: 0x20000,
        crc32: 0x37CF9CB4,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13462.b11",
        size: 0x20000,
        crc32: 0x1061E7DA,
        offset: 0x160000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13442.a3",
        size: 0x20000,
        crc32: 0x049698EF,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13463.b12",
        size: 0x20000,
        crc32: 0x7DBCFBF1,
        offset: 0x1A0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13443.a4",
        size: 0x20000,
        crc32: 0x77A8989E,
        offset: 0x1C0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13464.b13",
        size: 0x20000,
        crc32: 0x551DF422,
        offset: 0x1E0000,
        flags: RomFlags::NONE,
    },
];
static O35: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xC0000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x140001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x160000, dst_off: 0x140000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x180001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1A0000, dst_off: 0x180000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1C0000, dst_off: 0x1C0001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1E0000, dst_off: 0x1C0000, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E187: &[RomEntry] = &[
    RomEntry {
        name: "epr-13448.a10",
        size: 0x8000,
        crc32: 0xB5183FB9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13449.a11",
        size: 0x20000,
        crc32: 0xD3D9AAF9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static O36: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x20000, mode: ChunkMode::Linear },
];
static R58: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E184 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E185 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E186 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E187 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL58: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_AURAIL: RomSetDesc = RomSetDesc {
    shortname: "aurail",
    parent: None,
    bios: None,
    description: "Aurail (set 3, US) (unprotected)",
    year: "1990",
    manufacturer: "Sega / Westone",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R58,
};
static LAY_AURAIL: SetRomLayout = SetRomLayout { shortname: "aurail", regions: RL58 };
static E188: &[RomEntry] = &[
    RomEntry {
        name: "epr-13469.a7",
        size: 0x20000,
        crc32: 0xC628B69D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13468.a5",
        size: 0x20000,
        crc32: 0xCE092218,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13447.a8",
        size: 0x20000,
        crc32: 0x70A52167,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13445.a6",
        size: 0x20000,
        crc32: 0x28DFC3DD,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static O37: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x30000, len: 0x20000, mode: ChunkMode::Linear },
];
static E189: &[RomEntry] = &[RomEntry {
    name: "317-0168.key",
    size: 0x2000,
    crc32: 0xFED38390,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R59: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E188 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E185 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E186 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E187 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E189 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL59: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O37 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_AURAIL1: RomSetDesc = RomSetDesc {
    shortname: "aurail1",
    parent: Some("aurail"),
    bios: None,
    description: "Aurail (set 2, World) (FD1089B 317-0168)",
    year: "1990",
    manufacturer: "Sega / Westone",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R59,
};
static LAY_AURAIL1: SetRomLayout = SetRomLayout { shortname: "aurail1", regions: RL59 };
static E190: &[RomEntry] = &[
    RomEntry {
        name: "epr-13446.a7",
        size: 0x20000,
        crc32: 0xD1F57B2A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13444.a5",
        size: 0x20000,
        crc32: 0x7A2B045F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13447.a8",
        size: 0x20000,
        crc32: 0x70A52167,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13445.a6",
        size: 0x20000,
        crc32: 0x28DFC3DD,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E191: &[RomEntry] = &[RomEntry {
    name: "317-0167.key",
    size: 0x2000,
    crc32: 0xFED38390,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R60: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E190 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E185 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E186 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E187 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E191 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL60: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O37 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_AURAILJ: RomSetDesc = RomSetDesc {
    shortname: "aurailj",
    parent: Some("aurail"),
    bios: None,
    description: "Aurail (set 1, Japan) (FD1089A 317-0167)",
    year: "1990",
    manufacturer: "Sega / Westone",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R60,
};
static LAY_AURAILJ: SetRomLayout = SetRomLayout { shortname: "aurailj", regions: RL60 };
static E192: &[RomEntry] = &[
    RomEntry {
        name: "epr-12517.a7",
        size: 0x20000,
        crc32: 0x436728A9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12516.a5",
        size: 0x20000,
        crc32: 0x4FF0353F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12458.a8",
        size: 0x20000,
        crc32: 0xE7C7476A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12456.a6",
        size: 0x20000,
        crc32: 0x25DC2EAF,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E193: &[RomEntry] = &[RomEntry {
    name: "317-0116.key",
    size: 0x2000,
    crc32: 0x8778EE49,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E194: &[RomEntry] = &[
    RomEntry {
        name: "opr-12462.a14",
        size: 0x10000,
        crc32: 0xA19943B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12463.a15",
        size: 0x10000,
        crc32: 0x62F8200D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12464.a16",
        size: 0x10000,
        crc32: 0xC8C59703,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E195: &[RomEntry] = &[
    RomEntry {
        name: "mpr-12465.b1",
        size: 0x20000,
        crc32: 0x11D61B45,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12467.b5",
        size: 0x20000,
        crc32: 0xC3B4E4C0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12466.b2",
        size: 0x20000,
        crc32: 0xA57F236F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12468.b6",
        size: 0x20000,
        crc32: 0xD89C77DE,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static O38: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E196: &[RomEntry] = &[
    RomEntry {
        name: "epr-12459.a10",
        size: 0x8000,
        crc32: 0x3E1D29D0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12460.a11",
        size: 0x20000,
        crc32: 0x0BAE570D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12461.a12",
        size: 0x20000,
        crc32: 0xB03B8B46,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R61: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E192 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E193 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E194 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E195 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E196 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL61: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_BAYROUTE: RomSetDesc = RomSetDesc {
    shortname: "bayroute",
    parent: None,
    bios: None,
    description: "Bay Route (set 3, World) (FD1094 317-0116)",
    year: "1989",
    manufacturer: "Sunsoft / Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R61,
};
static LAY_BAYROUTE: SetRomLayout = SetRomLayout { shortname: "bayroute", regions: RL61 };
static E197: &[RomEntry] = &[
    RomEntry {
        name: "epr-12457.a7",
        size: 0x20000,
        crc32: 0xBC726255,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12455.a5",
        size: 0x20000,
        crc32: 0xB6A722EB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12458.a8",
        size: 0x20000,
        crc32: 0xE7C7476A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12456.a6",
        size: 0x20000,
        crc32: 0x25DC2EAF,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E198: &[RomEntry] = &[RomEntry {
    name: "317-0115.key",
    size: 0x2000,
    crc32: 0x75A55614,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R62: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E197 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E198 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E194 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E195 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E196 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL62: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_BAYROUTEJ: RomSetDesc = RomSetDesc {
    shortname: "bayroutej",
    parent: Some("bayroute"),
    bios: None,
    description: "Bay Route (set 2, Japan) (FD1094 317-0115)",
    year: "1989",
    manufacturer: "Sunsoft / Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R62,
};
static LAY_BAYROUTEJ: SetRomLayout = SetRomLayout { shortname: "bayroutej", regions: RL62 };
static E199: &[RomEntry] = &[
    RomEntry {
        name: "br.a4",
        size: 0x10000,
        crc32: 0x91C6424B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br.a1",
        size: 0x10000,
        crc32: 0x76954BF3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br.a5",
        size: 0x10000,
        crc32: 0x9D6FD183,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br.a2",
        size: 0x10000,
        crc32: 0x5CA1E3D2,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br.a6",
        size: 0x10000,
        crc32: 0xED97AD4C,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br.a3",
        size: 0x10000,
        crc32: 0x0D362905,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static O39: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E200: &[RomEntry] = &[
    RomEntry {
        name: "br_obj0o.b1",
        size: 0x10000,
        crc32: 0x098A5E82,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br_obj0e.b5",
        size: 0x10000,
        crc32: 0x85238AF9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br_obj1o.b2",
        size: 0x10000,
        crc32: 0xCC641DA1,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br_obj1e.b6",
        size: 0x10000,
        crc32: 0xD3123315,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br_obj2o.b3",
        size: 0x10000,
        crc32: 0x84EFAC1F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br_obj2e.b7",
        size: 0x10000,
        crc32: 0xB73B12CB,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br_obj3o.b4",
        size: 0x10000,
        crc32: 0xA2E238AC,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "br.b8",
        size: 0x10000,
        crc32: 0xD8DE78FF,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E201: &[RomEntry] = &[
    RomEntry {
        name: "sound.a7",
        size: 0x10000,
        crc32: 0xE91E55CB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sound.a8",
        size: 0x10000,
        crc32: 0x077E9981,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sound.a9",
        size: 0x10000,
        crc32: 0x3C3F5F41,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sound.a10",
        size: 0x10000,
        crc32: 0x7C251347,
        offset: 0x30000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "sound.a11",
        size: 0x10000,
        crc32: 0xA602EA2D,
        offset: 0x40000,
        flags: RomFlags::BAD_DUMP,
    },
];
static O40: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x30000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Linear },
];
static R63: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E199 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E194 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E200 },
    RomRegionDesc { name: "soundcpu", total_size: 0x50000, fill_byte: 0x00, entries: E201 },
];
static RL63: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O39 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O40 },
];
static SET_BAYROUTE1: RomSetDesc = RomSetDesc {
    shortname: "bayroute1",
    parent: Some("bayroute"),
    bios: None,
    description: "Bay Route (set 1, US) (unprotected)",
    year: "1989",
    manufacturer: "Sunsoft / Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R63,
};
static LAY_BAYROUTE1: SetRomLayout = SetRomLayout { shortname: "bayroute1", regions: RL63 };
static E202: &[RomEntry] = &[
    RomEntry {
        name: "epr-11010.a4",
        size: 0x8000,
        crc32: 0xDD9001DE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11007.a1",
        size: 0x8000,
        crc32: 0xD9E08110,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11011.a5",
        size: 0x8000,
        crc32: 0x7F446B9F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11008.a2",
        size: 0x8000,
        crc32: 0x34824D3B,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11012.a6",
        size: 0x8000,
        crc32: 0x3992F159,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11009.a3",
        size: 0x8000,
        crc32: 0xDF199999,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E203: &[RomEntry] = &[RomEntry {
    name: "317-0041.key",
    size: 0x2000,
    crc32: 0x4CD4861A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E204: &[RomEntry] = &[
    RomEntry {
        name: "epr-10994.b9",
        size: 0x10000,
        crc32: 0x3035468A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10995.b10",
        size: 0x10000,
        crc32: 0x6B97AFF1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10996.b11",
        size: 0x10000,
        crc32: 0x501BDDD6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E205: &[RomEntry] = &[
    RomEntry {
        name: "epr-10999.b1",
        size: 0x10000,
        crc32: 0x119F0008,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11003.b5",
        size: 0x10000,
        crc32: 0x2F429089,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11000.b2",
        size: 0x10000,
        crc32: 0xF5482BBE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11004.b6",
        size: 0x10000,
        crc32: 0x8C886DF0,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11001.b3",
        size: 0x10000,
        crc32: 0x65EA71E0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11005.b7",
        size: 0x10000,
        crc32: 0xEA2F9D50,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11002.b4",
        size: 0x10000,
        crc32: 0x9E25042B,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11006.b8",
        size: 0x10000,
        crc32: 0x6B7384F2,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E206: &[RomEntry] = &[
    RomEntry {
        name: "epr-10997.a7",
        size: 0x8000,
        crc32: 0x5DD9CAB5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10998.a8",
        size: 0x8000,
        crc32: 0xF971A817,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static O41: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
];
static R64: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E202 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E203 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E204 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E205 },
    RomRegionDesc { name: "soundcpu", total_size: 0x10000, fill_byte: 0x00, entries: E206 },
];
static RL64: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O41 },
];
static SET_BULLET: RomSetDesc = RomSetDesc {
    shortname: "bullet",
    parent: None,
    bios: None,
    description: "Bullet (FD1094 317-0041)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R64,
};
static LAY_BULLET: SetRomLayout = SetRomLayout { shortname: "bullet", regions: RL64 };
static E207: &[RomEntry] = &[
    RomEntry {
        name: "epr-13921a.a7",
        size: 0x20000,
        crc32: 0xF047A037,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13919a.a5",
        size: 0x20000,
        crc32: 0x651108B1,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13922a.a8",
        size: 0x20000,
        crc32: 0x1CA248C5,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13920a.a6",
        size: 0x20000,
        crc32: 0xFA3610F9,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E208: &[RomEntry] = &[RomEntry {
    name: "317-0181a.key",
    size: 0x2000,
    crc32: 0x5C419B36,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E209: &[RomEntry] = &[
    RomEntry {
        name: "opr-13862.a14",
        size: 0x20000,
        crc32: 0xA47354B6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13877.b14",
        size: 0x20000,
        crc32: 0xD38424B5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13863.a15",
        size: 0x20000,
        crc32: 0x8C990026,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13878.b15",
        size: 0x20000,
        crc32: 0x21C15B8A,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13864.a16",
        size: 0x20000,
        crc32: 0xD2B175BF,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13879.b16",
        size: 0x20000,
        crc32: 0xB9D62531,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static E210: &[RomEntry] = &[
    RomEntry {
        name: "opr-13869.b5",
        size: 0x20000,
        crc32: 0xAB4B3468,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13865.b1",
        size: 0x20000,
        crc32: 0x7024F404,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13870.b6",
        size: 0x20000,
        crc32: 0x69B41AC3,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13866.b2",
        size: 0x20000,
        crc32: 0x6169BBA4,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13871.b7",
        size: 0x20000,
        crc32: 0x0801CF02,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13867.b3",
        size: 0x20000,
        crc32: 0xB014F02D,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13872.b8",
        size: 0x20000,
        crc32: 0xF066F315,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13868.b4",
        size: 0x20000,
        crc32: 0xE62A7CD6,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13873.b10",
        size: 0x20000,
        crc32: 0x1BD145F3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13852.a1",
        size: 0x20000,
        crc32: 0x943ABA8B,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13874.b11",
        size: 0x20000,
        crc32: 0x4FD59BFF,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13853.a2",
        size: 0x20000,
        crc32: 0x7EA93200,
        offset: 0x160000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13894.b12",
        size: 0x20000,
        crc32: 0xE3D0BEE2,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13891.a3",
        size: 0x20000,
        crc32: 0xC6B3C414,
        offset: 0x1A0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13876.b13",
        size: 0x20000,
        crc32: 0x1C5FFAD8,
        offset: 0x1C0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13855.a4",
        size: 0x20000,
        crc32: 0x856F3EE2,
        offset: 0x1E0000,
        flags: RomFlags::NONE,
    },
];
static O42: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xC0001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x140000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x160000, dst_off: 0x140001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x180000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1A0000, dst_off: 0x180001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1C0000, dst_off: 0x1C0000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1E0000, dst_off: 0x1C0001, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E211: &[RomEntry] = &[
    RomEntry {
        name: "epr-13892.a10",
        size: 0x8000,
        crc32: 0xFDFBE6AD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13893.a11",
        size: 0x20000,
        crc32: 0x384233DF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R65: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E207 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E208 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E209 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E210 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E211 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL65: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O42 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_COTTON: RomSetDesc = RomSetDesc {
    shortname: "cotton",
    parent: None,
    bios: None,
    description: "Cotton (set 4, World) (FD1094 317-0181a)",
    year: "1991",
    manufacturer: "Success / Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R65,
};
static LAY_COTTON: SetRomLayout = SetRomLayout { shortname: "cotton", regions: RL65 };
static E212: &[RomEntry] = &[
    RomEntry {
        name: "cotton.a7",
        size: 0x20000,
        crc32: 0xE7EF7D10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cotton.a5",
        size: 0x20000,
        crc32: 0xABE4F83E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cotton.a8",
        size: 0x20000,
        crc32: 0xFC0F4401,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cotton.a6",
        size: 0x20000,
        crc32: 0xF50F1EA2,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E213: &[RomEntry] = &[RomEntry {
    name: "317-0180.key",
    size: 0x2000,
    crc32: 0xA236B915,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R66: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E212 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E213 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E209 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E210 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E211 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL66: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O42 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_COTTONU: RomSetDesc = RomSetDesc {
    shortname: "cottonu",
    parent: Some("cotton"),
    bios: None,
    description: "Cotton (set 3, US) (FD1094 317-0180)",
    year: "1991",
    manufacturer: "Success / Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R66,
};
static LAY_COTTONU: SetRomLayout = SetRomLayout { shortname: "cottonu", regions: RL66 };
static E214: &[RomEntry] = &[
    RomEntry {
        name: "epr-13858b.a7",
        size: 0x20000,
        crc32: 0x2D113DAC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13856b.a5",
        size: 0x20000,
        crc32: 0x5AAB2AC4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13859b.a8",
        size: 0x20000,
        crc32: 0x2E67367D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13857b.a6",
        size: 0x20000,
        crc32: 0x20361F02,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E215: &[RomEntry] = &[RomEntry {
    name: "317-0179b.key",
    size: 0x2000,
    crc32: 0x488096D3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E216: &[RomEntry] = &[
    RomEntry {
        name: "opr-13869.b5",
        size: 0x20000,
        crc32: 0xAB4B3468,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13865.b1",
        size: 0x20000,
        crc32: 0x7024F404,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13870.b6",
        size: 0x20000,
        crc32: 0x69B41AC3,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13866.b2",
        size: 0x20000,
        crc32: 0x6169BBA4,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13871.b7",
        size: 0x20000,
        crc32: 0x0801CF02,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13867.b3",
        size: 0x20000,
        crc32: 0xB014F02D,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13872.b8",
        size: 0x20000,
        crc32: 0xF066F315,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13868.b4",
        size: 0x20000,
        crc32: 0xE62A7CD6,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13873.b10",
        size: 0x20000,
        crc32: 0x1BD145F3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13852.a1",
        size: 0x20000,
        crc32: 0x943ABA8B,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13874.b11",
        size: 0x20000,
        crc32: 0x4FD59BFF,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13853.a2",
        size: 0x20000,
        crc32: 0x7EA93200,
        offset: 0x160000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13875.b12",
        size: 0x20000,
        crc32: 0x6A66868D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13854.a3",
        size: 0x20000,
        crc32: 0x1C942190,
        offset: 0x1A0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13876.b13",
        size: 0x20000,
        crc32: 0x1C5FFAD8,
        offset: 0x1C0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13855.a4",
        size: 0x20000,
        crc32: 0x856F3EE2,
        offset: 0x1E0000,
        flags: RomFlags::NONE,
    },
];
static E217: &[RomEntry] = &[
    RomEntry {
        name: "epr-13860.a10",
        size: 0x8000,
        crc32: 0x6A57B027,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13061.a11",
        size: 0x20000,
        crc32: 0x4D21153F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R67: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E214 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E215 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E209 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E216 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E217 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL67: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O42 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_COTTONJ: RomSetDesc = RomSetDesc {
    shortname: "cottonj",
    parent: Some("cotton"),
    bios: None,
    description: "Cotton (set 2, Japan, Rev B) (FD1094 317-0179b)",
    year: "1991",
    manufacturer: "Success / Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R67,
};
static LAY_COTTONJ: SetRomLayout = SetRomLayout { shortname: "cottonj", regions: RL67 };
static E218: &[RomEntry] = &[
    RomEntry {
        name: "epr-13858a.a7",
        size: 0x20000,
        crc32: 0x276F42FE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13856a.a5",
        size: 0x20000,
        crc32: 0x14E6B5E7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13859a.a8",
        size: 0x20000,
        crc32: 0x4703EF9D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13857a.a6",
        size: 0x20000,
        crc32: 0xDE37E527,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E219: &[RomEntry] = &[RomEntry {
    name: "317-0179a.key",
    size: 0x2000,
    crc32: 0x488096D3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R68: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E218 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E219 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E209 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E216 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E217 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL68: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O42 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_COTTONJA: RomSetDesc = RomSetDesc {
    shortname: "cottonja",
    parent: Some("cotton"),
    bios: None,
    description: "Cotton (set 1, Japan, Rev A) (FD1094 317-0179a)",
    year: "1991",
    manufacturer: "Success / Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R68,
};
static LAY_COTTONJA: SetRomLayout = SetRomLayout { shortname: "cottonja", regions: RL68 };
static E220: &[RomEntry] = &[
    RomEntry {
        name: "epr-11191.a7",
        size: 0x20000,
        crc32: 0x500E400A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11190.a5",
        size: 0x20000,
        crc32: 0x2A698308,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11915.a8",
        size: 0x20000,
        crc32: 0xD8ED3132,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11913.a6",
        size: 0x20000,
        crc32: 0x30C6CB92,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E221: &[RomEntry] = &[RomEntry {
    name: "317-0096.key",
    size: 0x2000,
    crc32: 0x6FD7D26E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E222: &[RomEntry] = &[
    RomEntry {
        name: "mpr-11917.a14",
        size: 0x10000,
        crc32: 0x6F772190,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11918.a15",
        size: 0x10000,
        crc32: 0xC731DB95,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11919.a16",
        size: 0x10000,
        crc32: 0x64D5A491,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E223: &[RomEntry] = &[
    RomEntry {
        name: "mpr-11920.b1",
        size: 0x20000,
        crc32: 0xE5D1E3CD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11922.b5",
        size: 0x20000,
        crc32: 0x70B0C4DD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11921.b2",
        size: 0x20000,
        crc32: 0x61D2358C,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11923.b6",
        size: 0x20000,
        crc32: 0xC9FFE47D,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E224: &[RomEntry] = &[RomEntry {
    name: "epr-11916.a10",
    size: 0x8000,
    crc32: 0x7AB541CF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R69: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E220 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E221 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E222 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E223 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E224 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL69: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_DDUX: RomSetDesc = RomSetDesc {
    shortname: "ddux",
    parent: None,
    bios: None,
    description: "Dynamite Dux (set 3, World) (FD1094 317-0096)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R69,
};
static LAY_DDUX: SetRomLayout = SetRomLayout { shortname: "ddux", regions: RL69 };
static E225: &[RomEntry] = &[
    RomEntry {
        name: "epr-11914.a7",
        size: 0x20000,
        crc32: 0xA3EEDC3B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11912.a5",
        size: 0x20000,
        crc32: 0x05989323,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11915.a8",
        size: 0x20000,
        crc32: 0xD8ED3132,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11913.a6",
        size: 0x20000,
        crc32: 0x30C6CB92,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E226: &[RomEntry] = &[RomEntry {
    name: "317-0094.key",
    size: 0x2000,
    crc32: 0xDB98F594,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R70: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E225 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E226 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E222 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E223 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E224 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL70: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_DDUXJ: RomSetDesc = RomSetDesc {
    shortname: "dduxj",
    parent: Some("ddux"),
    bios: None,
    description: "Dynamite Dux (set 2, Japan) (FD1094 317-0094)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R70,
};
static LAY_DDUXJ: SetRomLayout = SetRomLayout { shortname: "dduxj", regions: RL70 };
static E227: &[RomEntry] = &[
    RomEntry {
        name: "epr-12189.a7",
        size: 0x20000,
        crc32: 0x558E9B5D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12188.a5",
        size: 0x20000,
        crc32: 0x802A240F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11915.a8",
        size: 0x20000,
        crc32: 0xD8ED3132,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11913.a6",
        size: 0x20000,
        crc32: 0x30C6CB92,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E228: &[RomEntry] = &[RomEntry {
    name: "317-0095.c2",
    size: 0x1000,
    crc32: 0xB06B4CA7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R71: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E227 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E222 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E223 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E224 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E228 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL71: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_DDUX1: RomSetDesc = RomSetDesc {
    shortname: "ddux1",
    parent: Some("ddux"),
    bios: None,
    description: "Dynamite Dux (set 1, World) (8751 317-0095)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R71,
};
static LAY_DDUX1: SetRomLayout = SetRomLayout { shortname: "ddux1", regions: RL71 };
static E229: &[RomEntry] = &[
    RomEntry {
        name: "epr-10520c.a1",
        size: 0x8000,
        crc32: 0xBA9C5D10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10523c.a4",
        size: 0x8000,
        crc32: 0x106733C2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10521.a2",
        size: 0x8000,
        crc32: 0xE2D5F97A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10524.a5",
        size: 0x8000,
        crc32: 0x22777314,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10522.a3",
        size: 0x8000,
        crc32: 0xE5B5F754,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10525.a6",
        size: 0x8000,
        crc32: 0x7F41F334,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E230: &[RomEntry] = &[
    RomEntry {
        name: "epr-10528.b9",
        size: 0x8000,
        crc32: 0xA8A3762D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10529.b10",
        size: 0x8000,
        crc32: 0x80CBFF50,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10530.b11",
        size: 0x8000,
        crc32: 0x2DBE1E52,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E231: &[RomEntry] = &[
    RomEntry {
        name: "epr-10481.b5",
        size: 0x8000,
        crc32: 0xFEB04BC9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10477.b1",
        size: 0x8000,
        crc32: 0xF9D3B2CB,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10482.b6",
        size: 0x8000,
        crc32: 0x5BC07618,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10478.b2",
        size: 0x8000,
        crc32: 0x5B5C5C92,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10483.b7",
        size: 0x8000,
        crc32: 0x7CAB4F9E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10479.b3",
        size: 0x8000,
        crc32: 0xE84190A0,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10527.b8",
        size: 0x8000,
        crc32: 0x39B1A242,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10526.b4",
        size: 0x8000,
        crc32: 0xBF200754,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static O43: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x30000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x20001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x30001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x40000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x50000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x40001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x50001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x60000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x70000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x38000, dst_off: 0x60001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x38000, dst_off: 0x70001, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E232: &[RomEntry] = &[
    RomEntry {
        name: "epr-10473.a7",
        size: 0x8000,
        crc32: 0x7F1F5A27,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10474.a8",
        size: 0x8000,
        crc32: 0x419A656E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10475.a9",
        size: 0x8000,
        crc32: 0x17D55E85,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10476.a10",
        size: 0x8000,
        crc32: 0xA6BE0956,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E233: &[RomEntry] = &[RomEntry {
    name: "317-0022.key",
    size: 0x2000,
    crc32: 0x3F218333,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R72: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E229 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E230 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E231 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: E232 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E233 },
];
static RL72: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O43 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O24 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_DUNKSHOT: RomSetDesc = RomSetDesc {
    shortname: "dunkshot",
    parent: None,
    bios: None,
    description: "Dunk Shot (Rev C, FD1089A 317-0022)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R72,
};
static LAY_DUNKSHOT: SetRomLayout = SetRomLayout { shortname: "dunkshot", regions: RL72 };
static E234: &[RomEntry] = &[
    RomEntry {
        name: "epr-10520a.a1",
        size: 0x8000,
        crc32: 0x16E213BA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10523a.a4",
        size: 0x8000,
        crc32: 0x22E3F074,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10521.a2",
        size: 0x8000,
        crc32: 0xE2D5F97A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10524.a5",
        size: 0x8000,
        crc32: 0x22777314,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10522.a3",
        size: 0x8000,
        crc32: 0xE5B5F754,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10525.a6",
        size: 0x8000,
        crc32: 0x7F41F334,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R73: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E234 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E230 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E231 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: E232 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E233 },
];
static RL73: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O43 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O24 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_DUNKSHOTA: RomSetDesc = RomSetDesc {
    shortname: "dunkshota",
    parent: Some("dunkshot"),
    bios: None,
    description: "Dunk Shot (Rev A, FD1089A 317-0022)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R73,
};
static LAY_DUNKSHOTA: SetRomLayout = SetRomLayout { shortname: "dunkshota", regions: RL73 };
static E235: &[RomEntry] = &[
    RomEntry {
        name: "epr-10467.a1",
        size: 0x8000,
        crc32: 0x29774114,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10470.a4",
        size: 0x8000,
        crc32: 0x8C60761F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10468.a2",
        size: 0x8000,
        crc32: 0xE2D5F97A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10471.a5",
        size: 0x8000,
        crc32: 0x22777314,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10469.a3",
        size: 0x8000,
        crc32: 0xAA442B81,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10472.a6",
        size: 0x8000,
        crc32: 0x206027A6,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E236: &[RomEntry] = &[
    RomEntry {
        name: "epr-10485.b9",
        size: 0x8000,
        crc32: 0xF16DDA29,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10486.b10",
        size: 0x8000,
        crc32: 0x311D973C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10487.b11",
        size: 0x8000,
        crc32: 0xA8FB179F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E237: &[RomEntry] = &[
    RomEntry {
        name: "epr-10481.b5",
        size: 0x8000,
        crc32: 0xFEB04BC9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10477.b1",
        size: 0x8000,
        crc32: 0xF9D3B2CB,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10482.b6",
        size: 0x8000,
        crc32: 0x5BC07618,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10478.b2",
        size: 0x8000,
        crc32: 0x5B5C5C92,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10483.b7",
        size: 0x8000,
        crc32: 0x7CAB4F9E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10479.b3",
        size: 0x8000,
        crc32: 0xE84190A0,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10484.b8",
        size: 0x8000,
        crc32: 0xBCB5FCC9,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10480.b4",
        size: 0x8000,
        crc32: 0x5DFFD9DD,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static R74: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E235 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E236 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E237 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: E232 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E233 },
];
static RL74: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O12 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O43 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O24 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_DUNKSHOTO: RomSetDesc = RomSetDesc {
    shortname: "dunkshoto",
    parent: Some("dunkshot"),
    bios: None,
    description: "Dunk Shot (FD1089A 317-0022)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R74,
};
static LAY_DUNKSHOTO: SetRomLayout = SetRomLayout { shortname: "dunkshoto", regions: RL74 };
static E238: &[RomEntry] = &[
    RomEntry {
        name: "epr-12659.a2",
        size: 0x40000,
        crc32: 0xC5AB2DB9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12658.a1",
        size: 0x40000,
        crc32: 0xAF40BD71,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static O44: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte16 },
];
static E239: &[RomEntry] = &[RomEntry {
    name: "317-0130.key",
    size: 0x2000,
    crc32: 0xBA7B717B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E240: &[RomEntry] = &[
    RomEntry {
        name: "mpr-12624.b11",
        size: 0x40000,
        crc32: 0x375A5EC4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12625.b12",
        size: 0x40000,
        crc32: 0x3B8C757E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12626.b13",
        size: 0x40000,
        crc32: 0x3EFCA25C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static O45: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x40000, mode: ChunkMode::Linear },
];
static E241: &[RomEntry] = &[
    RomEntry {
        name: "mpr-12618.b1",
        size: 0x40000,
        crc32: 0x0D1530BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12621.b4",
        size: 0x40000,
        crc32: 0x18FF0799,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12619.b2",
        size: 0x40000,
        crc32: 0x32069246,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12622.b5",
        size: 0x40000,
        crc32: 0xA3DFE436,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12620.b3",
        size: 0x40000,
        crc32: 0xF6B096E0,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12623.b6",
        size: 0x40000,
        crc32: 0x6773FEF6,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
];
static O46: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x140001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0x140000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x180001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x160000, dst_off: 0x180000, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E242: &[RomEntry] = &[
    RomEntry {
        name: "epr-12617.a13",
        size: 0x8000,
        crc32: 0x7EFECF23,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12616.a11",
        size: 0x40000,
        crc32: 0x254347C2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static O47: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x40000, mode: ChunkMode::Linear },
];
static R75: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E238 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E239 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E240 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E241 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E242 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL75: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O47 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ESWAT: RomSetDesc = RomSetDesc {
    shortname: "eswat",
    parent: None,
    bios: None,
    description: "Cyber Police ESWAT (set 4, World) (FD1094 317-0130)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R75,
};
static LAY_ESWAT: SetRomLayout = SetRomLayout { shortname: "eswat", regions: RL75 };
static E243: &[RomEntry] = &[
    RomEntry {
        name: "epr-12657.a2",
        size: 0x40000,
        crc32: 0x43CA72AA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12656.a1",
        size: 0x40000,
        crc32: 0x5F018967,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E244: &[RomEntry] = &[RomEntry {
    name: "317-0129.key",
    size: 0x2000,
    crc32: 0x128302C7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R76: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E243 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E244 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E240 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E241 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E242 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL76: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O47 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ESWATU: RomSetDesc = RomSetDesc {
    shortname: "eswatu",
    parent: Some("eswat"),
    bios: None,
    description: "Cyber Police ESWAT (set 3, US) (FD1094 317-0129)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R76,
};
static LAY_ESWATU: SetRomLayout = SetRomLayout { shortname: "eswatu", regions: RL76 };
static E245: &[RomEntry] = &[
    RomEntry {
        name: "epr-12615.a2",
        size: 0x40000,
        crc32: 0x388C2EA7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12614.a1",
        size: 0x40000,
        crc32: 0xD5F0FB47,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E246: &[RomEntry] = &[RomEntry {
    name: "317-0128.key",
    size: 0x2000,
    crc32: 0x95F96277,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R77: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E245 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E246 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E240 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E241 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E242 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL77: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O47 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ESWATJ: RomSetDesc = RomSetDesc {
    shortname: "eswatj",
    parent: Some("eswat"),
    bios: None,
    description: "Cyber Police ESWAT (set 2, Japan) (FD1094 317-0128)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R77,
};
static LAY_ESWATJ: SetRomLayout = SetRomLayout { shortname: "eswatj", regions: RL77 };
static E247: &[RomEntry] = &[
    RomEntry {
        name: "epr-12683.a7",
        size: 0x20000,
        crc32: 0x33C34CFD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12681.a5",
        size: 0x20000,
        crc32: 0x6B2FEB09,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12684.a8",
        size: 0x20000,
        crc32: 0x2E5B866B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12682.a6",
        size: 0x20000,
        crc32: 0x8E1F57D2,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E248: &[RomEntry] = &[RomEntry {
    name: "317-0131.key",
    size: 0x2000,
    crc32: 0x8F71726D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E249: &[RomEntry] = &[
    RomEntry {
        name: "epr-12688.a14",
        size: 0x20000,
        crc32: 0x12F898DB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12700.b14",
        size: 0x10000,
        crc32: 0x37A721C7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12689.a15",
        size: 0x20000,
        crc32: 0x339746D0,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12701.b15",
        size: 0x10000,
        crc32: 0x703BF496,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12690.a16",
        size: 0x20000,
        crc32: 0x33CF7A55,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12702.b16",
        size: 0x10000,
        crc32: 0x70B70211,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static O48: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x60000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0xA0000, len: 0x10000, mode: ChunkMode::Linear },
];
static E250: &[RomEntry] = &[
    RomEntry {
        name: "epr-12694.b5",
        size: 0x20000,
        crc32: 0x10A27526,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12691.b1",
        size: 0x20000,
        crc32: 0x2FF5CB9E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12695.b6",
        size: 0x20000,
        crc32: 0xBA3BA6FD,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12692.b2",
        size: 0x20000,
        crc32: 0x01B2E832,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12696.b7",
        size: 0x20000,
        crc32: 0x54B51CA4,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12693.b3",
        size: 0x20000,
        crc32: 0xD12EF57A,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12678.a1",
        size: 0x20000,
        crc32: 0xA8AFD649,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12697.b10",
        size: 0x20000,
        crc32: 0x6AC4CBFB,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12679.a2",
        size: 0x20000,
        crc32: 0xB4C4A2AB,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12698.b11",
        size: 0x20000,
        crc32: 0x99784B36,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12680.a3",
        size: 0x20000,
        crc32: 0xF321452C,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12699.b12",
        size: 0x20000,
        crc32: 0xAC329586,
        offset: 0x160000,
        flags: RomFlags::NONE,
    },
];
static O49: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x140001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x140000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x180001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x160000, dst_off: 0x180000, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E251: &[RomEntry] = &[
    RomEntry {
        name: "epr-12685.a10",
        size: 0x8000,
        crc32: 0x5D0C16D7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12686.a11",
        size: 0x20000,
        crc32: 0xF451705E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12687.a12",
        size: 0x20000,
        crc32: 0x9E87571F,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R78: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E247 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E248 },
    RomRegionDesc { name: "tiles", total_size: 0x90000, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E250 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E251 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL78: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O48 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ESWATJ1: RomSetDesc = RomSetDesc {
    shortname: "eswatj1",
    parent: Some("eswat"),
    bios: None,
    description: "Cyber Police ESWAT (set 1, Japan) (FD1094 317-0131)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R78,
};
static LAY_ESWATJ1: SetRomLayout = SetRomLayout { shortname: "eswatj1", regions: RL78 };
static E252: &[RomEntry] = &[
    RomEntry {
        name: "epr-11939.a4",
        size: 0x10000,
        crc32: 0x117DD98F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11936.a1",
        size: 0x10000,
        crc32: 0x0863DE60,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11940.a5",
        size: 0x10000,
        crc32: 0xDEC83274,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11937.a2",
        size: 0x10000,
        crc32: 0x4EBDA367,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11941.a6",
        size: 0x10000,
        crc32: 0x4DF2D451,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11938.a3",
        size: 0x10000,
        crc32: 0x07C08D47,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E253: &[RomEntry] = &[RomEntry {
    name: "317-0079.key",
    size: 0x2000,
    crc32: 0xEFFEFA1C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E254: &[RomEntry] = &[
    RomEntry {
        name: "epr-11942.b09",
        size: 0x10000,
        crc32: 0xEB70E827,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11943.b10",
        size: 0x10000,
        crc32: 0xD97C8982,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11944.b11",
        size: 0x10000,
        crc32: 0xA75CAE80,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E255: &[RomEntry] = &[
    RomEntry {
        name: "epr-11950.b1",
        size: 0x10000,
        crc32: 0xAF497849,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11954.b5",
        size: 0x10000,
        crc32: 0x5FA2106C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11951.b2",
        size: 0x10000,
        crc32: 0xC04FA974,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11955.b6",
        size: 0x10000,
        crc32: 0x86A0C368,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11952.b3",
        size: 0x10000,
        crc32: 0xE64A9761,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11956.b7",
        size: 0x10000,
        crc32: 0xAFF5C2FA,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11953.b4",
        size: 0x10000,
        crc32: 0x4CAE3999,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11957.b8",
        size: 0x10000,
        crc32: 0x218F835B,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E256: &[RomEntry] = &[
    RomEntry {
        name: "epr-11945.a7",
        size: 0x8000,
        crc32: 0xC2A83012,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11140.a8",
        size: 0x8000,
        crc32: 0xB297371B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11141.a9",
        size: 0x8000,
        crc32: 0x19756AA6,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11142.a10",
        size: 0x8000,
        crc32: 0x25D26C66,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11143.a11",
        size: 0x8000,
        crc32: 0x848B7B77,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R79: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E252 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E253 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E254 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E255 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E256 },
];
static RL79: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O39 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
];
static SET_EXCTLEAG: RomSetDesc = RomSetDesc {
    shortname: "exctleag",
    parent: None,
    bios: None,
    description: "Excite League (FD1094 317-0079)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R79,
};
static LAY_EXCTLEAG: SetRomLayout = SetRomLayout { shortname: "exctleag", regions: RL79 };
static E257: &[RomEntry] = &[
    RomEntry {
        name: "epr-12599b.a4",
        size: 0x10000,
        crc32: 0x26E3F354,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12598b.a1",
        size: 0x10000,
        crc32: 0xC0F2C97D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E258: &[RomEntry] = &[RomEntry {
    name: "317-0127a.key",
    size: 0x2000,
    crc32: 0x5ADB0042,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E259: &[RomEntry] = &[
    RomEntry {
        name: "opr-12593.a14",
        size: 0x10000,
        crc32: 0xCC0582D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12594.a15",
        size: 0x10000,
        crc32: 0x8BFC4815,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12595.a16",
        size: 0x10000,
        crc32: 0x5B18D60B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E260: &[RomEntry] = &[
    RomEntry {
        name: "opr-12596.b1",
        size: 0x10000,
        crc32: 0x4A4041F3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12597.b5",
        size: 0x10000,
        crc32: 0x6961E676,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static O50: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E261: &[RomEntry] = &[RomEntry {
    name: "epr-12592.a10",
    size: 0x8000,
    crc32: 0x9A8C11BB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R80: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E257 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E258 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E259 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E260 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E261 },
];
static RL80: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O50 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_FPOINT: RomSetDesc = RomSetDesc {
    shortname: "fpoint",
    parent: None,
    bios: None,
    description: "Flash Point (set 2, Japan) (FD1094 317-0127A)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R80,
};
static LAY_FPOINT: SetRomLayout = SetRomLayout { shortname: "fpoint", regions: RL80 };
static E262: &[RomEntry] = &[
    RomEntry {
        name: "epr-12591b.a7",
        size: 0x10000,
        crc32: 0x248B3E1B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12590b.a5",
        size: 0x10000,
        crc32: 0x75256E3D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R81: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E262 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E258 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E259 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E260 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E261 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL81: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O50 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_FPOINT1: RomSetDesc = RomSetDesc {
    shortname: "fpoint1",
    parent: Some("fpoint"),
    bios: None,
    description: "Flash Point (set 1, Japan) (FD1094 317-0127A)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R81,
};
static LAY_FPOINT1: SetRomLayout = SetRomLayout { shortname: "fpoint1", regions: RL81 };
static E263: &[RomEntry] = &[
    RomEntry {
        name: "epr-12545.ic2",
        size: 0x40000,
        crc32: 0xA97C4E4D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12544.ic1",
        size: 0x40000,
        crc32: 0x5E38F668,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E264: &[RomEntry] = &[
    RomEntry {
        name: "epr-12385.ic19",
        size: 0x20000,
        crc32: 0xB8A4E7E0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12386.ic20",
        size: 0x20000,
        crc32: 0x25D7D779,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12387.ic21",
        size: 0x20000,
        crc32: 0xC7FCADF3,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E265: &[RomEntry] = &[
    RomEntry {
        name: "mpr-12378.ic9",
        size: 0x40000,
        crc32: 0x119E5A82,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12379.ic12",
        size: 0x40000,
        crc32: 0x1A0E8C57,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12380.ic10",
        size: 0x40000,
        crc32: 0xBB2C0853,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12381.ic13",
        size: 0x40000,
        crc32: 0x81BA6ECC,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12382.ic11",
        size: 0x40000,
        crc32: 0x81601C6F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12383.ic14",
        size: 0x40000,
        crc32: 0x5DBACF7A,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
];
static E266: &[RomEntry] = &[
    RomEntry {
        name: "epr-12390.ic8",
        size: 0x8000,
        crc32: 0x399FC5F5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12384.ic6",
        size: 0x20000,
        crc32: 0x6218D8E7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E267: &[RomEntry] = &[RomEntry {
    name: "317-0123a.c2",
    size: 0x1000,
    crc32: 0xCF19E7D4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R82: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E263 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E264 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E265 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E266 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E267 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL82: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_GOLDNAXE: RomSetDesc = RomSetDesc {
    shortname: "goldnaxe",
    parent: None,
    bios: None,
    description: "Golden Axe (set 6, US) (8751 317-123A)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R82,
};
static LAY_GOLDNAXE: SetRomLayout = SetRomLayout { shortname: "goldnaxe", regions: RL82 };
static E268: &[RomEntry] = &[
    RomEntry {
        name: "epr-12543.ic2",
        size: 0x40000,
        crc32: 0xB0DF9CA4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12542.ic1",
        size: 0x40000,
        crc32: 0xB7994D3C,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E269: &[RomEntry] = &[RomEntry {
    name: "317-0122.key",
    size: 0x2000,
    crc32: 0xF123C2FB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R83: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E268 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E269 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E264 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E265 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E266 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL83: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_GOLDNAXEU: RomSetDesc = RomSetDesc {
    shortname: "goldnaxeu",
    parent: Some("goldnaxe"),
    bios: None,
    description: "Golden Axe (set 5, US) (FD1094 317-0122)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R83,
};
static LAY_GOLDNAXEU: SetRomLayout = SetRomLayout { shortname: "goldnaxeu", regions: RL83 };
static E270: &[RomEntry] = &[
    RomEntry {
        name: "epr-12540.a7",
        size: 0x20000,
        crc32: 0x0C7CCC6D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12539.a5",
        size: 0x20000,
        crc32: 0x1F24F7D0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12521.a8",
        size: 0x20000,
        crc32: 0x5001D713,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12519.a6",
        size: 0x20000,
        crc32: 0x4438CA8E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E271: &[RomEntry] = &[RomEntry {
    name: "317-0121.key",
    size: 0x2000,
    crc32: 0x72AFED01,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E272: &[RomEntry] = &[
    RomEntry {
        name: "epr-12385.a14",
        size: 0x20000,
        crc32: 0xB8A4E7E0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12386.a15",
        size: 0x20000,
        crc32: 0x25D7D779,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12387.a16",
        size: 0x20000,
        crc32: 0xC7FCADF3,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E273: &[RomEntry] = &[
    RomEntry {
        name: "mpr-12378.b1",
        size: 0x40000,
        crc32: 0x119E5A82,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12379.b5",
        size: 0x40000,
        crc32: 0x1A0E8C57,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12380.b2",
        size: 0x40000,
        crc32: 0xBB2C0853,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12381.b6",
        size: 0x40000,
        crc32: 0x81BA6ECC,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12382.b3",
        size: 0x40000,
        crc32: 0x81601C6F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12383.b7",
        size: 0x40000,
        crc32: 0x5DBACF7A,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
];
static E274: &[RomEntry] = &[
    RomEntry {
        name: "epr-12390.a10",
        size: 0x8000,
        crc32: 0x399FC5F5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12384.a11",
        size: 0x20000,
        crc32: 0x6218D8E7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R84: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E270 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E271 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E272 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E273 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E274 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL84: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_GOLDNAXEJ: RomSetDesc = RomSetDesc {
    shortname: "goldnaxej",
    parent: Some("goldnaxe"),
    bios: None,
    description: "Golden Axe (set 4, Japan) (FD1094 317-0121)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R84,
};
static LAY_GOLDNAXEJ: SetRomLayout = SetRomLayout { shortname: "goldnaxej", regions: RL84 };
static E275: &[RomEntry] = &[
    RomEntry {
        name: "epr-12525.a7",
        size: 0x20000,
        crc32: 0x48332C76,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12524.a5",
        size: 0x20000,
        crc32: 0x8E58F342,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12521.a8",
        size: 0x20000,
        crc32: 0x5001D713,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12519.a6",
        size: 0x20000,
        crc32: 0x4438CA8E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E276: &[RomEntry] = &[RomEntry {
    name: "317-0120.key",
    size: 0x2000,
    crc32: 0x946E9FA6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R85: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E275 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E276 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E272 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E273 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E274 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL85: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_GOLDNAXE3: RomSetDesc = RomSetDesc {
    shortname: "goldnaxe3",
    parent: Some("goldnaxe"),
    bios: None,
    description: "Golden Axe (set 3, World) (FD1094 317-0120)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R85,
};
static LAY_GOLDNAXE3: SetRomLayout = SetRomLayout { shortname: "goldnaxe3", regions: RL85 };
static E277: &[RomEntry] = &[
    RomEntry {
        name: "epr-12523.a7",
        size: 0x20000,
        crc32: 0x8E6128D7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12522.a5",
        size: 0x20000,
        crc32: 0xB6C35160,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12521.a8",
        size: 0x20000,
        crc32: 0x5001D713,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12519.a6",
        size: 0x20000,
        crc32: 0x4438CA8E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E278: &[RomEntry] = &[RomEntry {
    name: "317-0112.c2",
    size: 0x1000,
    crc32: 0xBDA31044,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R86: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E277 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E272 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E273 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E274 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E278 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL86: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_GOLDNAXE2: RomSetDesc = RomSetDesc {
    shortname: "goldnaxe2",
    parent: Some("goldnaxe"),
    bios: None,
    description: "Golden Axe (set 2, US) (8751 317-0112)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R86,
};
static LAY_GOLDNAXE2: SetRomLayout = SetRomLayout { shortname: "goldnaxe2", regions: RL86 };
static E279: &[RomEntry] = &[
    RomEntry {
        name: "epr-12389.ic2",
        size: 0x40000,
        crc32: 0x35D5FA77,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12388.ic1",
        size: 0x40000,
        crc32: 0x72952A93,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E280: &[RomEntry] = &[RomEntry {
    name: "317-0110.key",
    size: 0x2000,
    crc32: 0xCD517DC6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R87: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E279 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E280 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E264 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E265 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E266 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL87: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_GOLDNAXE1: RomSetDesc = RomSetDesc {
    shortname: "goldnaxe1",
    parent: Some("goldnaxe"),
    bios: None,
    description: "Golden Axe (set 1, World) (FD1094 317-0110)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R87,
};
static LAY_GOLDNAXE1: SetRomLayout = SetRomLayout { shortname: "goldnaxe1", regions: RL87 };
static E281: &[RomEntry] = &[
    RomEntry {
        name: "epr-11239.a7",
        size: 0x20000,
        crc32: 0xE5ABFED7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11238.a5",
        size: 0x20000,
        crc32: 0x25180124,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E282: &[RomEntry] = &[
    RomEntry {
        name: "mpr-11241.a14",
        size: 0x20000,
        crc32: 0xFC586A86,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11166.b14",
        size: 0x20000,
        crc32: 0xAEAAA9D8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11242.a15",
        size: 0x20000,
        crc32: 0x7715A742,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11167.b15",
        size: 0x20000,
        crc32: 0x63A82AFA,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11243.a16",
        size: 0x20000,
        crc32: 0xF30CD5FD,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11168.b16",
        size: 0x20000,
        crc32: 0x5B8494A8,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static E283: &[RomEntry] = &[
    RomEntry {
        name: "mpr-11158.b1",
        size: 0x20000,
        crc32: 0xFC098A13,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11162.b5",
        size: 0x20000,
        crc32: 0x5DB934A8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11159.b2",
        size: 0x20000,
        crc32: 0x1F27EE74,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11163.b6",
        size: 0x20000,
        crc32: 0x8A6A5CF1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11160.b3",
        size: 0x20000,
        crc32: 0xC0B2BA82,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11164.b7",
        size: 0x20000,
        crc32: 0xD6C7917B,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11161.b4",
        size: 0x20000,
        crc32: 0x35C9E44B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11165.b8",
        size: 0x20000,
        crc32: 0x57E8F9D2,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static O51: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x60001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0x60000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x90000, dst_off: 0xA0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xB0000, dst_off: 0xA0000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xD0000, dst_off: 0xE0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xC0000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xF0000, dst_off: 0xE0000, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E284: &[RomEntry] = &[
    RomEntry {
        name: "epr-11240.a10",
        size: 0x8000,
        crc32: 0x96A12D9D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11244.a11",
        size: 0x20000,
        crc32: 0x4191C03D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11245.a12",
        size: 0x20000,
        crc32: 0xA4D53F7B,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R88: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E281 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E282 },
    RomRegionDesc { name: "sprites", total_size: 0x100000, fill_byte: 0x00, entries: E283 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E284 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL88: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O51 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_HWCHAMP: RomSetDesc = RomSetDesc {
    shortname: "hwchamp",
    parent: None,
    bios: None,
    description: "Heavyweight Champ (set 1)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: true,
    regions: R88,
};
static LAY_HWCHAMP: SetRomLayout = SetRomLayout { shortname: "hwchamp", regions: RL88 };
static E285: &[RomEntry] = &[
    RomEntry {
        name: "epr-11239.a7",
        size: 0x20000,
        crc32: 0x42D59E4B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11238.a5",
        size: 0x20000,
        crc32: 0x25180124,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R89: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E285 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E282 },
    RomRegionDesc { name: "sprites", total_size: 0x100000, fill_byte: 0x00, entries: E283 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E284 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL89: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O51 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_HWCHAMPA: RomSetDesc = RomSetDesc {
    shortname: "hwchampa",
    parent: Some("hwchamp"),
    bios: None,
    description: "Heavyweight Champ (set 2)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: true,
    regions: R89,
};
static LAY_HWCHAMPA: SetRomLayout = SetRomLayout { shortname: "hwchampa", regions: RL89 };
static E286: &[RomEntry] = &[
    RomEntry {
        name: "epr-11152.a7",
        size: 0x20000,
        crc32: 0x8AB0CE62,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11153.a5",
        size: 0x20000,
        crc32: 0x84A743DE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E287: &[RomEntry] = &[RomEntry {
    name: "317-0046.key",
    size: 0x2000,
    crc32: 0x488B3F8B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E288: &[RomEntry] = &[
    RomEntry {
        name: "epr-11202.a14",
        size: 0x20000,
        crc32: 0x7C94EDE3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11213.b14",
        size: 0x20000,
        crc32: 0xAEAAA9D8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11203.a15",
        size: 0x20000,
        crc32: 0x327754F7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11214.b15",
        size: 0x20000,
        crc32: 0x63A82AFA,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11204.a16",
        size: 0x20000,
        crc32: 0xDFC4CD33,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11215.b16",
        size: 0x20000,
        crc32: 0x5B8494A8,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static E289: &[RomEntry] = &[
    RomEntry {
        name: "epr-11205.b1",
        size: 0x20000,
        crc32: 0xFC098A13,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11209.b5",
        size: 0x20000,
        crc32: 0x5DB934A8,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11206.b2",
        size: 0x20000,
        crc32: 0x1F27EE74,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11210.b6",
        size: 0x20000,
        crc32: 0x8A6A5CF1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11207.b3",
        size: 0x20000,
        crc32: 0xC0B2BA82,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11211.b7",
        size: 0x20000,
        crc32: 0xD6C7917B,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11208.b4",
        size: 0x20000,
        crc32: 0x35C9E44B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11212.b8",
        size: 0x20000,
        crc32: 0x57E8F9D2,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static E290: &[RomEntry] = &[
    RomEntry {
        name: "epr-11154.a10",
        size: 0x8000,
        crc32: 0x65791275,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11200.a11",
        size: 0x20000,
        crc32: 0x5C41A68A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11201.a12",
        size: 0x20000,
        crc32: 0x9A993120,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R90: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E286 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E287 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E288 },
    RomRegionDesc { name: "sprites", total_size: 0x100000, fill_byte: 0x00, entries: E289 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E290 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL90: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O51 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_HWCHAMPJ: RomSetDesc = RomSetDesc {
    shortname: "hwchampj",
    parent: Some("hwchamp"),
    bios: None,
    description: "Heavyweight Champ (Japan) (FD1094 317-0046)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: true,
    regions: R90,
};
static LAY_HWCHAMPJ: SetRomLayout = SetRomLayout { shortname: "hwchampj", regions: RL90 };
static E291: &[RomEntry] = &[
    RomEntry {
        name: "epr-13000.a2",
        size: 0x40000,
        crc32: 0x2E0E21EC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12999.a1",
        size: 0x40000,
        crc32: 0xFD213D28,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E292: &[RomEntry] = &[RomEntry {
    name: "317-0143.key",
    size: 0x2000,
    crc32: 0xFBA2E8DA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E293: &[RomEntry] = &[
    RomEntry {
        name: "epr-13011.b11",
        size: 0x40000,
        crc32: 0x1CB871FC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13012.b12",
        size: 0x40000,
        crc32: 0xB75E6821,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13013.b13",
        size: 0x40000,
        crc32: 0xF1944A3C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E294: &[RomEntry] = &[
    RomEntry {
        name: "epr-13003.b1",
        size: 0x40000,
        crc32: 0x21424151,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13006.b4",
        size: 0x40000,
        crc32: 0x2E9AFD2F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13004.b2",
        size: 0x40000,
        crc32: 0x0AA09DD3,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13007.b5",
        size: 0x40000,
        crc32: 0x55C8605B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13005.b3",
        size: 0x40000,
        crc32: 0xC899C810,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13008.b6",
        size: 0x40000,
        crc32: 0xB3D46DFC,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13009.b7",
        size: 0x40000,
        crc32: 0x126D2E37,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13010.b8",
        size: 0x40000,
        crc32: 0xDF37C567,
        offset: 0x1C0000,
        flags: RomFlags::NONE,
    },
];
static O52: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x140001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0x140000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x180001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x160000, dst_off: 0x180000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0xC0001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1A0000, dst_off: 0x1C0001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1C0000, dst_off: 0xC0000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1E0000, dst_off: 0x1C0000, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E295: &[RomEntry] = &[
    RomEntry {
        name: "epr-13002.a13",
        size: 0x8000,
        crc32: 0x1B6E1515,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13001.a11",
        size: 0x40000,
        crc32: 0xE8CACE8C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R91: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E291 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E292 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E293 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E294 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E295 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL91: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O52 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O47 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_MVP: RomSetDesc = RomSetDesc {
    shortname: "mvp",
    parent: None,
    bios: None,
    description: "MVP (set 2, US) (FD1094 317-0143)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R91,
};
static LAY_MVP: SetRomLayout = SetRomLayout { shortname: "mvp", regions: RL91 };
static E296: &[RomEntry] = &[
    RomEntry {
        name: "epr-12967.a7",
        size: 0x20000,
        crc32: 0xE53AC137,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12965.a5",
        size: 0x20000,
        crc32: 0x4266CB9E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12968.a8",
        size: 0x20000,
        crc32: 0x91C772AC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12966.a6",
        size: 0x20000,
        crc32: 0x39365A79,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E297: &[RomEntry] = &[RomEntry {
    name: "317-0142.key",
    size: 0x2000,
    crc32: 0x90468045,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E298: &[RomEntry] = &[
    RomEntry {
        name: "epr-12971.a14",
        size: 0x20000,
        crc32: 0x245DCD1F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12983.b14",
        size: 0x20000,
        crc32: 0xF3570FC9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12972.a15",
        size: 0x20000,
        crc32: 0xFF7C4278,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12984.b15",
        size: 0x20000,
        crc32: 0xD37D1876,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12973.a16",
        size: 0x20000,
        crc32: 0x8DC9B9EA,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12985.b16",
        size: 0x20000,
        crc32: 0xE3F33A8A,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static E299: &[RomEntry] = &[
    RomEntry {
        name: "epr-12977.b5",
        size: 0x20000,
        crc32: 0xB9EB9762,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12974.b1",
        size: 0x20000,
        crc32: 0xE1DA5597,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12978.b6",
        size: 0x20000,
        crc32: 0x014B5442,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12975.b2",
        size: 0x20000,
        crc32: 0x364D51D1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12979.b7",
        size: 0x20000,
        crc32: 0x20F603F8,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12976.b3",
        size: 0x20000,
        crc32: 0x43B549C0,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12962.a1",
        size: 0x20000,
        crc32: 0x9B678DA3,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12980.b10",
        size: 0x20000,
        crc32: 0x883B792A,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12963.a2",
        size: 0x20000,
        crc32: 0x8870F95A,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12981.b11",
        size: 0x20000,
        crc32: 0x48636CB0,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12964.a3",
        size: 0x20000,
        crc32: 0xF9148C5D,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12982.b12",
        size: 0x20000,
        crc32: 0xC4453292,
        offset: 0x160000,
        flags: RomFlags::NONE,
    },
];
static E300: &[RomEntry] = &[
    RomEntry {
        name: "epr-12969.a10",
        size: 0x8000,
        crc32: 0xEC621893,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12970.a11",
        size: 0x20000,
        crc32: 0x8F7D7657,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R92: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E296 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E297 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E298 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E299 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E300 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL92: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_MVPJ: RomSetDesc = RomSetDesc {
    shortname: "mvpj",
    parent: Some("mvp"),
    bios: None,
    description: "MVP (set 1, Japan) (FD1094 317-0142)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R92,
};
static LAY_MVPJ: SetRomLayout = SetRomLayout { shortname: "mvpj", regions: RL92 };
static E301: &[RomEntry] = &[
    RomEntry {
        name: "epr-11871.a4",
        size: 0x10000,
        crc32: 0x0F9CCEA5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11870.a1",
        size: 0x10000,
        crc32: 0xDF43EBCF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E302: &[RomEntry] = &[RomEntry {
    name: "317-0080.key",
    size: 0x2000,
    crc32: 0x222D016F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E303: &[RomEntry] = &[
    RomEntry {
        name: "opr-11854.b9",
        size: 0x10000,
        crc32: 0xD31C0B6C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11855.b10",
        size: 0x10000,
        crc32: 0xB78762B4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11856.b11",
        size: 0x10000,
        crc32: 0xEA49F666,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E304: &[RomEntry] = &[
    RomEntry {
        name: "opr-11862.b1",
        size: 0x10000,
        crc32: 0xB6E94727,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11865.b5",
        size: 0x10000,
        crc32: 0x17E8D5D5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11863.b2",
        size: 0x10000,
        crc32: 0x3E670098,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11866.b6",
        size: 0x10000,
        crc32: 0x50EB71CC,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11864.b3",
        size: 0x10000,
        crc32: 0x05733CA8,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11867.b7",
        size: 0x10000,
        crc32: 0x81E49697,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static O53: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E305: &[RomEntry] = &[
    RomEntry {
        name: "epr-11857.a7",
        size: 0x8000,
        crc32: 0x789EDC06,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11858.a8",
        size: 0x8000,
        crc32: 0x08AB0018,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11859.a9",
        size: 0x8000,
        crc32: 0x8673E01B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11860.a10",
        size: 0x8000,
        crc32: 0x10263746,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11861.a11",
        size: 0x8000,
        crc32: 0x38B54A71,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R93: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E301 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E302 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E303 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E304 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E305 },
];
static RL93: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
];
static SET_PASSSHT: RomSetDesc = RomSetDesc {
    shortname: "passsht",
    parent: None,
    bios: None,
    description: "Passing Shot (World, 2 Players) (FD1094 317-0080)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R93,
};
static LAY_PASSSHT: SetRomLayout = SetRomLayout { shortname: "passsht", regions: RL93 };
static E306: &[RomEntry] = &[
    RomEntry { name: "8.a4", size: 0x10000, crc32: 0xB84DC139, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5.a1",
        size: 0x10000,
        crc32: 0xEFFE29DF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E307: &[RomEntry] = &[RomEntry {
    name: "317-0074.key",
    size: 0x2000,
    crc32: 0x71BD232D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R94: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E306 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E307 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E303 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E304 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E305 },
];
static RL94: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
];
static SET_PASSSHTA: RomSetDesc = RomSetDesc {
    shortname: "passshta",
    parent: Some("passsht"),
    bios: None,
    description: "Passing Shot (World, 4 Players) (FD1094 317-0074)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R94,
};
static LAY_PASSSHTA: SetRomLayout = SetRomLayout { shortname: "passshta", regions: RL94 };
static E308: &[RomEntry] = &[
    RomEntry {
        name: "epr-11853.a4",
        size: 0x10000,
        crc32: 0xFAB337E7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11852.a1",
        size: 0x10000,
        crc32: 0x892A81FC,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E309: &[RomEntry] = &[RomEntry {
    name: "317-0070.key",
    size: 0x2000,
    crc32: 0x5D0308AA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R95: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E308 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E309 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E303 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E304 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E305 },
];
static RL95: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
];
static SET_PASSSHTJ: RomSetDesc = RomSetDesc {
    shortname: "passshtj",
    parent: Some("passsht"),
    bios: None,
    description: "Passing Shot (Japan, 4 Players) (FD1094 317-0070)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R95,
};
static LAY_PASSSHTJ: SetRomLayout = SetRomLayout { shortname: "passshtj", regions: RL95 };
static E310: &[RomEntry] = &[
    RomEntry {
        name: "a4_56f6.a4",
        size: 0x10000,
        crc32: 0x7116DCE6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a1_478b.a1",
        size: 0x10000,
        crc32: 0x37BEB770,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E311: &[RomEntry] = &[
    RomEntry {
        name: "epr-b-9.b9",
        size: 0x10000,
        crc32: 0x9A55CD88,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-b-10.b10",
        size: 0x10000,
        crc32: 0xFC13CA35,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-b-11.b11",
        size: 0x10000,
        crc32: 0x1503C203,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E312: &[RomEntry] = &[
    RomEntry {
        name: "epr-b-1.b1",
        size: 0x10000,
        crc32: 0xB18BFCCF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-b-5.b5",
        size: 0x10000,
        crc32: 0x3481A8E8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-b-2.b2",
        size: 0x10000,
        crc32: 0x61A996C0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-b-6.b6",
        size: 0x10000,
        crc32: 0x2116BCB1,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-b-3.b3",
        size: 0x10000,
        crc32: 0x69A2E109,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-b-7.b7",
        size: 0x10000,
        crc32: 0xCCF6B09F,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-b-4.b4",
        size: 0x10000,
        crc32: 0xBDF63CD2,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-b-8.b8",
        size: 0x10000,
        crc32: 0x88A90641,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E313: &[RomEntry] = &[
    RomEntry {
        name: "epr-a-7.a7",
        size: 0x8000,
        crc32: 0x9E1B81C6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-a-8.a8",
        size: 0x8000,
        crc32: 0x08AB0018,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-a-9.a9",
        size: 0x8000,
        crc32: 0x8673E01B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-a-10.a10",
        size: 0x8000,
        crc32: 0x10263746,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-a-11.a11",
        size: 0x8000,
        crc32: 0x38B54A71,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E314: &[RomEntry] = &[RomEntry {
    name: "mc-8123b_center_court.key",
    size: 0x2000,
    crc32: 0x2BE5C90B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R96: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E310 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E311 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E312 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E313 },
    RomRegionDesc { name: "soundcpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E314 },
];
static RL96: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "soundcpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_CENCOURT: RomSetDesc = RomSetDesc {
    shortname: "cencourt",
    parent: Some("passsht"),
    bios: None,
    description: "Center Court (World, 4 Players, prototype) (MC-8123B)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R96,
};
static LAY_CENCOURT: SetRomLayout = SetRomLayout { shortname: "cencourt", regions: RL96 };
static E315: &[RomEntry] = &[
    RomEntry {
        name: "epr-14612.a7",
        size: 0x20000,
        crc32: 0xA1B331EC,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "epr-14610.a5",
        size: 0x20000,
        crc32: 0xCD4F2C50,
        offset: 0x20000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "epr-14613.a8",
        size: 0x20000,
        crc32: 0x0659DF4C,
        offset: 0x40000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "epr-14611.a6",
        size: 0x20000,
        crc32: 0xD9E6F80B,
        offset: 0x60000,
        flags: RomFlags::BAD_DUMP,
    },
];
static E316: &[RomEntry] = &[
    RomEntry {
        name: "epr-14616.a14",
        size: 0x20000,
        crc32: 0x46D30368,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14625.b14",
        size: 0x20000,
        crc32: 0xABFB80FE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14617.a15",
        size: 0x20000,
        crc32: 0x884E40F9,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14626.b15",
        size: 0x20000,
        crc32: 0x4EF55846,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14618.a16",
        size: 0x20000,
        crc32: 0x00EB260E,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14627.b16",
        size: 0x20000,
        crc32: 0x961E5F82,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static E317: &[RomEntry] = &[
    RomEntry {
        name: "epr-14619.b1",
        size: 0x40000,
        crc32: 0x6F2B5EF7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14622.b5",
        size: 0x40000,
        crc32: 0x7CA7E40D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14620.b2",
        size: 0x40000,
        crc32: 0x66183333,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14623.b6",
        size: 0x40000,
        crc32: 0x98630049,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14621.b3",
        size: 0x40000,
        crc32: 0xC0F2820E,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14624.b7",
        size: 0x40000,
        crc32: 0xD1A68448,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
];
static E318: &[RomEntry] = &[
    RomEntry {
        name: "epr-14614.a10",
        size: 0x10000,
        crc32: 0xC65CC69A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14615.a11",
        size: 0x20000,
        crc32: 0x46653DB1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static O54: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x20000, mode: ChunkMode::Linear },
];
static R97: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E315 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E316 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E317 },
    RomRegionDesc { name: "soundcpu", total_size: 0x30000, fill_byte: 0x00, entries: E318 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL97: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O54 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_RIOTCITY: RomSetDesc = RomSetDesc {
    shortname: "riotcity",
    parent: None,
    bios: None,
    description: "Riot City (Japan)",
    year: "1991",
    manufacturer: "Sega / Westone",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R97,
};
static LAY_RIOTCITY: SetRomLayout = SetRomLayout { shortname: "riotcity", regions: RL97 };
static E319: &[RomEntry] = &[
    RomEntry {
        name: "epr-13348a.a7",
        size: 0x10000,
        crc32: 0x64F6ADA9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13347a.a5",
        size: 0x10000,
        crc32: 0xFADE1F50,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E320: &[RomEntry] = &[RomEntry {
    name: "317-5023a.key",
    size: 0x2000,
    crc32: 0x5E372B89,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E321: &[RomEntry] = &[
    RomEntry {
        name: "opr-13351.a14",
        size: 0x20000,
        crc32: 0xA68A4E6D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13352.a15",
        size: 0x20000,
        crc32: 0x5E5531E4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13353.a16",
        size: 0x20000,
        crc32: 0x6D23DFD8,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E322: &[RomEntry] = &[
    RomEntry {
        name: "opr-13354.b1",
        size: 0x20000,
        crc32: 0xF07AAD99,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13356.b5",
        size: 0x20000,
        crc32: 0x5498290B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13355.b2",
        size: 0x20000,
        crc32: 0x67890019,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13357.b6",
        size: 0x20000,
        crc32: 0xF9E7CF03,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E323: &[RomEntry] = &[
    RomEntry {
        name: "epr-13349.a10",
        size: 0x8000,
        crc32: 0xB83183F8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-13350.a11",
        size: 0x20000,
        crc32: 0x3C59A658,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R98: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E319 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E320 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E321 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E322 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E323 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL98: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_RYUKYU: RomSetDesc = RomSetDesc {
    shortname: "ryukyu",
    parent: None,
    bios: None,
    description: "RyuKyu (Rev A, Japan) (FD1094 317-5023A)",
    year: "1990",
    manufacturer: "Success / Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R98,
};
static LAY_RYUKYU: SetRomLayout = SetRomLayout { shortname: "ryukyu", regions: RL98 };
static E324: &[RomEntry] = &[
    RomEntry {
        name: "epr-13348.a7",
        size: 0x10000,
        crc32: 0x5F0E0C86,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13347.a5",
        size: 0x10000,
        crc32: 0x398031FA,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E325: &[RomEntry] = &[RomEntry {
    name: "317-5023.key",
    size: 0x2000,
    crc32: 0x43704331,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R99: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E324 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E325 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E321 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E322 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E323 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL99: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_RYUKYUA: RomSetDesc = RomSetDesc {
    shortname: "ryukyua",
    parent: Some("ryukyu"),
    bios: None,
    description: "RyuKyu (Japan) (FD1094 317-5023)",
    year: "1990",
    manufacturer: "Success / Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R99,
};
static LAY_RYUKYUA: SetRomLayout = SetRomLayout { shortname: "ryukyua", regions: RL99 };
static E326: &[RomEntry] = &[
    RomEntry {
        name: "epr-10917a.a4",
        size: 0x8000,
        crc32: 0xD91AC47C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10915.a1",
        size: 0x8000,
        crc32: 0x7344C510,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10918a.a5",
        size: 0x8000,
        crc32: 0xE41BEFCD,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10916a.a2",
        size: 0x8000,
        crc32: 0x7F58BA12,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10829.a6",
        size: 0x8000,
        crc32: 0xA431AB08,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10826.a3",
        size: 0x8000,
        crc32: 0x2ED8E4B7,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E327: &[RomEntry] = &[
    RomEntry {
        name: "10919.b9",
        size: 0x10000,
        crc32: 0x23B88F82,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10920.b10",
        size: 0x10000,
        crc32: 0x22B1FB4C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10921.b11",
        size: 0x10000,
        crc32: 0x7788F55D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E328: &[RomEntry] = &[
    RomEntry {
        name: "10760.b1",
        size: 0x10000,
        crc32: 0x70DE327B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10763.b5",
        size: 0x10000,
        crc32: 0x99EC5CB5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10761.b2",
        size: 0x10000,
        crc32: 0x4E80F80D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10764.b6",
        size: 0x10000,
        crc32: 0x602DA5D5,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10762.b3",
        size: 0x10000,
        crc32: 0x464B5F78,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10765.b7",
        size: 0x10000,
        crc32: 0x0A73A057,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E329: &[RomEntry] = &[RomEntry {
    name: "10775.a7",
    size: 0x8000,
    crc32: 0x4CBD55A8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E330: &[RomEntry] = &[RomEntry {
    name: "317-0028.key",
    size: 0x2000,
    crc32: 0x1514662F,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static R100: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E326 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E327 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E328 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E329 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E330 },
];
static RL100: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_DEFENSE: RomSetDesc = RomSetDesc {
    shortname: "defense",
    parent: Some("sdi"),
    bios: None,
    description: "Defense (System 16B, FD1089A 317-0028)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R100,
};
static LAY_DEFENSE: SetRomLayout = SetRomLayout { shortname: "defense", regions: RL100 };
static E331: &[RomEntry] = &[
    RomEntry {
        name: "epr-10986a.a4",
        size: 0x8000,
        crc32: 0x3E136215,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10984a.a1",
        size: 0x8000,
        crc32: 0x44BF3CF5,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10987a.a5",
        size: 0x8000,
        crc32: 0xCFD79404,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10985a.a2",
        size: 0x8000,
        crc32: 0x1C21A03F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10829.a6",
        size: 0x8000,
        crc32: 0xA431AB08,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10826.a3",
        size: 0x8000,
        crc32: 0x2ED8E4B7,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E332: &[RomEntry] = &[
    RomEntry {
        name: "epr-10772.b9",
        size: 0x10000,
        crc32: 0x182B6301,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10773.b10",
        size: 0x10000,
        crc32: 0x8F7129A2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10774.b11",
        size: 0x10000,
        crc32: 0x4409411F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R101: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E331 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E332 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E328 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E329 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E330 },
];
static RL101: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_SDIB: RomSetDesc = RomSetDesc {
    shortname: "sdib",
    parent: Some("sdi"),
    bios: None,
    description: "SDI - Strategic Defense Initiative (System 16B, FD1089A 317-0028)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R101,
};
static LAY_SDIB: SetRomLayout = SetRomLayout { shortname: "sdib", regions: RL101 };
static E333: &[RomEntry] = &[
    RomEntry {
        name: "a4.rom",
        size: 0x8000,
        crc32: 0xF2C41DD6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a1.rom",
        size: 0x8000,
        crc32: 0xA9F816EF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a5.rom",
        size: 0x8000,
        crc32: 0x7952E27E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2.rom",
        size: 0x8000,
        crc32: 0x369AF326,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a6.rom",
        size: 0x8000,
        crc32: 0x8EE2C287,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a3.rom",
        size: 0x8000,
        crc32: 0x193E4231,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E334: &[RomEntry] = &[
    RomEntry {
        name: "b1.rom",
        size: 0x10000,
        crc32: 0x30E2C50A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b5.rom",
        size: 0x10000,
        crc32: 0x794E3E8B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b2.rom",
        size: 0x10000,
        crc32: 0x6A8B3FD0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10764.b6",
        size: 0x10000,
        crc32: 0x602DA5D5,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3.rom",
        size: 0x10000,
        crc32: 0xB9DE3AEB,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10765.b7",
        size: 0x10000,
        crc32: 0x0A73A057,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E335: &[RomEntry] = &[RomEntry {
    name: "a7.rom",
    size: 0x8000,
    crc32: 0x793F9F7F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R102: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E333 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E332 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E334 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E335 },
];
static RL102: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_SDIBL: RomSetDesc = RomSetDesc {
    shortname: "sdibl",
    parent: Some("sdi"),
    bios: None,
    description: "SDI - Strategic Defense Initiative (bootleg, original hardware)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R102,
};
static LAY_SDIBL: SetRomLayout = SetRomLayout { shortname: "sdibl", regions: RL102 };
static E336: &[RomEntry] = &[
    RomEntry {
        name: "epr-11360.a7",
        size: 0x20000,
        crc32: 0xB1F67AB9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11359.a5",
        size: 0x20000,
        crc32: 0x0F0306E1,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E337: &[RomEntry] = &[
    RomEntry {
        name: "mpr-11363.a14",
        size: 0x20000,
        crc32: 0x40914168,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11364.a15",
        size: 0x20000,
        crc32: 0xE63649A4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11365.a16",
        size: 0x20000,
        crc32: 0x1EF55D20,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E338: &[RomEntry] = &[
    RomEntry {
        name: "mpr-11366.b1",
        size: 0x20000,
        crc32: 0x319EDE73,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11368.b5",
        size: 0x20000,
        crc32: 0x0377D7CE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11367.b2",
        size: 0x20000,
        crc32: 0x1D06C5C7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11369.b6",
        size: 0x20000,
        crc32: 0xD751D2A2,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E339: &[RomEntry] = &[
    RomEntry {
        name: "epr-11361.a10",
        size: 0x8000,
        crc32: 0x1F47EBCB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11362.a11",
        size: 0x20000,
        crc32: 0x256AF749,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R103: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E336 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E337 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E338 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E339 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL103: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_SHINOBI6: RomSetDesc = RomSetDesc {
    shortname: "shinobi6",
    parent: Some("shinobi"),
    bios: None,
    description: "Shinobi (set 6, System 16B) (unprotected)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R103,
};
static LAY_SHINOBI6: SetRomLayout = SetRomLayout { shortname: "shinobi6", regions: RL103 };
static E340: &[RomEntry] = &[
    RomEntry {
        name: "epr-11299.a4",
        size: 0x10000,
        crc32: 0xB930399D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11298.a1",
        size: 0x10000,
        crc32: 0x343F4C46,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11283.a5",
        size: 0x10000,
        crc32: 0x9D46E707,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11281.a2",
        size: 0x10000,
        crc32: 0x7961D07E,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E341: &[RomEntry] = &[
    RomEntry {
        name: "opr-11284.b9",
        size: 0x10000,
        crc32: 0x5F62E163,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11285.b10",
        size: 0x10000,
        crc32: 0x75F8FBC9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11286.b11",
        size: 0x10000,
        crc32: 0x06508BB9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E342: &[RomEntry] = &[
    RomEntry {
        name: "opr-11290.b1",
        size: 0x10000,
        crc32: 0x611F413A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11294.b5",
        size: 0x10000,
        crc32: 0x5EB00FC1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11291.b2",
        size: 0x10000,
        crc32: 0x3C0797C0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11295.b6",
        size: 0x10000,
        crc32: 0x25307EF8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11292.b3",
        size: 0x10000,
        crc32: 0xC29AC34E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11296.b7",
        size: 0x10000,
        crc32: 0x04A437F8,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11293.b4",
        size: 0x10000,
        crc32: 0x41F41063,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11297.b8",
        size: 0x10000,
        crc32: 0xB6E1FD72,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E343: &[RomEntry] = &[
    RomEntry {
        name: "epr-11287.a7",
        size: 0x8000,
        crc32: 0xE8CCCD42,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11288.a8",
        size: 0x8000,
        crc32: 0xC8DF8460,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11289.a9",
        size: 0x8000,
        crc32: 0xE5A4CF30,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static O55: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Linear },
];
static R104: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E340 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E341 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E342 },
    RomRegionDesc { name: "soundcpu", total_size: 0x18000, fill_byte: 0x00, entries: E343 },
];
static RL104: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O55 },
];
static SET_SHINOBI5: RomSetDesc = RomSetDesc {
    shortname: "shinobi5",
    parent: Some("shinobi"),
    bios: None,
    description: "Shinobi (set 5, System 16B) (unprotected)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R104,
};
static LAY_SHINOBI5: SetRomLayout = SetRomLayout { shortname: "shinobi5", regions: RL104 };
static E344: &[RomEntry] = &[
    RomEntry {
        name: "epr-11377.a10",
        size: 0x8000,
        crc32: 0x0FB6AF34,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-11362.a11",
        size: 0x20000,
        crc32: 0x256AF749,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E345: &[RomEntry] = &[RomEntry {
    name: "317-0054.key",
    size: 0x2000,
    crc32: 0x39FD4535,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R105: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E336 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E337 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E338 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E344 },
    RomRegionDesc { name: "soundcpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E345 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL105: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "soundcpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_SHINOBI4: RomSetDesc = RomSetDesc {
    shortname: "shinobi4",
    parent: Some("shinobi"),
    bios: None,
    description: "Shinobi (set 4, System 16B) (MC-8123B 317-0054)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R105,
};
static LAY_SHINOBI4: SetRomLayout = SetRomLayout { shortname: "shinobi4", regions: RL105 };
static E346: &[RomEntry] = &[
    RomEntry {
        name: "epr-11372.a7",
        size: 0x8000,
        crc32: 0x0824269A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11288.a8",
        size: 0x8000,
        crc32: 0xC8DF8460,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11289.a9",
        size: 0x8000,
        crc32: 0xE5A4CF30,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R106: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E340 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E341 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E342 },
    RomRegionDesc { name: "soundcpu", total_size: 0x18000, fill_byte: 0x00, entries: E346 },
    RomRegionDesc { name: "soundcpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E345 },
];
static RL106: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O55 },
    RegionLayout { name: "soundcpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_SHINOBI3: RomSetDesc = RomSetDesc {
    shortname: "shinobi3",
    parent: Some("shinobi"),
    bios: None,
    description: "Shinobi (set 3, System 16B) (MC-8123B 317-0054)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R106,
};
static LAY_SHINOBI3: SetRomLayout = SetRomLayout { shortname: "shinobi3", regions: RL106 };
static E347: &[RomEntry] = &[
    RomEntry {
        name: "epr-11282.a4",
        size: 0x10000,
        crc32: 0x5F2E5524,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11280.a1",
        size: 0x10000,
        crc32: 0xBDFE5C38,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11283.a5",
        size: 0x10000,
        crc32: 0x9D46E707,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11281.a2",
        size: 0x10000,
        crc32: 0x7961D07E,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E348: &[RomEntry] = &[RomEntry {
    name: "317-0049.key",
    size: 0x2000,
    crc32: 0x8FAC824F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E349: &[RomEntry] = &[
    RomEntry {
        name: "epr-11284.b9",
        size: 0x10000,
        crc32: 0x5F62E163,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11285.b10",
        size: 0x10000,
        crc32: 0x75F8FBC9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11286.b11",
        size: 0x10000,
        crc32: 0x06508BB9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E350: &[RomEntry] = &[
    RomEntry {
        name: "epr-11290.b1",
        size: 0x10000,
        crc32: 0x611F413A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11294.b5",
        size: 0x10000,
        crc32: 0x5EB00FC1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11291.b2",
        size: 0x10000,
        crc32: 0x3C0797C0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11295.b6",
        size: 0x10000,
        crc32: 0x25307EF8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11292.b3",
        size: 0x10000,
        crc32: 0xC29AC34E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11296.b7",
        size: 0x10000,
        crc32: 0x04A437F8,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11293.b4",
        size: 0x10000,
        crc32: 0x41F41063,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11297.b8",
        size: 0x10000,
        crc32: 0xB6E1FD72,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static R107: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E347 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E348 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E349 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E350 },
    RomRegionDesc { name: "soundcpu", total_size: 0x18000, fill_byte: 0x00, entries: E343 },
];
static RL107: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O55 },
];
static SET_SHINOBI2: RomSetDesc = RomSetDesc {
    shortname: "shinobi2",
    parent: Some("shinobi"),
    bios: None,
    description: "Shinobi (set 2, System 16B) (FD1094 317-0049)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R107,
};
static LAY_SHINOBI2: SetRomLayout = SetRomLayout { shortname: "shinobi2", regions: RL107 };
static E351: &[RomEntry] = &[
    RomEntry {
        name: "epr-11342.a4",
        size: 0x10000,
        crc32: 0x454693F1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11340.a1",
        size: 0x10000,
        crc32: 0x03BA3FED,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11343.a5",
        size: 0x10000,
        crc32: 0xEDFEB7D4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11341.a2",
        size: 0x10000,
        crc32: 0x0338F771,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E352: &[RomEntry] = &[RomEntry {
    name: "317-0053.key",
    size: 0x2000,
    crc32: 0x91C80C88,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E353: &[RomEntry] = &[
    RomEntry {
        name: "opr-11344.b9",
        size: 0x10000,
        crc32: 0x59A9F940,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11345.b10",
        size: 0x10000,
        crc32: 0xB44C068B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11346.b11",
        size: 0x10000,
        crc32: 0xE5ADA66C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E354: &[RomEntry] = &[
    RomEntry {
        name: "opr-11350.b1",
        size: 0x10000,
        crc32: 0x525BA1DF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11354.b5",
        size: 0x10000,
        crc32: 0x793FA3AC,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11351.b2",
        size: 0x10000,
        crc32: 0x63B1F1CA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11355.b6",
        size: 0x10000,
        crc32: 0xFE0FA332,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11352.b3",
        size: 0x10000,
        crc32: 0x047FA4B0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11356.b7",
        size: 0x10000,
        crc32: 0xAEA3C39D,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11353.b4",
        size: 0x10000,
        crc32: 0x4E0791F8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-11357.b8",
        size: 0x10000,
        crc32: 0xA7C5EA41,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E355: &[RomEntry] = &[
    RomEntry {
        name: "epr-11347.a7",
        size: 0x8000,
        crc32: 0xB41F0CED,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11348.a8",
        size: 0x8000,
        crc32: 0x89924588,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11349.a9",
        size: 0x8000,
        crc32: 0x8E4B6204,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R108: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E351 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E352 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E353 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E354 },
    RomRegionDesc { name: "soundcpu", total_size: 0x18000, fill_byte: 0x00, entries: E355 },
];
static RL108: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O55 },
];
static SET_SONICBOM: RomSetDesc = RomSetDesc {
    shortname: "sonicbom",
    parent: None,
    bios: None,
    description: "Sonic Boom (FD1094 317-0053)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R108,
};
static LAY_SONICBOM: SetRomLayout = SetRomLayout { shortname: "sonicbom", regions: RL108 };
static E356: &[RomEntry] = &[
    RomEntry {
        name: "epr-12256.a4",
        size: 0x8000,
        crc32: 0x5987EE1B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12253.a1",
        size: 0x8000,
        crc32: 0x26A822DF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12257.a5",
        size: 0x8000,
        crc32: 0x3A2ACC3F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12254.a2",
        size: 0x8000,
        crc32: 0x7E908217,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static E357: &[RomEntry] = &[
    RomEntry {
        name: "epr-12224-95.b9",
        size: 0x8000,
        crc32: 0xEAC17BA1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12225-94.b10",
        size: 0x8000,
        crc32: 0x2310FC98,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12226-93.b11",
        size: 0x8000,
        crc32: 0x210E6999,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E358: &[RomEntry] = &[
    RomEntry {
        name: "epr-12232-10.b1",
        size: 0x10000,
        crc32: 0x0ADEC62B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12236-11.b5",
        size: 0x10000,
        crc32: 0x286B9AF8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12233-17.b2",
        size: 0x10000,
        crc32: 0x3E45969C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12237-18.b6",
        size: 0x10000,
        crc32: 0xE5058E96,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12234-23.b3",
        size: 0x10000,
        crc32: 0x8C8D54EF,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12238-24.b7",
        size: 0x10000,
        crc32: 0x7ADA3304,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12235-29.b4",
        size: 0x10000,
        crc32: 0xFA45D511,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12239-30.b8",
        size: 0x10000,
        crc32: 0x91F70C8B,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E359: &[RomEntry] = &[
    RomEntry {
        name: "epr-12244.a7",
        size: 0x8000,
        crc32: 0xCB2A47E5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12245.a8",
        size: 0x8000,
        crc32: 0x66164134,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12246.a9",
        size: 0x8000,
        crc32: 0xF1242582,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12247.a10",
        size: 0x8000,
        crc32: 0xEF8A64C6,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12248.a11",
        size: 0x8000,
        crc32: 0xD1EABDAB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R109: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E356 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E357 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E358 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E359 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E113 },
];
static RL109: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O19 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_SJRYUKO: RomSetDesc = RomSetDesc {
    shortname: "sjryuko",
    parent: None,
    bios: None,
    description: "Sukeban Jansi Ryuko (set 2, System 16B, FD1089B 317-5021)",
    year: "1988",
    manufacturer: "White Board",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R109,
};
static LAY_SJRYUKO: SetRomLayout = SetRomLayout { shortname: "sjryuko", regions: RL109 };
static E360: &[RomEntry] = &[
    RomEntry {
        name: "epr-11133.a4",
        size: 0x10000,
        crc32: 0xEED72F37,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11130.a1",
        size: 0x10000,
        crc32: 0xE2451676,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11134.a5",
        size: 0x10000,
        crc32: 0xCCD857F5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11131.a2",
        size: 0x10000,
        crc32: 0x9B78C2CC,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11135.a6",
        size: 0x10000,
        crc32: 0x3735E0E1,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11132.a3",
        size: 0x10000,
        crc32: 0xFF199325,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E361: &[RomEntry] = &[RomEntry {
    name: "317-0045.key",
    size: 0x2000,
    crc32: 0x0594CC2E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E362: &[RomEntry] = &[
    RomEntry {
        name: "epr-11136.b9",
        size: 0x10000,
        crc32: 0xC3860CE4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11137.b10",
        size: 0x10000,
        crc32: 0x92D96187,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11138.b11",
        size: 0x10000,
        crc32: 0xC01DC773,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E363: &[RomEntry] = &[
    RomEntry {
        name: "epr-11144.b1",
        size: 0x10000,
        crc32: 0xB31DE51C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11148.b5",
        size: 0x10000,
        crc32: 0x126E1309,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11145.b2",
        size: 0x10000,
        crc32: 0x4223D2C3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11149.b6",
        size: 0x10000,
        crc32: 0x694D3765,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11146.b3",
        size: 0x10000,
        crc32: 0xBF0359B6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11150.b7",
        size: 0x10000,
        crc32: 0x9FC0ADED,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11147.b4",
        size: 0x10000,
        crc32: 0x3E592772,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11151.b8",
        size: 0x10000,
        crc32: 0x9DE95169,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E364: &[RomEntry] = &[
    RomEntry {
        name: "epr-11139.a7",
        size: 0x8000,
        crc32: 0x9CBD99DA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11140.a8",
        size: 0x8000,
        crc32: 0xB297371B,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11141.a9",
        size: 0x8000,
        crc32: 0x19756AA6,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11142.a10",
        size: 0x8000,
        crc32: 0x25D26C66,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11143.a11",
        size: 0x8000,
        crc32: 0x848B7B77,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R110: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E360 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E361 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E362 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E363 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E364 },
];
static RL110: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O39 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
];
static SET_SUPRLEAG: RomSetDesc = RomSetDesc {
    shortname: "suprleag",
    parent: None,
    bios: None,
    description: "Super League (FD1094 317-0045)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R110,
};
static LAY_SUPRLEAG: SetRomLayout = SetRomLayout { shortname: "suprleag", regions: RL110 };
static E365: &[RomEntry] = &[
    RomEntry {
        name: "epr-12193.a7",
        size: 0x20000,
        crc32: 0x44466ED4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12192.a5",
        size: 0x20000,
        crc32: 0xA1C8AF00,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E366: &[RomEntry] = &[RomEntry {
    name: "317-0092.key",
    size: 0x2000,
    crc32: 0xD10E1AD9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E367: &[RomEntry] = &[
    RomEntry {
        name: "epr-12165.b9",
        size: 0x10000,
        crc32: 0x62640221,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12166.b10",
        size: 0x10000,
        crc32: 0x9ABD183B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12167.b11",
        size: 0x10000,
        crc32: 0x2495FD4E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E368: &[RomEntry] = &[
    RomEntry {
        name: "mpr-12194.b1",
        size: 0x10000,
        crc32: 0x2FB38880,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12195.b5",
        size: 0x10000,
        crc32: 0xD6A02CBA,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E369: &[RomEntry] = &[RomEntry {
    name: "epr-12168.a7",
    size: 0x8000,
    crc32: 0xBD9BA01B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R111: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E365 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E366 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E367 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E368 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E369 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL111: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O50 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_TETRIS2: RomSetDesc = RomSetDesc {
    shortname: "tetris2",
    parent: Some("tetris"),
    bios: None,
    description: "Tetris (set 2, Japan, System 16B) (FD1094 317-0092)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R111,
};
static LAY_TETRIS2: SetRomLayout = SetRomLayout { shortname: "tetris2", regions: RL111 };
static E370: &[RomEntry] = &[
    RomEntry {
        name: "epr-12163.a1",
        size: 0x8000,
        crc32: 0xD372D3F3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12164.a4",
        size: 0x8000,
        crc32: 0xB329CD6F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static E371: &[RomEntry] = &[RomEntry {
    name: "317-0091.key",
    size: 0x2000,
    crc32: 0xA7937661,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R112: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0x00, entries: E370 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E371 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E367 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E117 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E369 },
];
static RL112: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O21 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O21 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_TETRIS1: RomSetDesc = RomSetDesc {
    shortname: "tetris1",
    parent: Some("tetris"),
    bios: None,
    description: "Tetris (set 1, Japan, System 16B) (FD1094 317-0091)",
    year: "1988",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R112,
};
static LAY_TETRIS1: SetRomLayout = SetRomLayout { shortname: "tetris1", regions: RL112 };
static E372: &[RomEntry] = &[
    RomEntry {
        name: "epr-10853.a4",
        size: 0x8000,
        crc32: 0x24D7C5FB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10850.a1",
        size: 0x8000,
        crc32: 0xF1575732,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10854.a5",
        size: 0x8000,
        crc32: 0x82D0B237,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10851.a2",
        size: 0x8000,
        crc32: 0xF5CE271B,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10855.a6",
        size: 0x8000,
        crc32: 0x63E95A53,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10852.a3",
        size: 0x8000,
        crc32: 0x7CD1382B,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E373: &[RomEntry] = &[
    RomEntry {
        name: "epr-10543.b9",
        size: 0x8000,
        crc32: 0x07DCCC37,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10544.b10",
        size: 0x8000,
        crc32: 0x84FB9A3A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10545.b11",
        size: 0x8000,
        crc32: 0xC8694BC0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E374: &[RomEntry] = &[
    RomEntry {
        name: "epr-10548.b1",
        size: 0x8000,
        crc32: 0xAA150735,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10552.b5",
        size: 0x8000,
        crc32: 0x6FCBB9F7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10549.b2",
        size: 0x8000,
        crc32: 0x2F59F067,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10553.b6",
        size: 0x8000,
        crc32: 0x8A220A9F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10550.b3",
        size: 0x8000,
        crc32: 0xF05069FF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10554.b7",
        size: 0x8000,
        crc32: 0xDC64F809,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10551.b4",
        size: 0x8000,
        crc32: 0x435D811F,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10555.b8",
        size: 0x8000,
        crc32: 0x2143C471,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];
static O56: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x20001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x40001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x28000, dst_off: 0x40000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x60001, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x38000, dst_off: 0x60000, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E375: &[RomEntry] = &[
    RomEntry {
        name: "epr-10562.a7",
        size: 0x8000,
        crc32: 0x3F5028BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10563.a8",
        size: 0x8000,
        crc32: 0x9DB7EDDF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R113: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E372 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E373 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E374 },
    RomRegionDesc { name: "soundcpu", total_size: 0x10000, fill_byte: 0x00, entries: E375 },
];
static RL113: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O56 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O41 },
];
static SET_TIMESCAN: RomSetDesc = RomSetDesc {
    shortname: "timescan",
    parent: None,
    bios: None,
    description: "Time Scanner (set 2, System 16B)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R113,
};
static LAY_TIMESCAN: SetRomLayout = SetRomLayout { shortname: "timescan", regions: RL113 };
static E376: &[RomEntry] = &[
    RomEntry {
        name: "epr-10559.a4",
        size: 0x8000,
        crc32: 0x7BE282CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10556.a1",
        size: 0x8000,
        crc32: 0xF8BC7DB8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10560.a5",
        size: 0x8000,
        crc32: 0xF4C38AA1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10557.a2",
        size: 0x8000,
        crc32: 0xCBF8DBEA,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10561.a6",
        size: 0x8000,
        crc32: 0xCB45981F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-10558.a3",
        size: 0x8000,
        crc32: 0xD63C8EB7,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R114: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E376 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E373 },
    RomRegionDesc { name: "sprites", total_size: 0x40000, fill_byte: 0x00, entries: E374 },
    RomRegionDesc { name: "soundcpu", total_size: 0x10000, fill_byte: 0x00, entries: E375 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E126 },
];
static RL114: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O56 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O41 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
];
static SET_TIMESCAN3: RomSetDesc = RomSetDesc {
    shortname: "timescan3",
    parent: Some("timescan"),
    bios: None,
    description: "Time Scanner (set 3, Japan, System 16B) (FD1089B 317-0024)",
    year: "1987",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R114,
};
static LAY_TIMESCAN3: SetRomLayout = SetRomLayout { shortname: "timescan3", regions: RL114 };
static E377: &[RomEntry] = &[
    RomEntry {
        name: "epr-17689.a2",
        size: 0x20000,
        crc32: 0x4F0DEE19,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17688.a1",
        size: 0x20000,
        crc32: 0x717D81C7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E378: &[RomEntry] = &[
    RomEntry {
        name: "epr-17700.b11",
        size: 0x40000,
        crc32: 0x8F288B37,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17701.b12",
        size: 0x40000,
        crc32: 0x6DFB025B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17702.b13",
        size: 0x40000,
        crc32: 0xAE0B7EAB,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E379: &[RomEntry] = &[
    RomEntry {
        name: "epr-17692.b1",
        size: 0x20000,
        crc32: 0x543C4327,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17695.b4",
        size: 0x20000,
        crc32: 0xEE60F244,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17693.b2",
        size: 0x20000,
        crc32: 0x4A350B3E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17696.b5",
        size: 0x20000,
        crc32: 0x6EDB54F1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17694.b3",
        size: 0x20000,
        crc32: 0xB296D71D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17697.b6",
        size: 0x20000,
        crc32: 0x6CCB7B28,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17698.b7",
        size: 0x20000,
        crc32: 0xCD4DFB82,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17699.b8",
        size: 0x20000,
        crc32: 0x2694ECCE,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static E380: &[RomEntry] = &[
    RomEntry {
        name: "epr-17691.a13",
        size: 0x8000,
        crc32: 0x14205388,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-17690.a11",
        size: 0x40000,
        crc32: 0x4F9BA4E4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R115: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E377 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E378 },
    RomRegionDesc { name: "sprites", total_size: 0x100000, fill_byte: 0x00, entries: E379 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E380 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL115: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O28 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O47 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_TORYUMON: RomSetDesc = RomSetDesc {
    shortname: "toryumon",
    parent: None,
    bios: None,
    description: "Toryumon",
    year: "1994",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R115,
};
static LAY_TORYUMON: SetRomLayout = SetRomLayout { shortname: "toryumon", regions: RL115 };
static E381: &[RomEntry] = &[
    RomEntry {
        name: "epr-12327.a7",
        size: 0x20000,
        crc32: 0x0376C593,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12326.a5",
        size: 0x20000,
        crc32: 0xF998862B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E382: &[RomEntry] = &[
    RomEntry {
        name: "opr-12268.a14",
        size: 0x10000,
        crc32: 0xE0DAC07F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12269.a15",
        size: 0x10000,
        crc32: 0x457A8790,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12270.a16",
        size: 0x10000,
        crc32: 0x69FC025B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E383: &[RomEntry] = &[
    RomEntry {
        name: "opr-12279.b1",
        size: 0x10000,
        crc32: 0x7A169FB1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12283.b5",
        size: 0x10000,
        crc32: 0xAE0FA085,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12278.b2",
        size: 0x10000,
        crc32: 0x961D06B7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12282.b6",
        size: 0x10000,
        crc32: 0xE8671EE1,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12277.b3",
        size: 0x10000,
        crc32: 0xF16B6BA2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12281.b7",
        size: 0x10000,
        crc32: 0x1EF1077F,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12276.b4",
        size: 0x10000,
        crc32: 0x838BD71F,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12280.b8",
        size: 0x10000,
        crc32: 0x639A57CB,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static O57: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x80001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x80000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0xC0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0xC0000, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E384: &[RomEntry] = &[
    RomEntry {
        name: "epr-12328.a10",
        size: 0x8000,
        crc32: 0x13A346DE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12329.a11",
        size: 0x10000,
        crc32: 0xED9A686D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12330.a12",
        size: 0x10000,
        crc32: 0xFB762BCA,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static O58: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x30000, len: 0x10000, mode: ChunkMode::Linear },
];
static E385: &[RomEntry] = &[RomEntry {
    name: "317-0104.c2",
    size: 0x1000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
}];
static R116: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E381 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E382 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E383 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E384 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E385 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL116: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O57 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O58 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_TTURF: RomSetDesc = RomSetDesc {
    shortname: "tturf",
    parent: None,
    bios: None,
    description: "Tough Turf (set 2, Japan) (8751 317-0104)",
    year: "1989",
    manufacturer: "Sega / Sunsoft",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R116,
};
static LAY_TTURF: SetRomLayout = SetRomLayout { shortname: "tturf", regions: RL116 };
static E386: &[RomEntry] = &[
    RomEntry {
        name: "epr-12266.a4",
        size: 0x10000,
        crc32: 0xF549DEF8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12264.a1",
        size: 0x10000,
        crc32: 0xF7CDB289,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12267.a5",
        size: 0x10000,
        crc32: 0x3C3CE191,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12265.a2",
        size: 0x10000,
        crc32: 0x8CDADD9A,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E387: &[RomEntry] = &[
    RomEntry {
        name: "epr-12268.b9",
        size: 0x10000,
        crc32: 0xE0DAC07F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12269.b10",
        size: 0x10000,
        crc32: 0x457A8790,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12270.b11",
        size: 0x10000,
        crc32: 0x69FC025B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E388: &[RomEntry] = &[
    RomEntry {
        name: "epr-12276.b1",
        size: 0x10000,
        crc32: 0x838BD71F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12280.b5",
        size: 0x10000,
        crc32: 0x639A57CB,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12277.b2",
        size: 0x10000,
        crc32: 0xF16B6BA2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12281.b6",
        size: 0x10000,
        crc32: 0x1EF1077F,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12278.b3",
        size: 0x10000,
        crc32: 0x961D06B7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12282.b7",
        size: 0x10000,
        crc32: 0xE8671EE1,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12279.b4",
        size: 0x10000,
        crc32: 0x7A169FB1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12283.b8",
        size: 0x10000,
        crc32: 0xAE0FA085,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E389: &[RomEntry] = &[
    RomEntry {
        name: "epr-12271.a7",
        size: 0x8000,
        crc32: 0x99671E52,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12272.a8",
        size: 0x8000,
        crc32: 0x7CF7E69F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12273.a9",
        size: 0x8000,
        crc32: 0x28F0BB8B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12274.a10",
        size: 0x8000,
        crc32: 0x8207F0C4,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12275.a11",
        size: 0x8000,
        crc32: 0x182F3C3D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E390: &[RomEntry] = &[RomEntry {
    name: "317-0099.c2",
    size: 0x1000,
    crc32: 0xF676E3E4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R117: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E386 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E387 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E388 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E389 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E390 },
];
static RL117: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
];
static SET_TTURFU: RomSetDesc = RomSetDesc {
    shortname: "tturfu",
    parent: Some("tturf"),
    bios: None,
    description: "Tough Turf (set 1, US) (8751 317-0099)",
    year: "1989",
    manufacturer: "Sega / Sunsoft",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R117,
};
static LAY_TTURFU: SetRomLayout = SetRomLayout { shortname: "tturfu", regions: RL117 };
static E391: &[RomEntry] = &[
    RomEntry {
        name: "epr-18945.ic1",
        size: 0x40000,
        crc32: 0x22BC0FD9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-18946.ic2",
        size: 0x40000,
        crc32: 0x7E70D62F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static O59: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte16 },
];
static E392: &[RomEntry] = &[
    RomEntry {
        name: "epr-18956.ic19",
        size: 0x20000,
        crc32: 0x58CE183B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-18957.ic20",
        size: 0x20000,
        crc32: 0xC807B164,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-18958.ic21",
        size: 0x20000,
        crc32: 0xB263BD0C,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E393: &[RomEntry] = &[
    RomEntry {
        name: "epr-18950.ic9",
        size: 0x40000,
        crc32: 0xA2724DC5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-18953.ic12",
        size: 0x40000,
        crc32: 0xF58FDF96,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-18951.ic10",
        size: 0x40000,
        crc32: 0x8A35DDCA,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-18954.ic13",
        size: 0x40000,
        crc32: 0x1255C0BF,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-18952.ic11",
        size: 0x40000,
        crc32: 0x77634B5C,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-18955.ic14",
        size: 0x40000,
        crc32: 0x8C161F97,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
];
static E394: &[RomEntry] = &[
    RomEntry {
        name: "epr-18949.ic8",
        size: 0x8000,
        crc32: 0x4F7F8BF5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-18947.ic6",
        size: 0x40000,
        crc32: 0x23122C51,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-18948.ic7",
        size: 0x40000,
        crc32: 0x6D060A08,
        offset: 0x48000,
        flags: RomFlags::NONE,
    },
];
static O60: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x48000, dst_off: 0x50000, len: 0x40000, mode: ChunkMode::Linear },
];
static R118: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E391 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E392 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E393 },
    RomRegionDesc { name: "soundcpu", total_size: 0x88000, fill_byte: 0x00, entries: E394 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL118: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O59 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O60 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ULTRACIN: RomSetDesc = RomSetDesc {
    shortname: "ultracin",
    parent: None,
    bios: None,
    description: "Waku Waku Ultraman Racing",
    year: "1996",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R118,
};
static LAY_ULTRACIN: SetRomLayout = SetRomLayout { shortname: "ultracin", regions: RL118 };
static E395: &[RomEntry] = &[
    RomEntry {
        name: "epr-12259.a7",
        size: 0x20000,
        crc32: 0x54927C7E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12258.a5",
        size: 0x20000,
        crc32: 0x01F5898C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E396: &[RomEntry] = &[
    RomEntry {
        name: "epr-12124.a14",
        size: 0x10000,
        crc32: 0xDACEFB6F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12125.a15",
        size: 0x10000,
        crc32: 0x9FC36DF7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12126.a16",
        size: 0x10000,
        crc32: 0xA693FD94,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E397: &[RomEntry] = &[RomEntry {
    name: "epr-12127.a10",
    size: 0x8000,
    crc32: 0x0BB901BB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E398: &[RomEntry] = &[RomEntry {
    name: "317-0098.c2",
    size: 0x1000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
}];
static R119: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E395 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E396 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E136 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E397 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E398 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL119: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O57 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_WB3: RomSetDesc = RomSetDesc {
    shortname: "wb3",
    parent: None,
    bios: None,
    description: "Wonder Boy III - Monster Lair (set 6, World, System 16B) (8751 317-0098)",
    year: "1988",
    manufacturer: "Sega / Westone",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R119,
};
static LAY_WB3: SetRomLayout = SetRomLayout { shortname: "wb3", regions: RL119 };
static E399: &[RomEntry] = &[
    RomEntry {
        name: "epr-12131.a7",
        size: 0x20000,
        crc32: 0xB95ECF88,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12128.a5",
        size: 0x20000,
        crc32: 0xB711372B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E400: &[RomEntry] = &[RomEntry {
    name: "317-0087.key",
    size: 0x2000,
    crc32: 0x162CB531,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R120: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E399 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E400 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E396 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E136 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E397 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL120: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O57 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_WB34: RomSetDesc = RomSetDesc {
    shortname: "wb34",
    parent: Some("wb3"),
    bios: None,
    description: "Wonder Boy III - Monster Lair (set 4, Japan, System 16B) (FD1094 317-0087)",
    year: "1988",
    manufacturer: "Sega / Westone",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R120,
};
static LAY_WB34: SetRomLayout = SetRomLayout { shortname: "wb34", regions: RL120 };
static E401: &[RomEntry] = &[
    RomEntry {
        name: "epr-12137.a7",
        size: 0x20000,
        crc32: 0x6F81238E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12136.a5",
        size: 0x20000,
        crc32: 0x4CF05003,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E402: &[RomEntry] = &[RomEntry {
    name: "317-0089.key",
    size: 0x2000,
    crc32: 0x597D30D3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R121: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E401 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E402 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E396 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E136 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E397 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL121: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O57 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_WB33: RomSetDesc = RomSetDesc {
    shortname: "wb33",
    parent: Some("wb3"),
    bios: None,
    description: "Wonder Boy III - Monster Lair (set 3, World, System 16B) (FD1094 317-0089)",
    year: "1988",
    manufacturer: "Sega / Westone",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R121,
};
static LAY_WB33: SetRomLayout = SetRomLayout { shortname: "wb33", regions: RL121 };
static E403: &[RomEntry] = &[
    RomEntry {
        name: "epr-12098.a1",
        size: 0x10000,
        crc32: 0xD998E5E5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12100.a4",
        size: 0x10000,
        crc32: 0xF5CA4ABC,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12099.a2",
        size: 0x10000,
        crc32: 0x3E243B45,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12101.a5",
        size: 0x10000,
        crc32: 0x6146492B,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static O61: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E404: &[RomEntry] = &[RomEntry {
    name: "317-0085.key",
    size: 0x2000,
    crc32: 0x8150F38D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E405: &[RomEntry] = &[
    RomEntry {
        name: "epr-12124.b9",
        size: 0x10000,
        crc32: 0xDACEFB6F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12125.b10",
        size: 0x10000,
        crc32: 0x9FC36DF7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12126.b11",
        size: 0x10000,
        crc32: 0xA693FD94,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E406: &[RomEntry] = &[RomEntry {
    name: "epr-12127.a7",
    size: 0x8000,
    crc32: 0x0BB901BB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R122: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E403 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E404 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E405 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E136 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E406 },
];
static RL122: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O61 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_WB32: RomSetDesc = RomSetDesc {
    shortname: "wb32",
    parent: Some("wb3"),
    bios: None,
    description: "Wonder Boy III - Monster Lair (set 2, Japan, System 16B) (FD1094 317-0085)",
    year: "1988",
    manufacturer: "Sega / Westone",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R122,
};
static LAY_WB32: SetRomLayout = SetRomLayout { shortname: "wb32", regions: RL122 };
static E407: &[RomEntry] = &[
    RomEntry {
        name: "epr-12372.a7",
        size: 0x20000,
        crc32: 0xEEABA126,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12371.a5",
        size: 0x20000,
        crc32: 0x6714600A,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12146.a8",
        size: 0x20000,
        crc32: 0xB77BA665,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12144.a6",
        size: 0x20000,
        crc32: 0xDDF075CB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E408: &[RomEntry] = &[
    RomEntry {
        name: "mpr-12150.a14",
        size: 0x20000,
        crc32: 0x6A821AB9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12151.a15",
        size: 0x20000,
        crc32: 0x2B1A0751,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12152.a16",
        size: 0x20000,
        crc32: 0xF6E190FE,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E409: &[RomEntry] = &[
    RomEntry {
        name: "mpr-12153.b1",
        size: 0x20000,
        crc32: 0xFFA7D368,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12157.b5",
        size: 0x20000,
        crc32: 0x8D7794C1,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12154.b2",
        size: 0x20000,
        crc32: 0x0ED343F2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12158.b6",
        size: 0x20000,
        crc32: 0x99458D58,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12155.b3",
        size: 0x20000,
        crc32: 0x3087104D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12159.b7",
        size: 0x20000,
        crc32: 0xABCF9BED,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12156.b4",
        size: 0x20000,
        crc32: 0x41B6068B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12160.b8",
        size: 0x20000,
        crc32: 0x97EAC164,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12141.a1",
        size: 0x20000,
        crc32: 0x260311C5,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12161.b10",
        size: 0x20000,
        crc32: 0x35A4B1B1,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12142.a2",
        size: 0x10000,
        crc32: 0x12E38A5C,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12162.b11",
        size: 0x10000,
        crc32: 0xFA06FD24,
        offset: 0x150000,
        flags: RomFlags::NONE,
    },
];
static O62: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xC0000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x140001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x150000, dst_off: 0x140000, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E410: &[RomEntry] = &[
    RomEntry {
        name: "epr-12147.a10",
        size: 0x8000,
        crc32: 0xC3609607,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12148.a11",
        size: 0x20000,
        crc32: 0xFB9A7F29,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12149.a12",
        size: 0x20000,
        crc32: 0xD6617B19,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E411: &[RomEntry] = &[RomEntry {
    name: "317-0103.c2",
    size: 0x1000,
    crc32: 0xAA0710F5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R123: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E407 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E408 },
    RomRegionDesc { name: "sprites", total_size: 0x160000, fill_byte: 0x00, entries: E409 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E410 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E411 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL123: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x180000, fill_byte: 0x00, ops: O62 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "mcu", logical_size: 0x1000, fill_byte: 0x00, ops: O6 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_WRESTWAR: RomSetDesc = RomSetDesc {
    shortname: "wrestwar",
    parent: None,
    bios: None,
    description: "Wrestle War (set 3, World) (8751 317-0103)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R123,
};
static LAY_WRESTWAR: SetRomLayout = SetRomLayout { shortname: "wrestwar", regions: RL123 };
static E412: &[RomEntry] = &[
    RomEntry {
        name: "epr-12370.a7",
        size: 0x20000,
        crc32: 0xCB5DBB76,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12369.a5",
        size: 0x20000,
        crc32: 0x6F47DD2F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12146.a8",
        size: 0x20000,
        crc32: 0xB77BA665,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12144.a6",
        size: 0x20000,
        crc32: 0xDDF075CB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E413: &[RomEntry] = &[RomEntry {
    name: "317-0102.key",
    size: 0x2000,
    crc32: 0x28BA1BF0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R124: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E412 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E413 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E408 },
    RomRegionDesc { name: "sprites", total_size: 0x160000, fill_byte: 0x00, entries: E409 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E410 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL124: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x180000, fill_byte: 0x00, ops: O62 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_WRESTWAR2: RomSetDesc = RomSetDesc {
    shortname: "wrestwar2",
    parent: Some("wrestwar"),
    bios: None,
    description: "Wrestle War (set 2, World) (FD1094 317-0102)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R124,
};
static LAY_WRESTWAR2: SetRomLayout = SetRomLayout { shortname: "wrestwar2", regions: RL124 };
static E414: &[RomEntry] = &[
    RomEntry {
        name: "epr-12145.a7",
        size: 0x20000,
        crc32: 0x2AF51E2E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12143.a5",
        size: 0x20000,
        crc32: 0x4131E345,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12146.a8",
        size: 0x20000,
        crc32: 0xB77BA665,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12144.a6",
        size: 0x20000,
        crc32: 0xDDF075CB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E415: &[RomEntry] = &[RomEntry {
    name: "317-0090.key",
    size: 0x2000,
    crc32: 0xB7C24C4A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R125: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E414 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E415 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E408 },
    RomRegionDesc { name: "sprites", total_size: 0x160000, fill_byte: 0x00, entries: E409 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E410 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL125: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x180000, fill_byte: 0x00, ops: O62 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_WRESTWAR1: RomSetDesc = RomSetDesc {
    shortname: "wrestwar1",
    parent: Some("wrestwar"),
    bios: None,
    description: "Wrestle War (set 1, Japan) (FD1094 317-0090)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R125,
};
static LAY_WRESTWAR1: SetRomLayout = SetRomLayout { shortname: "wrestwar1", regions: RL125 };
static E416: &[RomEntry] = &[
    RomEntry {
        name: "fz2.a7",
        size: 0x20000,
        crc32: 0x94C05F0B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.a5",
        size: 0x20000,
        crc32: 0xF3526895,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.a8",
        size: 0x20000,
        crc32: 0xB2EBB209,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.a6",
        size: 0x20000,
        crc32: 0x6833F546,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E417: &[RomEntry] = &[
    RomEntry {
        name: "fz2.a14",
        size: 0x20000,
        crc32: 0x1C0A4537,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.a15",
        size: 0x20000,
        crc32: 0x2B933344,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.a16",
        size: 0x20000,
        crc32: 0xE63281A1,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E418: &[RomEntry] = &[
    RomEntry {
        name: "fz2.b1",
        size: 0x20000,
        crc32: 0x46BBA615,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.b5",
        size: 0x20000,
        crc32: 0xBEBEEE5D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.b2",
        size: 0x20000,
        crc32: 0x6681A7B6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.b6",
        size: 0x20000,
        crc32: 0x42D3241F,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.b3",
        size: 0x20000,
        crc32: 0x5863926F,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.b7",
        size: 0x20000,
        crc32: 0xCD830510,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.b4",
        size: 0x20000,
        crc32: 0xB98FA5B6,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.b8",
        size: 0x20000,
        crc32: 0xE8248F68,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.a1",
        size: 0x20000,
        crc32: 0x9D2F41F3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.b10",
        size: 0x20000,
        crc32: 0x7686EA33,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.a2",
        size: 0x20000,
        crc32: 0x3B4050B7,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.b11",
        size: 0x20000,
        crc32: 0xDA8A95DC,
        offset: 0x160000,
        flags: RomFlags::NONE,
    },
];
static O63: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xC0000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x140001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x160000, dst_off: 0x140000, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E419: &[RomEntry] = &[
    RomEntry {
        name: "fz2.a10",
        size: 0x8000,
        crc32: 0x92C92924,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fz2.a11",
        size: 0x20000,
        crc32: 0x8C641BB9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R126: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E416 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E417 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E418 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E419 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL126: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x180000, fill_byte: 0x00, ops: O63 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_FANTZN2X: RomSetDesc = RomSetDesc {
    shortname: "fantzn2x",
    parent: None,
    bios: None,
    description: "Fantasy Zone II - The Tears of Opa-Opa (System 16C version)",
    year: "2008",
    manufacturer: "Sega / M2",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R126,
};
static LAY_FANTZN2X: SetRomLayout = SetRomLayout { shortname: "fantzn2x", regions: RL126 };
static E420: &[RomEntry] = &[
    RomEntry {
        name: "cpu1b.bin",
        size: 0x20000,
        crc32: 0xD23EF944,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu1a.bin",
        size: 0x20000,
        crc32: 0x407490E4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu1d.bin",
        size: 0x20000,
        crc32: 0xC8C7716B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu1c.bin",
        size: 0x20000,
        crc32: 0x242E7B6E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static E421: &[RomEntry] = &[
    RomEntry {
        name: "tilea.bin",
        size: 0x20000,
        crc32: 0x47E0E5CE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tileb.bin",
        size: 0x20000,
        crc32: 0x59E181B7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tilec.bin",
        size: 0x20000,
        crc32: 0x375D354C,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E422: &[RomEntry] = &[
    RomEntry {
        name: "obja.bin",
        size: 0x20000,
        crc32: 0x9AF87A4D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "objb.bin",
        size: 0x20000,
        crc32: 0x2FDBCA68,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "objc.bin",
        size: 0x20000,
        crc32: 0x2587487A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "objd.bin",
        size: 0x20000,
        crc32: 0x8DE4E7AA,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "obje.bin",
        size: 0x20000,
        crc32: 0xDFADA4FF,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "objf.bin",
        size: 0x20000,
        crc32: 0x65E5D23D,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "objg.bin",
        size: 0x20000,
        crc32: 0xDC9FBB75,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "objh.bin",
        size: 0x20000,
        crc32: 0x97BB7C19,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "obji.bin",
        size: 0x20000,
        crc32: 0xC7790FEE,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "objj.bin",
        size: 0x20000,
        crc32: 0x4535EB0E,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
];
static O64: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xC0000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E423: &[RomEntry] = &[
    RomEntry {
        name: "cpu2a.bin",
        size: 0x8000,
        crc32: 0x92C92924,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpu2b.bin",
        size: 0x20000,
        crc32: 0x2C8AD475,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R127: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E420 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E421 },
    RomRegionDesc { name: "sprites", total_size: 0x140000, fill_byte: 0x00, entries: E422 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E423 },
];
static RL127: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x140000, fill_byte: 0x00, ops: O64 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
];
static SET_FANTZN2XP: RomSetDesc = RomSetDesc {
    shortname: "fantzn2xp",
    parent: Some("fantzn2x"),
    bios: None,
    description: "Fantasy Zone II - The Tears of Opa-Opa (System 16C version, prototype)",
    year: "2008",
    manufacturer: "Sega / M2",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R127,
};
static LAY_FANTZN2XP: SetRomLayout = SetRomLayout { shortname: "fantzn2xp", regions: RL127 };
static E424: &[RomEntry] = &[
    RomEntry {
        name: "fzta__a07.bin",
        size: 0x20000,
        crc32: 0xAD07D1FD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fzta__a05.bin",
        size: 0x20000,
        crc32: 0x47DBE11B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E425: &[RomEntry] = &[
    RomEntry {
        name: "fzta__a14.bin",
        size: 0x10000,
        crc32: 0x9468AB33,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fzta__a15.bin",
        size: 0x10000,
        crc32: 0x22A3CF75,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fzta__a16.bin",
        size: 0x10000,
        crc32: 0x25CBA87F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E426: &[RomEntry] = &[
    RomEntry {
        name: "fzta__b01.bin",
        size: 0x20000,
        crc32: 0x0BEB4A22,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fzta__b05.bin",
        size: 0x20000,
        crc32: 0x7F676C69,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fzta__a01.bin",
        size: 0x20000,
        crc32: 0x40E1DB9A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fzta__b10.bin",
        size: 0x20000,
        crc32: 0xACBB5CFF,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static O65: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x100001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x100000, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E427: &[RomEntry] = &[RomEntry {
    name: "fzta__a10.bin",
    size: 0x8000,
    crc32: 0xDAB6FCD0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R128: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E424 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E425 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0xFF, entries: E426 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E427 },
];
static RL128: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x180000, fill_byte: 0xFF, ops: O65 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O3 },
];
static SET_FANTZONETA: RomSetDesc = RomSetDesc {
    shortname: "fantzoneta",
    parent: Some("fantzone"),
    bios: None,
    description: "Fantasy Zone (Time Attack, bootleg)",
    year: "2008",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R128,
};
static LAY_FANTZONETA: SetRomLayout = SetRomLayout { shortname: "fantzoneta", regions: RL128 };
static E428: &[RomEntry] = &[
    RomEntry {
        name: "ap-t2.bin",
        size: 0x10000,
        crc32: 0x97421047,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ap-t1.bin",
        size: 0x10000,
        crc32: 0x5C65FE56,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E429: &[RomEntry] = &[
    RomEntry {
        name: "ap-t4.bin",
        size: 0x8000,
        crc32: 0x332E58F4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ap-t3.bin",
        size: 0x8000,
        crc32: 0xDDDC122C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ap-t5.bin",
        size: 0x8000,
        crc32: 0xEF5ECD6B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R129: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E428 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E429 },
];
static RL129: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
];
static SET_ATOMICP: RomSetDesc = RomSetDesc {
    shortname: "atomicp",
    parent: None,
    bios: None,
    description: "Atomic Point (Korea)",
    year: "1990",
    manufacturer: "Philko",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R129,
};
static LAY_ATOMICP: SetRomLayout = SetRomLayout { shortname: "atomicp", regions: RL129 };
static E430: &[RomEntry] = &[
    RomEntry {
        name: "snap2.r01",
        size: 0x10000,
        crc32: 0x9A9E4ED3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "snap1.r02",
        size: 0x10000,
        crc32: 0xCD468D6A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E431: &[RomEntry] = &[
    RomEntry {
        name: "snap4.r03",
        size: 0x8000,
        crc32: 0x0F848E1E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "snap3.r04",
        size: 0x8000,
        crc32: 0xC7F8CF0E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "snap5.r05",
        size: 0x8000,
        crc32: 0x378E08EB,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R130: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E430 },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: E431 },
];
static RL130: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x18000, fill_byte: 0x00, ops: O1 },
];
static SET_SNAPPER: RomSetDesc = RomSetDesc {
    shortname: "snapper",
    parent: None,
    bios: None,
    description: "Snapper (Korea)",
    year: "1990",
    manufacturer: "Philko",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R130,
};
static LAY_SNAPPER: SetRomLayout = SetRomLayout { shortname: "snapper", regions: RL130 };
static E432: &[RomEntry] = &[
    RomEntry { name: "b2", size: 0x40000, crc32: 0xFC1C9F81, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b4",
        size: 0x40000,
        crc32: 0xFBB896F4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b1",
        size: 0x20000,
        crc32: 0xF11A72AC,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3",
        size: 0x20000,
        crc32: 0x3F8C0215,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static O66: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E433: &[RomEntry] = &[RomEntry {
    name: "b6",
    size: 0x10000,
    crc32: 0xAA7B1880,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O67: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear }];
static E434: &[RomEntry] = &[RomEntry {
    name: "b5",
    size: 0x20000,
    crc32: 0xD6369A39,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O68: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear }];
static E435: &[RomEntry] = &[
    RomEntry { name: "b10", size: 0x20000, crc32: 0xD3A8BD15, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b7",
        size: 0x20000,
        crc32: 0x787C382E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b9",
        size: 0x20000,
        crc32: 0xAAE2CEF1,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b8",
        size: 0x20000,
        crc32: 0xCD30ABE0,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static O69: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x60000, len: 0x20000, mode: ChunkMode::Linear },
];
static E436: &[RomEntry] = &[
    RomEntry { name: "b12", size: 0x40000, crc32: 0x9088D980, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b14",
        size: 0x40000,
        crc32: 0xAF943525,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b11",
        size: 0x20000,
        crc32: 0x5DA3DFCD,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b13",
        size: 0x20000,
        crc32: 0x62F4B64F,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static O70: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
];
static R131: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0xC0000, fill_byte: 0x00, entries: E432 },
    RomRegionDesc { name: "soundcpu", total_size: 0x10000, fill_byte: 0x00, entries: E433 },
    RomRegionDesc { name: "oki", total_size: 0x20000, fill_byte: 0x00, entries: E434 },
    RomRegionDesc { name: "tiles", total_size: 0x80000, fill_byte: 0x00, entries: E435 },
    RomRegionDesc { name: "sprites", total_size: 0xC0000, fill_byte: 0xFF, entries: E436 },
];
static RL131: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0xC0000, fill_byte: 0x00, ops: O66 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O67 },
    RegionLayout { name: "oki", logical_size: 0x40000, fill_byte: 0x00, ops: O68 },
    RegionLayout { name: "tiles", logical_size: 0x80000, fill_byte: 0x00, ops: O69 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0xFF, ops: O70 },
];
static SET_LOCKONPH: RomSetDesc = RomSetDesc {
    shortname: "lockonph",
    parent: None,
    bios: None,
    description: "Lock On (Philko)",
    year: "1991",
    manufacturer: "Philko",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R131,
};
static LAY_LOCKONPH: SetRomLayout = SetRomLayout { shortname: "lockonph", regions: RL131 };
static E437: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-11282.a4",
        size: 0x10000,
        crc32: 0xB930399D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11280.a1",
        size: 0x10000,
        crc32: 0x343F4C46,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11283.a5",
        size: 0x10000,
        crc32: 0x9D46E707,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11281.a2",
        size: 0x10000,
        crc32: 0x7961D07E,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static R132: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E437 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E349 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E350 },
    RomRegionDesc { name: "soundcpu", total_size: 0x18000, fill_byte: 0x00, entries: E343 },
];
static RL132: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O55 },
];
static SET_SHINOBI2D: RomSetDesc = RomSetDesc {
    shortname: "shinobi2d",
    parent: Some("shinobi"),
    bios: None,
    description: "Shinobi (set 2, System 16B) (bootleg of FD1094 317-0049 set)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R132,
};
static LAY_SHINOBI2D: SetRomLayout = SetRomLayout { shortname: "shinobi2d", regions: RL132 };
static E438: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12599b.a4",
        size: 0x10000,
        crc32: 0xF5102D28,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12598b.a1",
        size: 0x10000,
        crc32: 0x5335558C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R133: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E438 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E259 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E260 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E261 },
];
static RL133: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O50 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_FPOINTD: RomSetDesc = RomSetDesc {
    shortname: "fpointd",
    parent: Some("fpoint"),
    bios: None,
    description: "Flash Point (set 2, Japan) (bootleg of FD1094 317-0127A set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R133,
};
static LAY_FPOINTD: SetRomLayout = SetRomLayout { shortname: "fpointd", regions: RL133 };
static E439: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12591b.a7",
        size: 0x10000,
        crc32: 0xF778E067,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12590b.a5",
        size: 0x10000,
        crc32: 0xE6E2F2CC,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R134: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E439 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E259 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E260 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E261 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL134: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O50 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_FPOINT1D: RomSetDesc = RomSetDesc {
    shortname: "fpoint1d",
    parent: Some("fpoint"),
    bios: None,
    description: "Flash Point (set 1, Japan) (bootleg of FD1094 317-0127A set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R134,
};
static LAY_FPOINT1D: SetRomLayout = SetRomLayout { shortname: "fpoint1d", regions: RL134 };
static E440: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12193.a7",
        size: 0x10000,
        crc32: 0xE8C59F9D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12192.a5",
        size: 0x10000,
        crc32: 0x8FF44F5F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R135: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E440 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E367 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E368 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E369 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL135: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O50 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_TETRIS2D: RomSetDesc = RomSetDesc {
    shortname: "tetris2d",
    parent: Some("tetris"),
    bios: None,
    description: "Tetris (set 2, Japan, System 16B) (bootleg of FD1094 317-0092 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R135,
};
static LAY_TETRIS2D: SetRomLayout = SetRomLayout { shortname: "tetris2d", regions: RL135 };
static E441: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12163.a1",
        size: 0x8000,
        crc32: 0x451EA7A1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12164.a4",
        size: 0x8000,
        crc32: 0x39469B3D,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R136: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0x00, entries: E441 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E367 },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0x00, entries: E117 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E369 },
];
static RL136: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x10000, fill_byte: 0x00, ops: O21 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x10000, fill_byte: 0x00, ops: O21 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_TETRIS1D: RomSetDesc = RomSetDesc {
    shortname: "tetris1d",
    parent: Some("tetris"),
    bios: None,
    description: "Tetris (set 1, Japan, System 16B) (bootleg of FD1094 317-0091 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R136,
};
static LAY_TETRIS1D: SetRomLayout = SetRomLayout { shortname: "tetris1d", regions: RL136 };
static E442: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-11191.a7",
        size: 0x20000,
        crc32: 0x7721EEBA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11190.a5",
        size: 0x20000,
        crc32: 0x5EE350CD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11915.a8",
        size: 0x20000,
        crc32: 0xD8ED3132,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11913.a6",
        size: 0x20000,
        crc32: 0x30C6CB92,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R137: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E442 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E222 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E223 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E224 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL137: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_DDUXD: RomSetDesc = RomSetDesc {
    shortname: "dduxd",
    parent: Some("ddux"),
    bios: None,
    description: "Dynamite Dux (set 3, World) (bootleg of FD1094 317-0096 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R137,
};
static LAY_DDUXD: SetRomLayout = SetRomLayout { shortname: "dduxd", regions: RL137 };
static E443: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-11914.a7",
        size: 0x20000,
        crc32: 0x8D52572D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11912.a5",
        size: 0x20000,
        crc32: 0x811CEEE9,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11915.a8",
        size: 0x20000,
        crc32: 0xD8ED3132,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11913.a6",
        size: 0x20000,
        crc32: 0x30C6CB92,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R138: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E443 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E222 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E223 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E224 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL138: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_DDUXJD: RomSetDesc = RomSetDesc {
    shortname: "dduxjd",
    parent: Some("ddux"),
    bios: None,
    description: "Dynamite Dux (set 2, Japan) (bootleg of FD1094 317-0094 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R138,
};
static LAY_DDUXJD: SetRomLayout = SetRomLayout { shortname: "dduxjd", regions: RL138 };
static E444: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-11742.a7",
        size: 0x20000,
        crc32: 0x62C517E1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11741.a5",
        size: 0x20000,
        crc32: 0x5873F049,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R139: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E444 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E169 },
    RomRegionDesc { name: "sprites", total_size: 0xE0000, fill_byte: 0x00, entries: E170 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E165 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL139: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ALTBEAST5D: RomSetDesc = RomSetDesc {
    shortname: "altbeast5d",
    parent: Some("altbeast"),
    bios: None,
    description: "Altered Beast (set 5) (bootleg of FD1094 317-0069 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R139,
};
static LAY_ALTBEAST5D: SetRomLayout = SetRomLayout { shortname: "altbeast5d", regions: RL139 };
static E445: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-11721.a7",
        size: 0x20000,
        crc32: 0xB9C963A0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11720.a5",
        size: 0x20000,
        crc32: 0x6A1E91FC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R140: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E445 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E169 },
    RomRegionDesc { name: "sprites", total_size: 0xE0000, fill_byte: 0x00, entries: E170 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E165 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL140: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O31 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O32 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ALTBEASTJ3D: RomSetDesc = RomSetDesc {
    shortname: "altbeastj3d",
    parent: Some("altbeast"),
    bios: None,
    description: "Juuouki (set 3, Japan) (bootleg of FD1094 317-0068 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R140,
};
static LAY_ALTBEASTJ3D: SetRomLayout = SetRomLayout { shortname: "altbeastj3d", regions: RL140 };
static E446: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13469.a7",
        size: 0x20000,
        crc32: 0x75EF3EEC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13468.a5",
        size: 0x20000,
        crc32: 0xE46E4F55,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13447.a8",
        size: 0x20000,
        crc32: 0x70A52167,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13445.a6",
        size: 0x20000,
        crc32: 0x28DFC3DD,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R141: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E446 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E185 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E186 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E187 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL141: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O37 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_AURAIL1D: RomSetDesc = RomSetDesc {
    shortname: "aurail1d",
    parent: Some("aurail"),
    bios: None,
    description: "Aurail (set 2, World) (bootleg of FD1089B 317-0168 set)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R141,
};
static LAY_AURAIL1D: SetRomLayout = SetRomLayout { shortname: "aurail1d", regions: RL141 };
static E447: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13446.a7",
        size: 0x20000,
        crc32: 0x25221510,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13444.a5",
        size: 0x20000,
        crc32: 0x56BA5356,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13447.a8",
        size: 0x20000,
        crc32: 0x70A52167,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13445.a6",
        size: 0x20000,
        crc32: 0x28DFC3DD,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R142: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E447 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E185 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E186 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E187 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL142: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O35 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O37 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_AURAILJD: RomSetDesc = RomSetDesc {
    shortname: "aurailjd",
    parent: Some("aurail"),
    bios: None,
    description: "Aurail (set 1, Japan) (bootleg of FD1089A 317-0167 set)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R142,
};
static LAY_AURAILJD: SetRomLayout = SetRomLayout { shortname: "aurailjd", regions: RL142 };
static E448: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13000.a2",
        size: 0x40000,
        crc32: 0xFA72E415,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12999.a1",
        size: 0x40000,
        crc32: 0x0AF75927,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R143: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E448 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E293 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E294 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E295 },
];
static RL143: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O52 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O47 },
];
static SET_MVPD: RomSetDesc = RomSetDesc {
    shortname: "mvpd",
    parent: Some("mvp"),
    bios: None,
    description: "MVP (set 2, US) (bootleg of FD1094 317-0143 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R143,
};
static LAY_MVPD: SetRomLayout = SetRomLayout { shortname: "mvpd", regions: RL143 };
static E449: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12967.a7",
        size: 0x20000,
        crc32: 0x7EB52B77,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12965.a5",
        size: 0x20000,
        crc32: 0x62C961B0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12968.a8",
        size: 0x20000,
        crc32: 0x91C772AC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12966.a6",
        size: 0x20000,
        crc32: 0x39365A79,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R144: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E449 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E298 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E299 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E300 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL144: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_MVPJD: RomSetDesc = RomSetDesc {
    shortname: "mvpjd",
    parent: Some("mvp"),
    bios: None,
    description: "MVP (set 1, Japan) (bootleg of FD1094 317-0142 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R144,
};
static LAY_MVPJD: SetRomLayout = SetRomLayout { shortname: "mvpjd", regions: RL144 };
static E450: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13921a.a7",
        size: 0x20000,
        crc32: 0x92947867,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13919a.a5",
        size: 0x20000,
        crc32: 0x30F131FB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13922a.a8",
        size: 0x20000,
        crc32: 0xF0F75329,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13920a.a6",
        size: 0x20000,
        crc32: 0xA3721AAB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R145: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E450 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E209 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E210 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E211 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL145: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O42 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_COTTOND: RomSetDesc = RomSetDesc {
    shortname: "cottond",
    parent: Some("cotton"),
    bios: None,
    description: "Cotton (set 4, World) (bootleg of FD1094 317-0181a set)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R145,
};
static LAY_COTTOND: SetRomLayout = SetRomLayout { shortname: "cottond", regions: RL145 };
static E451: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_cotton.a7",
        size: 0x20000,
        crc32: 0xF6B585CA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_cotton.a5",
        size: 0x20000,
        crc32: 0x6B328522,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_cotton.a8",
        size: 0x20000,
        crc32: 0xF9147B71,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_cotton.a6",
        size: 0x20000,
        crc32: 0x10365DE4,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R146: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E451 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E209 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E210 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E211 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL146: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O42 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_COTTONUD: RomSetDesc = RomSetDesc {
    shortname: "cottonud",
    parent: Some("cotton"),
    bios: None,
    description: "Cotton (set 3, US) (bootleg of FD1094 317-0180 set)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R146,
};
static LAY_COTTONUD: SetRomLayout = SetRomLayout { shortname: "cottonud", regions: RL146 };
static E452: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13858a.a7",
        size: 0x20000,
        crc32: 0xF048FBA4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13856a.a5",
        size: 0x20000,
        crc32: 0x04F5BBE1,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13859a.a8",
        size: 0x20000,
        crc32: 0xFC259BEF,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13857a.a6",
        size: 0x20000,
        crc32: 0xE191E939,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R147: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E452 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E209 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E216 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E217 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL147: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O42 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_COTTONJAD: RomSetDesc = RomSetDesc {
    shortname: "cottonjad",
    parent: Some("cotton"),
    bios: None,
    description: "Cotton (set 1, Japan, Rev A) (bootleg of FD1094 317-0179a set)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R147,
};
static LAY_COTTONJAD: SetRomLayout = SetRomLayout { shortname: "cottonjad", regions: RL147 };
static E453: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13858b.a7",
        size: 0x20000,
        crc32: 0x739ACF3B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13856b.a5",
        size: 0x20000,
        crc32: 0x19597B1F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13859b.a8",
        size: 0x20000,
        crc32: 0x10548C39,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13857b.a6",
        size: 0x20000,
        crc32: 0x6D289F3E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R148: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E453 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E209 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E216 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E217 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL148: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O42 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_COTTONJD: RomSetDesc = RomSetDesc {
    shortname: "cottonjd",
    parent: Some("cotton"),
    bios: None,
    description: "Cotton (set 2, Japan, Rev B) (bootleg of FD1094 317-0179b set)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R148,
};
static LAY_COTTONJD: SetRomLayout = SetRomLayout { shortname: "cottonjd", regions: RL148 };
static E454: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12517.a7",
        size: 0x20000,
        crc32: 0x7E90B39D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12516.a5",
        size: 0x20000,
        crc32: 0x34AFC1FD,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12458.a8",
        size: 0x20000,
        crc32: 0xE7C7476A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12456.a6",
        size: 0x20000,
        crc32: 0x25DC2EAF,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R149: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E454 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E194 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E195 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E196 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL149: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_BAYROUTED: RomSetDesc = RomSetDesc {
    shortname: "bayrouted",
    parent: Some("bayroute"),
    bios: None,
    description: "Bay Route (set 3, World) (bootleg of FD1094 317-0116 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R149,
};
static LAY_BAYROUTED: SetRomLayout = SetRomLayout { shortname: "bayrouted", regions: RL149 };
static E455: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12457.a7",
        size: 0x20000,
        crc32: 0x43E9011C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12455.a5",
        size: 0x20000,
        crc32: 0x8F56AE92,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12458.a8",
        size: 0x20000,
        crc32: 0xE7C7476A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12456.a6",
        size: 0x20000,
        crc32: 0x25DC2EAF,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R150: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E455 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E194 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E195 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E196 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL150: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_BAYROUTEJD: RomSetDesc = RomSetDesc {
    shortname: "bayroutejd",
    parent: Some("bayroute"),
    bios: None,
    description: "Bay Route (set 2, Japan) (bootleg of FD1094 317-0115 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R150,
};
static LAY_BAYROUTEJD: SetRomLayout = SetRomLayout { shortname: "bayroutejd", regions: RL150 };
static E456: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-11939.a4",
        size: 0x10000,
        crc32: 0x42DB9082,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11936.a1",
        size: 0x10000,
        crc32: 0x8A0C126C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11940.a5",
        size: 0x10000,
        crc32: 0xE490BB47,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11937.a2",
        size: 0x10000,
        crc32: 0xF1C07E10,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11941.a6",
        size: 0x10000,
        crc32: 0x4DF2D451,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11938.a3",
        size: 0x10000,
        crc32: 0x07C08D47,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static R151: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0x00, entries: E456 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E254 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E255 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E256 },
];
static RL151: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x60000, fill_byte: 0x00, ops: O39 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
];
static SET_EXCTLEAGD: RomSetDesc = RomSetDesc {
    shortname: "exctleagd",
    parent: Some("exctleag"),
    bios: None,
    description: "Excite League (bootleg of FD1094 317-0079 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R151,
};
static LAY_EXCTLEAGD: SetRomLayout = SetRomLayout { shortname: "exctleagd", regions: RL151 };
static E457: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-11342.a4",
        size: 0x10000,
        crc32: 0x089158EF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11340.a1",
        size: 0x10000,
        crc32: 0x253CBD27,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11343.a5",
        size: 0x10000,
        crc32: 0xEDFEB7D4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11341.a2",
        size: 0x10000,
        crc32: 0x0338F771,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static R152: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E457 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E353 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E354 },
    RomRegionDesc { name: "soundcpu", total_size: 0x18000, fill_byte: 0x00, entries: E355 },
];
static RL152: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O55 },
];
static SET_SONICBOMD: RomSetDesc = RomSetDesc {
    shortname: "sonicbomd",
    parent: Some("sonicbom"),
    bios: None,
    description: "Sonic Boom (bootleg of FD1094 317-0053 set)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R152,
};
static LAY_SONICBOMD: SetRomLayout = SetRomLayout { shortname: "sonicbomd", regions: RL152 };
static E458: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13348.a7",
        size: 0x10000,
        crc32: 0x3A96BDCD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13347.a5",
        size: 0x10000,
        crc32: 0x99FDDEF0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R153: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E458 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E321 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E322 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E323 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL153: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O38 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_RYUKYUD: RomSetDesc = RomSetDesc {
    shortname: "ryukyud",
    parent: Some("ryukyu"),
    bios: None,
    description: "RyuKyu (Japan) (bootleg of FD1094 317-5023 set)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R153,
};
static LAY_RYUKYUD: SetRomLayout = SetRomLayout { shortname: "ryukyud", regions: RL153 };
static E459: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-11152.a7",
        size: 0x20000,
        crc32: 0x3672978A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11153.a5",
        size: 0x20000,
        crc32: 0x804B65BC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R154: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E459 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E288 },
    RomRegionDesc { name: "sprites", total_size: 0x100000, fill_byte: 0x00, entries: E289 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E290 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL154: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O51 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_HWCHAMPJD: RomSetDesc = RomSetDesc {
    shortname: "hwchampjd",
    parent: Some("hwchamp"),
    bios: None,
    description: "Heavyweight Champ (Japan) (bootleg of FD1094 317-0046 set)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: true,
    regions: R154,
};
static LAY_HWCHAMPJD: SetRomLayout = SetRomLayout { shortname: "hwchampjd", regions: RL154 };
static E460: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-11010.a4",
        size: 0x8000,
        crc32: 0xC4B7CB63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11007.a1",
        size: 0x8000,
        crc32: 0x2AFA84C5,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11011.a5",
        size: 0x8000,
        crc32: 0x7F446B9F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11008.a2",
        size: 0x8000,
        crc32: 0x34824D3B,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11012.a6",
        size: 0x8000,
        crc32: 0x3992F159,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-11009.a3",
        size: 0x8000,
        crc32: 0xDF199999,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R155: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E460 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E204 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E205 },
    RomRegionDesc { name: "soundcpu", total_size: 0x10000, fill_byte: 0x00, entries: E206 },
];
static RL155: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x30000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O41 },
];
static SET_BULLETD: RomSetDesc = RomSetDesc {
    shortname: "bulletd",
    parent: Some("bullet"),
    bios: None,
    description: "Bullet (bootleg of FD1094 317-0041 set)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R155,
};
static LAY_BULLETD: SetRomLayout = SetRomLayout { shortname: "bulletd", regions: RL155 };
static E461: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12659.a2",
        size: 0x40000,
        crc32: 0x3157F69D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12658.a1",
        size: 0x40000,
        crc32: 0x0FEB544B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R156: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E461 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E240 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E241 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E242 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL156: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O47 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ESWATD: RomSetDesc = RomSetDesc {
    shortname: "eswatd",
    parent: Some("eswat"),
    bios: None,
    description: "Cyber Police ESWAT (set 4, World) (bootleg of FD1094 317-0130 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R156,
};
static LAY_ESWATD: SetRomLayout = SetRomLayout { shortname: "eswatd", regions: RL156 };
static E462: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12657.a2",
        size: 0x40000,
        crc32: 0x85B42ECC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12656.a1",
        size: 0x40000,
        crc32: 0x0509949F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R157: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E462 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E240 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E241 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E242 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL157: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O47 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ESWATUD: RomSetDesc = RomSetDesc {
    shortname: "eswatud",
    parent: Some("eswat"),
    bios: None,
    description: "Cyber Police ESWAT (set 3, US) (bootleg of FD1094 317-0129 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R157,
};
static LAY_ESWATUD: SetRomLayout = SetRomLayout { shortname: "eswatud", regions: RL157 };
static E463: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12615.a2",
        size: 0x40000,
        crc32: 0x5103480E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12614.a1",
        size: 0x40000,
        crc32: 0x51F404A5,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R158: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E463 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E240 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E241 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E242 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL158: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O47 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ESWATJD: RomSetDesc = RomSetDesc {
    shortname: "eswatjd",
    parent: Some("eswat"),
    bios: None,
    description: "Cyber Police ESWAT (set 2, Japan) (bootleg of FD1094 317-0128 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R158,
};
static LAY_ESWATJD: SetRomLayout = SetRomLayout { shortname: "eswatjd", regions: RL158 };
static E464: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12683.a7",
        size: 0x20000,
        crc32: 0x4F9D7A85,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12681.a5",
        size: 0x20000,
        crc32: 0x3E113AF2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12684.a8",
        size: 0x20000,
        crc32: 0x2E5B866B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12682.a6",
        size: 0x20000,
        crc32: 0x8E1F57D2,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R159: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E464 },
    RomRegionDesc { name: "tiles", total_size: 0x90000, fill_byte: 0x00, entries: E249 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E250 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E251 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL159: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O48 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O49 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_ESWATJ1D: RomSetDesc = RomSetDesc {
    shortname: "eswatj1d",
    parent: Some("eswat"),
    bios: None,
    description: "Cyber Police ESWAT (set 1, Japan) (bootleg of FD1094 317-0131 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R159,
};
static LAY_ESWATJ1D: SetRomLayout = SetRomLayout { shortname: "eswatj1d", regions: RL159 };
static E465: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12543.ic2",
        size: 0x40000,
        crc32: 0xE3089080,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12542.ic1",
        size: 0x40000,
        crc32: 0x1E84364B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R160: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E465 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E264 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E265 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E266 },
];
static RL160: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O36 },
];
static SET_GOLDNAXEUD: RomSetDesc = RomSetDesc {
    shortname: "goldnaxeud",
    parent: Some("goldnaxe"),
    bios: None,
    description: "Golden Axe (set 5, US) (bootleg of FD1094 317-0122 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R160,
};
static LAY_GOLDNAXEUD: SetRomLayout = SetRomLayout { shortname: "goldnaxeud", regions: RL160 };
static E466: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12525.a7",
        size: 0x20000,
        crc32: 0xF8DBAE51,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12524.a5",
        size: 0x20000,
        crc32: 0x908E4159,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12521.a8",
        size: 0x20000,
        crc32: 0x5001D713,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12519.a6",
        size: 0x20000,
        crc32: 0x4438CA8E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R161: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E466 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E272 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E273 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E274 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL161: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_GOLDNAXE3D: RomSetDesc = RomSetDesc {
    shortname: "goldnaxe3d",
    parent: Some("goldnaxe"),
    bios: None,
    description: "Golden Axe (set 3, World) (bootleg of FD1094 317-0120 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R161,
};
static LAY_GOLDNAXE3D: SetRomLayout = SetRomLayout { shortname: "goldnaxe3d", regions: RL161 };
static E467: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12389.ic2",
        size: 0x40000,
        crc32: 0x0C443D5E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12388.ic1",
        size: 0x40000,
        crc32: 0x841D70ED,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R162: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E467 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E264 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E265 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E266 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL162: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x90000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_GOLDNAXE1D: RomSetDesc = RomSetDesc {
    shortname: "goldnaxe1d",
    parent: Some("goldnaxe"),
    bios: None,
    description: "Golden Axe (set 1, World) (bootleg of FD1094 317-0110 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R162,
};
static LAY_GOLDNAXE1D: SetRomLayout = SetRomLayout { shortname: "goldnaxe1d", regions: RL162 };
static E468: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12540.a7",
        size: 0x20000,
        crc32: 0x601BB784,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12539.a5",
        size: 0x20000,
        crc32: 0xC76C0969,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12521.a8",
        size: 0x20000,
        crc32: 0x5001D713,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12519.a6",
        size: 0x20000,
        crc32: 0x4438CA8E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R163: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E468 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E272 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E273 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E274 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL163: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O36 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_GOLDNAXEJD: RomSetDesc = RomSetDesc {
    shortname: "goldnaxejd",
    parent: Some("goldnaxe"),
    bios: None,
    description: "Golden Axe (set 4, Japan) (bootleg of FD1094 317-0121 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R163,
};
static LAY_GOLDNAXEJD: SetRomLayout = SetRomLayout { shortname: "goldnaxejd", regions: RL163 };
static E469: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-11871.a4",
        size: 0x10000,
        crc32: 0xF009C017,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11870.a1",
        size: 0x10000,
        crc32: 0x9CD5F12F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R164: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E469 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E303 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E304 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E305 },
];
static RL164: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
];
static SET_PASSSHTD: RomSetDesc = RomSetDesc {
    shortname: "passshtd",
    parent: Some("passsht"),
    bios: None,
    description: "Passing Shot (World, 2 Players) (bootleg of FD1094 317-0080 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R164,
};
static LAY_PASSSHTD: SetRomLayout = SetRomLayout { shortname: "passshtd", regions: RL164 };
static E470: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_8.a4",
        size: 0x10000,
        crc32: 0x6D63BF18,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_5.a1",
        size: 0x10000,
        crc32: 0xFD4D0419,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R165: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E470 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E303 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E304 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E305 },
];
static RL165: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
];
static SET_PASSSHTAD: RomSetDesc = RomSetDesc {
    shortname: "passshtad",
    parent: Some("passsht"),
    bios: None,
    description: "Passing Shot (World, 4 Players) (bootleg of FD1094 317-0074 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R165,
};
static LAY_PASSSHTAD: SetRomLayout = SetRomLayout { shortname: "passshtad", regions: RL165 };
static E471: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-11853.a4",
        size: 0x10000,
        crc32: 0xAF289531,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-11852.a1",
        size: 0x10000,
        crc32: 0xCE765977,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static R166: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E471 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E303 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E304 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E305 },
];
static RL166: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O23 },
];
static SET_PASSSHTJD: RomSetDesc = RomSetDesc {
    shortname: "passshtjd",
    parent: Some("passsht"),
    bios: None,
    description: "Passing Shot (Japan, 4 Players) (bootleg of FD1094 317-0070 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R166,
};
static LAY_PASSSHTJD: SetRomLayout = SetRomLayout { shortname: "passshtjd", regions: RL166 };
static E472: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12131.a7",
        size: 0x20000,
        crc32: 0x64E864B1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12128.a5",
        size: 0x20000,
        crc32: 0x1B0FDAEC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R167: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E472 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E396 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E136 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E397 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL167: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O57 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_WB34D: RomSetDesc = RomSetDesc {
    shortname: "wb34d",
    parent: Some("wb3"),
    bios: None,
    description: "Wonder Boy III - Monster Lair (set 4, Japan, System 16B) (bootleg of FD1094 317-0087 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R167,
};
static LAY_WB34D: SetRomLayout = SetRomLayout { shortname: "wb34d", regions: RL167 };
static E473: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12137.a7",
        size: 0x20000,
        crc32: 0x18A898AF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12136.a5",
        size: 0x20000,
        crc32: 0xE3D21248,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R168: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E473 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E396 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E136 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E397 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL168: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O57 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_WB33D: RomSetDesc = RomSetDesc {
    shortname: "wb33d",
    parent: Some("wb3"),
    bios: None,
    description: "Wonder Boy III - Monster Lair (set 3, World, System 16B) (bootleg of FD1094 317-0089 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R168,
};
static LAY_WB33D: SetRomLayout = SetRomLayout { shortname: "wb33d", regions: RL168 };
static E474: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12098.a1",
        size: 0x10000,
        crc32: 0x41A46E75,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12100.a4",
        size: 0x10000,
        crc32: 0x15E3117E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12099.a2",
        size: 0x10000,
        crc32: 0x3E243B45,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12101.a5",
        size: 0x10000,
        crc32: 0x6146492B,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static R169: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E474 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E405 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E136 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E406 },
];
static RL169: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O61 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0x00, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_WB32D: RomSetDesc = RomSetDesc {
    shortname: "wb32d",
    parent: Some("wb3"),
    bios: None,
    description: "Wonder Boy III - Monster Lair (set 2, Japan, System 16B) (bootleg of FD1094 317-0085 set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R169,
};
static LAY_WB32D: SetRomLayout = SetRomLayout { shortname: "wb32d", regions: RL169 };
static E475: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12370.a7",
        size: 0x20000,
        crc32: 0xF4D09243,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12369.a5",
        size: 0x20000,
        crc32: 0xD5F5E59A,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12146.a8",
        size: 0x20000,
        crc32: 0xB77BA665,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12144.a6",
        size: 0x20000,
        crc32: 0xDDF075CB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R170: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E475 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E408 },
    RomRegionDesc { name: "sprites", total_size: 0x160000, fill_byte: 0x00, entries: E409 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E410 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL170: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x180000, fill_byte: 0x00, ops: O62 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_WRESTWAR2D: RomSetDesc = RomSetDesc {
    shortname: "wrestwar2d",
    parent: Some("wrestwar"),
    bios: None,
    description: "Wrestle War (set 2, World) (bootleg of FD1094 317-0102 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R170,
};
static LAY_WRESTWAR2D: SetRomLayout = SetRomLayout { shortname: "wrestwar2d", regions: RL170 };
static E476: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12145.a7",
        size: 0x20000,
        crc32: 0x6A50D373,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12143.a5",
        size: 0x20000,
        crc32: 0x02E24543,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12146.a8",
        size: 0x20000,
        crc32: 0xB77BA665,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12144.a6",
        size: 0x20000,
        crc32: 0xDDF075CB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static R171: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E476 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E408 },
    RomRegionDesc { name: "sprites", total_size: 0x160000, fill_byte: 0x00, entries: E409 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E410 },
    RomRegionDesc { name: "plds", total_size: 0xEB, fill_byte: 0x00, entries: E167 },
];
static RL171: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O33 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O27 },
    RegionLayout { name: "sprites", logical_size: 0x180000, fill_byte: 0x00, ops: O62 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O29 },
    RegionLayout { name: "plds", logical_size: 0x100, fill_byte: 0x00, ops: O30 },
];
static SET_WRESTWAR1D: RomSetDesc = RomSetDesc {
    shortname: "wrestwar1d",
    parent: Some("wrestwar"),
    bios: None,
    description: "Wrestle War (set 1, Japan) (bootleg of FD1094 317-0090 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R171,
};
static LAY_WRESTWAR1D: SetRomLayout = SetRomLayout { shortname: "wrestwar1d", regions: RL171 };
static E477: &[RomEntry] = &[
    RomEntry { name: "de1", size: 0x8000, crc32: 0x56F6FD26, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "do1",
        size: 0x8000,
        crc32: 0x549C759F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "de2",
        size: 0x8000,
        crc32: 0xB0A9AD05,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "do2",
        size: 0x8000,
        crc32: 0x54B7EC04,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "de3",
        size: 0x8000,
        crc32: 0x8EE2C287,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "do3",
        size: 0x8000,
        crc32: 0x193E4231,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E478: &[RomEntry] = &[
    RomEntry { name: "pe1", size: 0x8000, crc32: 0xF0A190C0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "po1",
        size: 0x8000,
        crc32: 0xF68C4D0E,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe2",
        size: 0x8000,
        crc32: 0x109C9AFD,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "po2",
        size: 0x8000,
        crc32: 0x6D614E76,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe3",
        size: 0x8000,
        crc32: 0x589E2CFE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "po3",
        size: 0x8000,
        crc32: 0x57BA57B2,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R172: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E477 },
    RomRegionDesc { name: "maincpux", total_size: 0x30000, fill_byte: 0x00, entries: E478 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E332 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E328 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E335 },
];
static RL172: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "maincpux", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_SDIBL2: RomSetDesc = RomSetDesc {
    shortname: "sdibl2",
    parent: Some("sdi"),
    bios: None,
    description: "SDI - Strategic Defense Initiative (bootleg, set 1)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R172,
};
static LAY_SDIBL2: SetRomLayout = SetRomLayout { shortname: "sdibl2", regions: RL172 };
static E479: &[RomEntry] = &[
    RomEntry { name: "de1a", size: 0x8000, crc32: 0x3908C6A0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "do1a",
        size: 0x8000,
        crc32: 0xCD7B7750,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "de2a",
        size: 0x8000,
        crc32: 0xF45F6935,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "do2a",
        size: 0x8000,
        crc32: 0xD3D3EFAA,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "de3",
        size: 0x8000,
        crc32: 0x8EE2C287,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "do3",
        size: 0x8000,
        crc32: 0x193E4231,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E480: &[RomEntry] = &[
    RomEntry { name: "pe1a", size: 0x8000, crc32: 0xE4D8F399, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "po1a",
        size: 0x8000,
        crc32: 0x910F9532,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe2a",
        size: 0x8000,
        crc32: 0x76A261B1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "po2a",
        size: 0x8000,
        crc32: 0x2CD18DA8,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe3a",
        size: 0x8000,
        crc32: 0x19120B62,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "po3a",
        size: 0x8000,
        crc32: 0x4DCE4361,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R173: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E479 },
    RomRegionDesc { name: "maincpux", total_size: 0x30000, fill_byte: 0x00, entries: E480 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E332 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E328 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E335 },
];
static RL173: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "maincpux", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_SDIBL3: RomSetDesc = RomSetDesc {
    shortname: "sdibl3",
    parent: Some("sdi"),
    bios: None,
    description: "SDI - Strategic Defense Initiative (bootleg, set 2)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R173,
};
static LAY_SDIBL3: SetRomLayout = SetRomLayout { shortname: "sdibl3", regions: RL173 };
static E481: &[RomEntry] = &[
    RomEntry { name: "de1b", size: 0x8000, crc32: 0x8045BFD1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "do1b",
        size: 0x8000,
        crc32: 0x8F86F2AD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "de2b",
        size: 0x8000,
        crc32: 0x1B284AFD,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "do2b",
        size: 0x8000,
        crc32: 0x8C979A2B,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "de3",
        size: 0x8000,
        crc32: 0x8EE2C287,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "do3",
        size: 0x8000,
        crc32: 0x193E4231,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E482: &[RomEntry] = &[
    RomEntry { name: "pe1b", size: 0x8000, crc32: 0xABA84F5E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "po1b",
        size: 0x8000,
        crc32: 0x249278A3,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe2b",
        size: 0x8000,
        crc32: 0x480D4379,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "po2b",
        size: 0x8000,
        crc32: 0xF27EAE0B,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe3a",
        size: 0x8000,
        crc32: 0x19120B62,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "po3a",
        size: 0x8000,
        crc32: 0x4DCE4361,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R174: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E481 },
    RomRegionDesc { name: "maincpux", total_size: 0x30000, fill_byte: 0x00, entries: E482 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E332 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E328 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E335 },
];
static RL174: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "maincpux", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_SDIBL4: RomSetDesc = RomSetDesc {
    shortname: "sdibl4",
    parent: Some("sdi"),
    bios: None,
    description: "SDI - Strategic Defense Initiative (bootleg, set 3)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R174,
};
static LAY_SDIBL4: SetRomLayout = SetRomLayout { shortname: "sdibl4", regions: RL174 };
static E483: &[RomEntry] = &[
    RomEntry { name: "de1c", size: 0x8000, crc32: 0x3E3D4CC1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "do1c",
        size: 0x8000,
        crc32: 0xA71AD68C,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "de2c",
        size: 0x8000,
        crc32: 0x770BBEC5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "do2c",
        size: 0x8000,
        crc32: 0x0F1F339F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "de3",
        size: 0x8000,
        crc32: 0x8EE2C287,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "do3",
        size: 0x8000,
        crc32: 0x193E4231,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static E484: &[RomEntry] = &[
    RomEntry { name: "pe1c", size: 0x8000, crc32: 0xD7D444D5, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "po1c",
        size: 0x8000,
        crc32: 0x1BC879DD,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe2c",
        size: 0x8000,
        crc32: 0x5CD1BFC8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "po2c",
        size: 0x8000,
        crc32: 0xB404D1BE,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe3a",
        size: 0x8000,
        crc32: 0x19120B62,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "po3a",
        size: 0x8000,
        crc32: 0x4DCE4361,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R175: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E483 },
    RomRegionDesc { name: "maincpux", total_size: 0x30000, fill_byte: 0x00, entries: E484 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E332 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E328 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E335 },
];
static RL175: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "maincpux", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_SDIBL5: RomSetDesc = RomSetDesc {
    shortname: "sdibl5",
    parent: Some("sdi"),
    bios: None,
    description: "SDI - Strategic Defense Initiative (bootleg, set 4)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R175,
};
static LAY_SDIBL5: SetRomLayout = SetRomLayout { shortname: "sdibl5", regions: RL175 };
static E485: &[RomEntry] = &[
    RomEntry { name: "pe1d", size: 0x8000, crc32: 0xC8B9E556, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "po1d",
        size: 0x8000,
        crc32: 0x38EAEEB1,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe2c",
        size: 0x8000,
        crc32: 0x5CD1BFC8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "po2c",
        size: 0x8000,
        crc32: 0xB404D1BE,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe3a",
        size: 0x8000,
        crc32: 0x19120B62,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "po3d",
        size: 0x8000,
        crc32: 0xB1E5C2F1,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static R176: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0x00, entries: E483 },
    RomRegionDesc { name: "maincpux", total_size: 0x30000, fill_byte: 0x00, entries: E485 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E332 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0x00, entries: E328 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E335 },
];
static RL176: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "maincpux", logical_size: 0x40000, fill_byte: 0x00, ops: O0 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x60000, fill_byte: 0x00, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_SDIBL6: RomSetDesc = RomSetDesc {
    shortname: "sdibl6",
    parent: Some("sdi"),
    bios: None,
    description: "SDI - Strategic Defense Initiative (bootleg, set 5)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R176,
};
static LAY_SDIBL6: SetRomLayout = SetRomLayout { shortname: "sdibl6", regions: RL176 };
static E486: &[RomEntry] = &[
    RomEntry {
        name: "flpoint.003",
        size: 0x10000,
        crc32: 0x4D6DF514,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "flpoint.002",
        size: 0x10000,
        crc32: 0x4DFF2EE8,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E487: &[RomEntry] = &[
    RomEntry {
        name: "flpoint.006",
        size: 0x10000,
        crc32: 0xC539727D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "flpoint.005",
        size: 0x10000,
        crc32: 0x82C0B8B0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "flpoint.004",
        size: 0x10000,
        crc32: 0x522426AE,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E488: &[RomEntry] = &[
    RomEntry {
        name: "12596.bin",
        size: 0x10000,
        crc32: 0x4A4041F3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12597.bin",
        size: 0x10000,
        crc32: 0x6961E676,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E489: &[RomEntry] = &[RomEntry {
    name: "flpoint.001",
    size: 0x8000,
    crc32: 0xC5B8E0FE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R177: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E486 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E487 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E488 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E489 },
];
static RL177: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0xC0000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O50 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_FPOINTBL: RomSetDesc = RomSetDesc {
    shortname: "fpointbl",
    parent: Some("fpoint"),
    bios: None,
    description: "Flash Point (World, bootleg)",
    year: "1989",
    manufacturer: "bootleg (Datsu)",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R177,
};
static LAY_FPOINTBL: SetRomLayout = SetRomLayout { shortname: "fpointbl", regions: RL177 };
static E490: &[RomEntry] = &[
    RomEntry {
        name: "boot2.003",
        size: 0x10000,
        crc32: 0x6C00D1B0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boot2.002",
        size: 0x10000,
        crc32: 0xC1FCD704,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E491: &[RomEntry] = &[
    RomEntry {
        name: "82s129.1",
        size: 0x100,
        crc32: 0xA7C22D96,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s123.2",
        size: 0x20,
        crc32: 0x58BCF8BD,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static O71: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x100, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x100, dst_off: 0x100, len: 0x20, mode: ChunkMode::Linear },
];
static E492: &[RomEntry] = &[
    RomEntry {
        name: "fpointbj_gal16v8_1.bin",
        size: 0x117,
        crc32: 0xBA7F292C,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "fpointbj_gal16v8_3.bin",
        size: 0x117,
        crc32: 0xCE1AB1E1,
        offset: 0x117,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "fpointbj_gal20v8.bin",
        size: 0x19D,
        crc32: 0x00000000,
        offset: 0x22E,
        flags: RomFlags::OPTIONAL.with(RomFlags::NO_DUMP),
    },
];
static O72: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x117, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x117, dst_off: 0x200, len: 0x117, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x22E, dst_off: 0x400, len: 0x19D, mode: ChunkMode::Linear },
];
static R178: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E490 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E487 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E488 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E489 },
    RomRegionDesc { name: "proms", total_size: 0x120, fill_byte: 0x00, entries: E491 },
    RomRegionDesc { name: "plds", total_size: 0x3CB, fill_byte: 0x00, entries: E492 },
];
static RL178: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0xC0000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O50 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "proms", logical_size: 0x120, fill_byte: 0x00, ops: O71 },
    RegionLayout { name: "plds", logical_size: 0x600, fill_byte: 0x00, ops: O72 },
];
static SET_FPOINTBJ: RomSetDesc = RomSetDesc {
    shortname: "fpointbj",
    parent: Some("fpoint"),
    bios: None,
    description: "Flash Point (Japan, bootleg set 1)",
    year: "1989",
    manufacturer: "bootleg (Datsu)",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R178,
};
static LAY_FPOINTBJ: SetRomLayout = SetRomLayout { shortname: "fpointbj", regions: RL178 };
static E493: &[RomEntry] = &[
    RomEntry {
        name: "pass3_2p.bin",
        size: 0x10000,
        crc32: 0x26BB9299,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pass4_2p.bin",
        size: 0x10000,
        crc32: 0x06AC6D5D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E494: &[RomEntry] = &[
    RomEntry {
        name: "opr11854.b9",
        size: 0x10000,
        crc32: 0xD31C0B6C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr11855.b10",
        size: 0x10000,
        crc32: 0xB78762B4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr11856.b11",
        size: 0x10000,
        crc32: 0xEA49F666,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E495: &[RomEntry] = &[
    RomEntry {
        name: "opr11862.b1",
        size: 0x10000,
        crc32: 0xB6E94727,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr11865.b5",
        size: 0x10000,
        crc32: 0x17E8D5D5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr11863.b2",
        size: 0x10000,
        crc32: 0x3E670098,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr11866.b6",
        size: 0x10000,
        crc32: 0x50EB71CC,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr11864.b3",
        size: 0x10000,
        crc32: 0x05733CA8,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr11867.b7",
        size: 0x10000,
        crc32: 0x81E49697,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E496: &[RomEntry] = &[
    RomEntry {
        name: "epr11857.a7",
        size: 0x8000,
        crc32: 0x789EDC06,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr11858.a8",
        size: 0x8000,
        crc32: 0x08AB0018,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr11859.a9",
        size: 0x8000,
        crc32: 0x8673E01B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr11860.a10",
        size: 0x8000,
        crc32: 0x10263746,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr11861.a11",
        size: 0x8000,
        crc32: 0x38B54A71,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static O73: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x8000, dst_off: 0x10000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x18000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x18000, dst_off: 0x20000, len: 0x8000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x28000, len: 0x8000, mode: ChunkMode::Linear },
];
static R179: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0x00, entries: E493 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E494 },
    RomRegionDesc { name: "sprites", total_size: 0x60000, fill_byte: 0xFF, entries: E495 },
    RomRegionDesc { name: "soundcpu", total_size: 0x28000, fill_byte: 0x00, entries: E496 },
];
static RL179: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x80000, fill_byte: 0xFF, ops: O53 },
    RegionLayout { name: "soundcpu", logical_size: 0x30000, fill_byte: 0x00, ops: O73 },
];
static SET_PASSSHTB: RomSetDesc = RomSetDesc {
    shortname: "passshtb",
    parent: Some("passsht"),
    bios: None,
    description: "Passing Shot (2 Players) (bootleg)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R179,
};
static LAY_PASSSHTB: SetRomLayout = SetRomLayout { shortname: "passshtb", regions: RL179 };
static E497: &[RomEntry] = &[
    RomEntry {
        name: "wb3_03",
        size: 0x10000,
        crc32: 0x0019AB3B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wb3_05",
        size: 0x10000,
        crc32: 0x196E17EE,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wb3_02",
        size: 0x10000,
        crc32: 0xC87350CB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wb3_04",
        size: 0x10000,
        crc32: 0x565D5035,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E498: &[RomEntry] = &[
    RomEntry {
        name: "wb3_14",
        size: 0x10000,
        crc32: 0xD3F20BCA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wb3_15",
        size: 0x10000,
        crc32: 0x96FF9D52,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wb3_16",
        size: 0x10000,
        crc32: 0xAFAF0D31,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E499: &[RomEntry] = &[
    RomEntry {
        name: "epr12090.b1",
        size: 0x10000,
        crc32: 0xAEEECFCA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr12094.b5",
        size: 0x10000,
        crc32: 0x615E4927,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr12091.b2",
        size: 0x10000,
        crc32: 0x8409A243,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr12095.b6",
        size: 0x10000,
        crc32: 0xE774EC2C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr12092.b3",
        size: 0x10000,
        crc32: 0x5C2F0D90,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr12096.b7",
        size: 0x10000,
        crc32: 0x0CD59D6E,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr12093.b4",
        size: 0x10000,
        crc32: 0x4891E7BB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr12097.b8",
        size: 0x10000,
        crc32: 0xE645902C,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E500: &[RomEntry] = &[RomEntry {
    name: "epr12127.a10",
    size: 0x8000,
    crc32: 0x0BB901BB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R180: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E497 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E498 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0xFF, entries: E499 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E500 },
];
static RL180: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0xFF, ops: O22 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
];
static SET_WB3BBL: RomSetDesc = RomSetDesc {
    shortname: "wb3bbl",
    parent: Some("wb3"),
    bios: None,
    description: "Wonder Boy III - Monster Lair (bootleg)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R180,
};
static LAY_WB3BBL: SetRomLayout = SetRomLayout { shortname: "wb3bbl", regions: RL180 };
static E501: &[RomEntry] = &[
    RomEntry {
        name: "dduxb03.bin",
        size: 0x20000,
        crc32: 0xE7526012,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb05.bin",
        size: 0x20000,
        crc32: 0x459D1237,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb02.bin",
        size: 0x20000,
        crc32: 0xD8ED3132,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb04.bin",
        size: 0x20000,
        crc32: 0x30C6CB92,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static O74: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x1, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x80000, len: 0x20000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x80001, len: 0x20000, mode: ChunkMode::Byte16 },
];
static E502: &[RomEntry] = &[
    RomEntry {
        name: "dduxb14.bin",
        size: 0x10000,
        crc32: 0x664BD135,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb15.bin",
        size: 0x10000,
        crc32: 0xCE0D2B30,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb16.bin",
        size: 0x10000,
        crc32: 0x6DE95434,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E503: &[RomEntry] = &[
    RomEntry {
        name: "dduxb06.bin",
        size: 0x10000,
        crc32: 0xB0079E99,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb10.bin",
        size: 0x10000,
        crc32: 0x0BE3AEE5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb07.bin",
        size: 0x10000,
        crc32: 0x0217369C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb11.bin",
        size: 0x10000,
        crc32: 0xCFB2AF18,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb08.bin",
        size: 0x10000,
        crc32: 0x8844F336,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb12.bin",
        size: 0x10000,
        crc32: 0x28CE9B15,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb09.bin",
        size: 0x10000,
        crc32: 0x6B64F665,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb13.bin",
        size: 0x10000,
        crc32: 0xEFE57759,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static O75: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x60000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0x60001, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E504: &[RomEntry] = &[RomEntry {
    name: "dduxb01.bin",
    size: 0x8000,
    crc32: 0x0DBEF0D7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E505: &[RomEntry] = &[
    RomEntry {
        name: "dduxb_5_82s129.b1",
        size: 0x100,
        crc32: 0xA7C22D96,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dduxb_4_18s030.a17",
        size: 0x20,
        crc32: 0x58BCF8BD,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];
static E506: &[RomEntry] = &[
    RomEntry {
        name: "dduxb_pal16l8.1",
        size: 0x104,
        crc32: 0x3B406587,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "dduxb_p_gal16v8.a18",
        size: 0x117,
        crc32: 0xCE1AB1E1,
        offset: 0x104,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "dduxb_pal20l8.2",
        size: 0x144,
        crc32: 0x09098FBE,
        offset: 0x21B,
        flags: RomFlags::OPTIONAL,
    },
];
static O76: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x104, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x104, dst_off: 0x200, len: 0x117, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x21B, dst_off: 0x400, len: 0x144, mode: ChunkMode::Linear },
];
static R181: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E501 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E502 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: E503 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E504 },
    RomRegionDesc { name: "proms", total_size: 0x120, fill_byte: 0x00, entries: E505 },
    RomRegionDesc { name: "plds", total_size: 0x35F, fill_byte: 0x00, entries: E506 },
];
static RL181: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0xC0000, fill_byte: 0x00, ops: O74 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0x00, ops: O75 },
    RegionLayout { name: "soundcpu", logical_size: 0x10000, fill_byte: 0x00, ops: O3 },
    RegionLayout { name: "proms", logical_size: 0x200, fill_byte: 0x00, ops: O71 },
    RegionLayout { name: "plds", logical_size: 0x600, fill_byte: 0x00, ops: O76 },
];
static SET_DDUXBL: RomSetDesc = RomSetDesc {
    shortname: "dduxbl",
    parent: Some("ddux"),
    bios: None,
    description: "Dynamite Dux (Datsu bootleg)",
    year: "1989",
    manufacturer: "bootleg (Datsu)",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R181,
};
static LAY_DDUXBL: SetRomLayout = SetRomLayout { shortname: "dduxbl", regions: RL181 };
static E507: &[RomEntry] = &[
    RomEntry {
        name: "4.bin",
        size: 0x10000,
        crc32: 0x790B4B3A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x10000,
        crc32: 0x0F65F25D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x10000,
        crc32: 0x65CDD72B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x10000,
        crc32: 0x3393FBC4,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E508: &[RomEntry] = &[
    RomEntry {
        name: "12.bin",
        size: 0x10000,
        crc32: 0xA4967D10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x10000,
        crc32: 0x021E82AB,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x10000,
        crc32: 0x1A26CF3F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.bin",
        size: 0x10000,
        crc32: 0x277EF086,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x10000,
        crc32: 0x661225AF,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x10000,
        crc32: 0xD7019DA7,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static O77: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x30000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x50000, len: 0x10000, mode: ChunkMode::Linear },
];
static E509: &[RomEntry] = &[
    RomEntry {
        name: "18.bin",
        size: 0x10000,
        crc32: 0xF8B3684E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.bin",
        size: 0x10000,
        crc32: 0xAE3C2793,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.bin",
        size: 0x10000,
        crc32: 0x3CCE5419,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "21.bin",
        size: 0x10000,
        crc32: 0x3AF62B55,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.bin",
        size: 0x10000,
        crc32: 0xB0390078,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "20.bin",
        size: 0x10000,
        crc32: 0x2A87744A,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x10000,
        crc32: 0xF3A43FD8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "19.bin",
        size: 0x10000,
        crc32: 0x2FB3E355,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "23.bin",
        size: 0x10000,
        crc32: 0x676BE0CB,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "25.bin",
        size: 0x10000,
        crc32: 0x802CAC94,
        offset: 0x90000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "24.bin",
        size: 0x10000,
        crc32: 0x882864C2,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "26.bin",
        size: 0x10000,
        crc32: 0x76C704D2,
        offset: 0xB0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x10000,
        crc32: 0x339987F7,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.bin",
        size: 0x10000,
        crc32: 0x4FE406AA,
        offset: 0xD0000,
        flags: RomFlags::NONE,
    },
];
static O78: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x60001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0x60000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x90000, dst_off: 0x80000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0xA0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xB0000, dst_off: 0xA0000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xD0000, dst_off: 0xC0000, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E510: &[RomEntry] = &[
    RomEntry {
        name: "1.bin",
        size: 0x10000,
        crc32: 0x67E09DA3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.bin",
        size: 0x10000,
        crc32: 0x7C653D8B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static O79: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x10000, len: 0x10000, mode: ChunkMode::Linear },
];
static R182: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E507 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E508 },
    RomRegionDesc { name: "sprites", total_size: 0xE0000, fill_byte: 0xFF, entries: E509 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: E510 },
];
static RL182: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0xC0000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O77 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0xFF, ops: O78 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O79 },
];
static SET_ALTBEASTBL: RomSetDesc = RomSetDesc {
    shortname: "altbeastbl",
    parent: Some("altbeast"),
    bios: None,
    description: "Altered Beast (Datsu bootleg)",
    year: "1988",
    manufacturer: "bootleg (Datsu)",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R182,
};
static LAY_ALTBEASTBL: SetRomLayout = SetRomLayout { shortname: "altbeastbl", regions: RL182 };
static E511: &[RomEntry] = &[
    RomEntry {
        name: "4.bin",
        size: 0x10000,
        crc32: 0x1BED3505,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x10000,
        crc32: 0x8BFB70E4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x10000,
        crc32: 0x40B0AFEC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x10000,
        crc32: 0x2A9EF382,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static E512: &[RomEntry] = &[
    RomEntry {
        name: "16.bin",
        size: 0x10000,
        crc32: 0xA4967D10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x10000,
        crc32: 0xE091AE2C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.bin",
        size: 0x10000,
        crc32: 0x1A26CF3F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x10000,
        crc32: 0x277EF086,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x10000,
        crc32: 0x661225AF,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x10000,
        crc32: 0xD7019DA7,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];
static E513: &[RomEntry] = &[
    RomEntry {
        name: "20.bin",
        size: 0x10000,
        crc32: 0xF8B3684E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x10000,
        crc32: 0xAE3C2793,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "19.bin",
        size: 0x10000,
        crc32: 0x3CCE5419,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.bin",
        size: 0x10000,
        crc32: 0x3AF62B55,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "18.bin",
        size: 0x10000,
        crc32: 0xB0390078,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x10000,
        crc32: 0x2A87744A,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.bin",
        size: 0x10000,
        crc32: 0xF3A43FD8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x10000,
        crc32: 0x2FB3E355,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22.bin",
        size: 0x10000,
        crc32: 0x676BE0CB,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "25.bin",
        size: 0x10000,
        crc32: 0x802CAC94,
        offset: 0x90000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "23.bin",
        size: 0x10000,
        crc32: 0x882864C2,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "26.bin",
        size: 0x10000,
        crc32: 0x76C704D2,
        offset: 0xB0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "21.bin",
        size: 0x10000,
        crc32: 0x339987F7,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "24.bin",
        size: 0x10000,
        crc32: 0x4FE406AA,
        offset: 0xD0000,
        flags: RomFlags::NONE,
    },
];
static R183: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E511 },
    RomRegionDesc { name: "tiles", total_size: 0x60000, fill_byte: 0x00, entries: E512 },
    RomRegionDesc { name: "sprites", total_size: 0xE0000, fill_byte: 0xFF, entries: E513 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: E510 },
];
static RL183: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0xC0000, fill_byte: 0x00, ops: O11 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O77 },
    RegionLayout { name: "sprites", logical_size: 0x100000, fill_byte: 0xFF, ops: O78 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O79 },
];
static SET_MUTANTWARR: RomSetDesc = RomSetDesc {
    shortname: "mutantwarr",
    parent: Some("altbeast"),
    bios: None,
    description: "Mutant Warrior (Datsu bootleg of Altered Beast)",
    year: "1988",
    manufacturer: "bootleg (Datsu)",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R183,
};
static LAY_MUTANTWARR: SetRomLayout = SetRomLayout { shortname: "mutantwarr", regions: RL183 };
static E514: &[RomEntry] = &[
    RomEntry {
        name: "eswat_c.rom",
        size: 0x10000,
        crc32: 0x1028CC81,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eswat_f.rom",
        size: 0x10000,
        crc32: 0xF7B2D388,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eswat_b.rom",
        size: 0x10000,
        crc32: 0x87C6B1B5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eswat_e.rom",
        size: 0x10000,
        crc32: 0x937DDF9A,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eswat_a.rom",
        size: 0x8000,
        crc32: 0x2AF4FC62,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eswat_d.rom",
        size: 0x8000,
        crc32: 0xB4751E19,
        offset: 0x48000,
        flags: RomFlags::NONE,
    },
];
static O80: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x8000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x48000, dst_off: 0x40001, len: 0x8000, mode: ChunkMode::Byte16 },
];
static E515: &[RomEntry] = &[
    RomEntry { name: "ic19", size: 0x40000, crc32: 0x375A5EC4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic20",
        size: 0x40000,
        crc32: 0x3B8C757E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic21",
        size: 0x40000,
        crc32: 0x3EFCA25C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E516: &[RomEntry] = &[
    RomEntry { name: "ic9", size: 0x40000, crc32: 0x0D1530BF, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic12",
        size: 0x40000,
        crc32: 0x18FF0799,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic10",
        size: 0x40000,
        crc32: 0x32069246,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic13",
        size: 0x40000,
        crc32: 0xA3DFE436,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic11",
        size: 0x40000,
        crc32: 0xF6B096E0,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic14",
        size: 0x40000,
        crc32: 0x6773FEF6,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
];
static E517: &[RomEntry] = &[
    RomEntry { name: "ic8", size: 0x8000, crc32: 0x7EFECF23, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic6",
        size: 0x40000,
        crc32: 0x254347C2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static R184: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x50000, fill_byte: 0x00, entries: E514 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E515 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0x00, entries: E516 },
    RomRegionDesc { name: "soundcpu", total_size: 0x48000, fill_byte: 0x00, entries: E517 },
];
static RL184: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O80 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x1C0000, fill_byte: 0x00, ops: O46 },
    RegionLayout { name: "soundcpu", logical_size: 0x50000, fill_byte: 0x00, ops: O47 },
];
static SET_ESWATBL: RomSetDesc = RomSetDesc {
    shortname: "eswatbl",
    parent: Some("eswat"),
    bios: None,
    description: "Cyber Police ESWAT (bootleg, set 1)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R184,
};
static LAY_ESWATBL: SetRomLayout = SetRomLayout { shortname: "eswatbl", regions: RL184 };
static E518: &[RomEntry] = &[
    RomEntry {
        name: "rom2.bin",
        size: 0x10000,
        crc32: 0x4D165C38,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom1.bin",
        size: 0x10000,
        crc32: 0x1E912131,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E519: &[RomEntry] = &[
    RomEntry {
        name: "epr12165.b9",
        size: 0x10000,
        crc32: 0x62640221,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr12166.b10",
        size: 0x10000,
        crc32: 0x9ABD183B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr12167.b11",
        size: 0x10000,
        crc32: 0x2495FD4E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E520: &[RomEntry] = &[
    RomEntry {
        name: "obj0-o.rom",
        size: 0x10000,
        crc32: 0x2FB38880,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "obj0-e.rom",
        size: 0x10000,
        crc32: 0xD6A02CBA,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E521: &[RomEntry] = &[RomEntry {
    name: "epr12168.a7",
    size: 0x8000,
    crc32: 0xBD9BA01B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R185: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0xFF, entries: E518 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E519 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E520 },
    RomRegionDesc { name: "soundcpu", total_size: 0x8000, fill_byte: 0x00, entries: E521 },
];
static RL185: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0xFF, ops: O17 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O50 },
    RegionLayout { name: "soundcpu", logical_size: 0x40000, fill_byte: 0x00, ops: O3 },
];
static SET_TETRISBL: RomSetDesc = RomSetDesc {
    shortname: "tetrisbl",
    parent: Some("tetris"),
    bios: None,
    description: "Tetris (bootleg)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R185,
};
static LAY_TETRISBL: SetRomLayout = SetRomLayout { shortname: "tetrisbl", regions: RL185 };
static E522: &[RomEntry] = &[
    RomEntry { name: "ic39", size: 0x10000, crc32: 0xADC1781C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic53",
        size: 0x10000,
        crc32: 0x1C1AC463,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic38",
        size: 0x10000,
        crc32: 0xCD6E155B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic52",
        size: 0x10000,
        crc32: 0xBB3C49A4,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic37",
        size: 0x10000,
        crc32: 0x1BD8D5C3,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic51",
        size: 0x10000,
        crc32: 0xCE2E71B4,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic36",
        size: 0x10000,
        crc32: 0xBB861290,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic50",
        size: 0x10000,
        crc32: 0x7F7B82B1,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static E523: &[RomEntry] = &[
    RomEntry { name: "ic4", size: 0x20000, crc32: 0xF0A016FE, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic18",
        size: 0x20000,
        crc32: 0xF6BEE053,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic3",
        size: 0x20000,
        crc32: 0xE07E6B5D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic17",
        size: 0x20000,
        crc32: 0xF59DEBA1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic2",
        size: 0x20000,
        crc32: 0x60095070,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic16",
        size: 0x20000,
        crc32: 0x0F0D5DD3,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static E524: &[RomEntry] = &[
    RomEntry { name: "ic73", size: 0x10000, crc32: 0x59E77C96, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic74",
        size: 0x10000,
        crc32: 0x90EA5407,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic75",
        size: 0x10000,
        crc32: 0x27D2FA61,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic76",
        size: 0x10000,
        crc32: 0xF36DB688,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic58",
        size: 0x10000,
        crc32: 0x9CD5C8C7,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic59",
        size: 0x10000,
        crc32: 0xFF40E872,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic60",
        size: 0x10000,
        crc32: 0x826D7245,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic61",
        size: 0x10000,
        crc32: 0xDCF8068B,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic77",
        size: 0x10000,
        crc32: 0xF93470B7,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic78",
        size: 0x10000,
        crc32: 0xE533BE5D,
        offset: 0x90000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic95",
        size: 0x10000,
        crc32: 0x828B8294,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic94",
        size: 0x10000,
        crc32: 0xE2FA2B41,
        offset: 0xB0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic62",
        size: 0x10000,
        crc32: 0x50CA8065,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic63",
        size: 0x10000,
        crc32: 0xD1866AA9,
        offset: 0xD0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic90",
        size: 0x10000,
        crc32: 0x3602B758,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic89",
        size: 0x10000,
        crc32: 0x1BA4BE93,
        offset: 0xF0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic79",
        size: 0x10000,
        crc32: 0xF22548EE,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic80",
        size: 0x10000,
        crc32: 0x6209F7F9,
        offset: 0x110000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic81",
        size: 0x10000,
        crc32: 0x34692F23,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic82",
        size: 0x10000,
        crc32: 0x7AE40237,
        offset: 0x130000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic64",
        size: 0x10000,
        crc32: 0x7A8B7BCC,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic65",
        size: 0x10000,
        crc32: 0x90FFCA14,
        offset: 0x150000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic66",
        size: 0x10000,
        crc32: 0x5D655517,
        offset: 0x160000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic67",
        size: 0x10000,
        crc32: 0x0E5D0855,
        offset: 0x170000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic83",
        size: 0x10000,
        crc32: 0xA9040A32,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic84",
        size: 0x10000,
        crc32: 0xD6810031,
        offset: 0x190000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic92",
        size: 0x10000,
        crc32: 0xB57D5CB5,
        offset: 0x1A0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic91",
        size: 0x10000,
        crc32: 0x49DEF6C8,
        offset: 0x1B0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic68",
        size: 0x10000,
        crc32: 0x8D684E53,
        offset: 0x1C0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic69",
        size: 0x10000,
        crc32: 0xC47D32E2,
        offset: 0x1D0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic88",
        size: 0x10000,
        crc32: 0x9DE140E1,
        offset: 0x1E0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic87",
        size: 0x10000,
        crc32: 0x8172A991,
        offset: 0x1F0000,
        flags: RomFlags::NONE,
    },
];
static O81: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x20001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x40001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x30000, dst_off: 0x60001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x0, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x50000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x40000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x70000, dst_off: 0x60000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x90000, dst_off: 0xA0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0xC0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xB0000, dst_off: 0xE0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x80000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xD0000, dst_off: 0xA0000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xE0000, dst_off: 0xC0000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xF0000, dst_off: 0xE0000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x110000, dst_off: 0x120001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x140001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x130000, dst_off: 0x160001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x100000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x150000, dst_off: 0x120000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x160000, dst_off: 0x140000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x170000, dst_off: 0x160000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x180001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x190000, dst_off: 0x1A0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1A0000, dst_off: 0x1C0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1B0000, dst_off: 0x1E0001, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1C0000, dst_off: 0x180000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1D0000, dst_off: 0x1A0000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1E0000, dst_off: 0x1C0000, len: 0x10000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1F0000, dst_off: 0x1E0000, len: 0x10000, mode: ChunkMode::Byte16 },
];
static E525: &[RomEntry] = &[
    RomEntry { name: "ic45", size: 0x10000, crc32: 0x576B3A81, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic46",
        size: 0x10000,
        crc32: 0xC84E8C84,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static O82: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x10000, len: 0x10000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x10000, dst_off: 0x20000, len: 0x10000, mode: ChunkMode::Linear },
];
static R186: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E522 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E523 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E524 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: E525 },
];
static RL186: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O75 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O34 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O81 },
    RegionLayout { name: "soundcpu", logical_size: 0x30000, fill_byte: 0x00, ops: O82 },
];
static SET_SHDANCBL: RomSetDesc = RomSetDesc {
    shortname: "shdancbl",
    parent: Some("shdancer"),
    bios: None,
    description: "Shadow Dancer (bootleg, set 1)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R186,
};
static LAY_SHDANCBL: SetRomLayout = SetRomLayout { shortname: "shdancbl", regions: RL186 };
static E526: &[RomEntry] = &[RomEntry {
    name: "ism2006v00.u1",
    size: 0x20000,
    crc32: 0x2292585C,
    offset: 0x0,
    flags: RomFlags::BIOS,
}];
static O83: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Word16Swap }];
static O84: &[RegionOp] = &[];
static E527: &[RomEntry] = &[RomEntry {
    name: "tetr06.u13",
    size: 0x80000,
    crc32: 0x884DD693,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O85: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Word16Swap }];
static R187: &[RomRegionDesc] = &[
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0x00, entries: E526 },
    RomRegionDesc { name: "gamecart_rgn", total_size: 0x80000, fill_byte: 0x00, entries: E527 },
];
static RL187: &[RegionLayout] = &[
    RegionLayout { name: "bios", logical_size: 0x100000, fill_byte: 0x00, ops: O83 },
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O84 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O84 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O84 },
    RegionLayout { name: "soundcpu", logical_size: 0x40000, fill_byte: 0x00, ops: O84 },
    RegionLayout { name: "gamecart_rgn", logical_size: 0x400000, fill_byte: 0x00, ops: O85 },
];
static SET_TETRBX: RomSetDesc = RomSetDesc {
    shortname: "tetrbx",
    parent: None,
    bios: Some("isgsm"),
    description: "Tetris / Bloxeed (Korean System 16 bootleg) (ISG Selection Master Type 2006)",
    year: "2006",
    manufacturer: "bootleg (ISG)",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R187,
};
static LAY_TETRBX: SetRomLayout = SetRomLayout { shortname: "tetrbx", regions: RL187 };
static E528: &[RomEntry] = &[RomEntry {
    name: "shin06.u13",
    size: 0x200000,
    crc32: 0x39D773E9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static O86: &[RegionOp] =
    &[RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x200000, mode: ChunkMode::Word16Swap }];
static R188: &[RomRegionDesc] = &[
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0x00, entries: E526 },
    RomRegionDesc { name: "gamecart_rgn", total_size: 0x200000, fill_byte: 0x00, entries: E528 },
];
static RL188: &[RegionLayout] = &[
    RegionLayout { name: "bios", logical_size: 0x100000, fill_byte: 0x00, ops: O83 },
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O84 },
    RegionLayout { name: "tiles", logical_size: 0x60000, fill_byte: 0x00, ops: O84 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O84 },
    RegionLayout { name: "soundcpu", logical_size: 0x40000, fill_byte: 0x00, ops: O84 },
    RegionLayout { name: "gamecart_rgn", logical_size: 0x200000, fill_byte: 0x00, ops: O86 },
];
static SET_SHINFZ: RomSetDesc = RomSetDesc {
    shortname: "shinfz",
    parent: None,
    bios: Some("isgsm"),
    description: "Shinobi / FZ-2006 (Korean System 16 bootleg) (ISG Selection Master Type 2006)",
    year: "2008",
    manufacturer: "bootleg (ISG)",
    driver_id: "sega_s16b",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R188,
};
static LAY_SHINFZ: SetRomLayout = SetRomLayout { shortname: "shinfz", regions: RL188 };
static E529: &[RomEntry] = &[
    RomEntry {
        name: "epr-13182.a6",
        size: 0x40000,
        crc32: 0xE31F2A1C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13181.a5",
        size: 0x40000,
        crc32: 0x78CD3B26,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E530: &[RomEntry] = &[RomEntry {
    name: "317-0154.key",
    size: 0x2000,
    crc32: 0xB86B6B8F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E531: &[RomEntry] = &[
    RomEntry {
        name: "epr-13073.bin",
        size: 0x40000,
        crc32: 0xDF5D0A61,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13074.bin",
        size: 0x40000,
        crc32: 0x787AFAB8,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13075.bin",
        size: 0x40000,
        crc32: 0x4E01B477,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E532: &[RomEntry] = &[
    RomEntry {
        name: "mpr-13082.bin",
        size: 0x40000,
        crc32: 0xA782B704,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13089.bin",
        size: 0x40000,
        crc32: 0x2A4227F0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13081.bin",
        size: 0x40000,
        crc32: 0xEB510228,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13088.bin",
        size: 0x40000,
        crc32: 0x3B6B4C55,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13080.bin",
        size: 0x40000,
        crc32: 0xE668EEFB,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13087.bin",
        size: 0x40000,
        crc32: 0x2293427D,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13079.bin",
        size: 0x40000,
        crc32: 0xDE9221ED,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13086.bin",
        size: 0x40000,
        crc32: 0x8C9A71C4,
        offset: 0x1C0000,
        flags: RomFlags::NONE,
    },
];
static O87: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80001, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x80000, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100001, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x100000, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x180001, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x1C0000, dst_off: 0x180000, len: 0x40000, mode: ChunkMode::Byte16 },
];
static E533: &[RomEntry] = &[
    RomEntry {
        name: "epr-13083a.bin",
        size: 0x20000,
        crc32: 0xE7528E06,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13076.bin",
        size: 0x40000,
        crc32: 0x94E6C76E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13077.bin",
        size: 0x40000,
        crc32: 0xE2EC0D8D,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13078.bin",
        size: 0x40000,
        crc32: 0x15684DC5,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static O88: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x80000, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x60000, dst_off: 0x100000, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x180000, len: 0x40000, mode: ChunkMode::Linear },
];
static R189: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E529 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E530 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E531 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E532 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E533 },
];
static RL189: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
];
static SET_ASTORM: RomSetDesc = RomSetDesc {
    shortname: "astorm",
    parent: None,
    bios: None,
    description: "Alien Storm (World, 2 Players) (FD1094 317-0154)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R189,
};
static LAY_ASTORM: SetRomLayout = SetRomLayout { shortname: "astorm", regions: RL189 };
static E534: &[RomEntry] = &[
    RomEntry {
        name: "epr-13165.a6",
        size: 0x40000,
        crc32: 0x6EFCD381,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13164.a5",
        size: 0x40000,
        crc32: 0x97D693C6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E535: &[RomEntry] = &[RomEntry {
    name: "317-0148.key",
    size: 0x2000,
    crc32: 0x72E4B64A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E536: &[RomEntry] = &[
    RomEntry {
        name: "epr-13083.bin",
        size: 0x20000,
        crc32: 0x5DF3AF20,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13076.bin",
        size: 0x40000,
        crc32: 0x94E6C76E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13077.bin",
        size: 0x40000,
        crc32: 0xE2EC0D8D,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13078.bin",
        size: 0x40000,
        crc32: 0x15684DC5,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static R190: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E534 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E535 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E531 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E532 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E536 },
];
static RL190: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
];
static SET_ASTORM3: RomSetDesc = RomSetDesc {
    shortname: "astorm3",
    parent: Some("astorm"),
    bios: None,
    description: "Alien Storm (World, 3 Players) (FD1094 317-0148)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R190,
};
static LAY_ASTORM3: SetRomLayout = SetRomLayout { shortname: "astorm3", regions: RL190 };
static E537: &[RomEntry] = &[
    RomEntry {
        name: "epr-13095.a6",
        size: 0x40000,
        crc32: 0x55D40742,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13094.a5",
        size: 0x40000,
        crc32: 0x92B305F9,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E538: &[RomEntry] = &[RomEntry {
    name: "317-0147.key",
    size: 0x2000,
    crc32: 0x3FD54BA7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R191: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E537 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E538 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E531 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E532 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E536 },
];
static RL191: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
];
static SET_ASTORMU: RomSetDesc = RomSetDesc {
    shortname: "astormu",
    parent: Some("astorm"),
    bios: None,
    description: "Alien Storm (US, 3 Players) (FD1094 317-0147)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R191,
};
static LAY_ASTORMU: SetRomLayout = SetRomLayout { shortname: "astormu", regions: RL191 };
static E539: &[RomEntry] = &[
    RomEntry {
        name: "epr-13085.a6",
        size: 0x40000,
        crc32: 0x15F74E2D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13084.a5",
        size: 0x40000,
        crc32: 0x9687B38F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E540: &[RomEntry] = &[RomEntry {
    name: "317-0146.key",
    size: 0x2000,
    crc32: 0xE94991C5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E541: &[RomEntry] = &[
    RomEntry {
        name: "epr-13083b.bin",
        size: 0x20000,
        crc32: 0x169B4B5F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13076.bin",
        size: 0x40000,
        crc32: 0x94E6C76E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13077.bin",
        size: 0x40000,
        crc32: 0xE2EC0D8D,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13078.bin",
        size: 0x40000,
        crc32: 0x15684DC5,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static R192: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E539 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E540 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E531 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E532 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E541 },
];
static RL192: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
];
static SET_ASTORMJ: RomSetDesc = RomSetDesc {
    shortname: "astormj",
    parent: Some("astorm"),
    bios: None,
    description: "Alien Storm (Japan, 2 Players) (FD1094 317-0146)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R192,
};
static LAY_ASTORMJ: SetRomLayout = SetRomLayout { shortname: "astormj", regions: RL192 };
static E542: &[RomEntry] = &[
    RomEntry {
        name: "epr-12911.a6",
        size: 0x20000,
        crc32: 0xA481581A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12910.a5",
        size: 0x20000,
        crc32: 0xDD1BC3BF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E543: &[RomEntry] = &[RomEntry {
    name: "317-0139.key",
    size: 0x2000,
    crc32: 0x9AAE84CB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E544: &[RomEntry] = &[
    RomEntry {
        name: "opr-12884.b1",
        size: 0x10000,
        crc32: 0xE024AA33,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12885.b2",
        size: 0x10000,
        crc32: 0x8041B814,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12886.b3",
        size: 0x10000,
        crc32: 0xDE32285E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static E545: &[RomEntry] = &[
    RomEntry {
        name: "opr-12891.a11",
        size: 0x10000,
        crc32: 0x90D31A8C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "opr-12887.b11",
        size: 0x10000,
        crc32: 0xF0C0F49D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static E546: &[RomEntry] = &[RomEntry {
    name: "epr-12888.a4",
    size: 0x20000,
    crc32: 0x6F2FC63C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R193: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E542 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E543 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E544 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E545 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0xFF, entries: E546 },
];
static RL193: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O68 },
];
static SET_BLOXEED: RomSetDesc = RomSetDesc {
    shortname: "bloxeed",
    parent: None,
    bios: None,
    description: "Bloxeed (Japan) (FD1094 317-0139)",
    year: "1989",
    manufacturer: "Sega / Elorg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R193,
};
static LAY_BLOXEED: SetRomLayout = SetRomLayout { shortname: "bloxeed", regions: RL193 };
static E547: &[RomEntry] = &[
    RomEntry {
        name: "epr-12890.a6",
        size: 0x20000,
        crc32: 0xB0B85294,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12889.a5",
        size: 0x20000,
        crc32: 0x96C67E36,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R194: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E547 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E543 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E544 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E545 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0xFF, entries: E546 },
];
static RL194: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O68 },
];
static SET_BLOXEEDA: RomSetDesc = RomSetDesc {
    shortname: "bloxeeda",
    parent: Some("bloxeed"),
    bios: None,
    description: "Bloxeed (Japan, earlier) (FD1094 317-0139)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R194,
};
static LAY_BLOXEEDA: SetRomLayout = SetRomLayout { shortname: "bloxeeda", regions: RL194 };
static E548: &[RomEntry] = &[
    RomEntry {
        name: "epr-13794.a4",
        size: 0x40000,
        crc32: 0xC8D80233,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13795.a6",
        size: 0x40000,
        crc32: 0xB0B60B67,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13784.a5",
        size: 0x40000,
        crc32: 0x80C8180D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13786.a7",
        size: 0x40000,
        crc32: 0x3095DAC0,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static O89: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x80001, len: 0x40000, mode: ChunkMode::Byte16 },
];
static E549: &[RomEntry] = &[RomEntry {
    name: "317-0176.key",
    size: 0x2000,
    crc32: 0x9B072430,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E550: &[RomEntry] = &[
    RomEntry {
        name: "mpr-13773.c1",
        size: 0x80000,
        crc32: 0x3FC600E5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13774.c2",
        size: 0x80000,
        crc32: 0x2411A824,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13775.c3",
        size: 0x80000,
        crc32: 0xCF527BF6,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];
static O90: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x80000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100000, len: 0x80000, mode: ChunkMode::Linear },
];
static E551: &[RomEntry] = &[
    RomEntry {
        name: "mpr-13779.c10",
        size: 0x80000,
        crc32: 0xC707F416,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13787.a10",
        size: 0x80000,
        crc32: 0xF05C68C6,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13780.c11",
        size: 0x80000,
        crc32: 0xA4C341E0,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13788.a11",
        size: 0x80000,
        crc32: 0x0106FEA6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13781.c12",
        size: 0x80000,
        crc32: 0xF33B13AF,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13789.a12",
        size: 0x80000,
        crc32: 0x09BA8835,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
];
static O91: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x200001, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x400001, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x400000, len: 0x80000, mode: ChunkMode::Byte16 },
];
static E552: &[RomEntry] = &[
    RomEntry {
        name: "epr-13793.c7",
        size: 0x80000,
        crc32: 0xA3D31944,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13792.c6",
        size: 0x80000,
        crc32: 0x808F9695,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13791.c5",
        size: 0x80000,
        crc32: 0x35C16D80,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];
static R195: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E548 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E549 },
    RomRegionDesc { name: "tiles", total_size: 0x180000, fill_byte: 0x00, entries: E550 },
    RomRegionDesc { name: "sprites", total_size: 0x300000, fill_byte: 0x00, entries: E551 },
    RomRegionDesc { name: "soundcpu", total_size: 0x180000, fill_byte: 0xFF, entries: E552 },
];
static RL195: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x180000, fill_byte: 0x00, ops: O90 },
    RegionLayout { name: "sprites", logical_size: 0x600000, fill_byte: 0x00, ops: O91 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O90 },
];
static SET_CLTCHITR: RomSetDesc = RomSetDesc {
    shortname: "cltchitr",
    parent: None,
    bios: None,
    description: "Clutch Hitter (US) (FD1094 317-0176)",
    year: "1991",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R195,
};
static LAY_CLTCHITR: SetRomLayout = SetRomLayout { shortname: "cltchitr", regions: RL195 };
static E553: &[RomEntry] = &[
    RomEntry {
        name: "epr-13783.a4",
        size: 0x40000,
        crc32: 0xE2A1D5AF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13796.a6",
        size: 0x40000,
        crc32: 0x06001C67,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13785.a5",
        size: 0x40000,
        crc32: 0x09714762,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13797.a7",
        size: 0x40000,
        crc32: 0x361ADE9F,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E554: &[RomEntry] = &[RomEntry {
    name: "317-0175.key",
    size: 0x2000,
    crc32: 0x70D9D283,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E555: &[RomEntry] = &[
    RomEntry {
        name: "mpr-13779.c10",
        size: 0x80000,
        crc32: 0xC707F416,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13787.a10",
        size: 0x80000,
        crc32: 0xF05C68C6,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13780.c11",
        size: 0x80000,
        crc32: 0xA4C341E0,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13788.a11",
        size: 0x80000,
        crc32: 0x0106FEA6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13781.c12",
        size: 0x80000,
        crc32: 0xF33B13AF,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13789.a12",
        size: 0x80000,
        crc32: 0x09BA8835,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13782.c13",
        size: 0x40000,
        crc32: 0x73790852,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13790.a13",
        size: 0x40000,
        crc32: 0x23849101,
        offset: 0x340000,
        flags: RomFlags::NONE,
    },
];
static O92: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x200001, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x400001, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x400000, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x600001, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x340000, dst_off: 0x600000, len: 0x40000, mode: ChunkMode::Byte16 },
];
static E556: &[RomEntry] = &[
    RomEntry {
        name: "epr-13778.c7",
        size: 0x20000,
        crc32: 0x35E86146,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13777.c6",
        size: 0x80000,
        crc32: 0xD1524782,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13776.c5",
        size: 0x80000,
        crc32: 0x282AC9FE,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static O93: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x80000, len: 0x80000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x100000, len: 0x80000, mode: ChunkMode::Linear },
];
static R196: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E553 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E554 },
    RomRegionDesc { name: "tiles", total_size: 0x180000, fill_byte: 0x00, entries: E550 },
    RomRegionDesc { name: "sprites", total_size: 0x380000, fill_byte: 0x00, entries: E555 },
    RomRegionDesc { name: "soundcpu", total_size: 0x120000, fill_byte: 0xFF, entries: E556 },
];
static RL196: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x180000, fill_byte: 0x00, ops: O90 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O92 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O93 },
];
static SET_CLTCHITRJ: RomSetDesc = RomSetDesc {
    shortname: "cltchitrj",
    parent: Some("cltchitr"),
    bios: None,
    description: "Clutch Hitter (Japan) (FD1094 317-0175)",
    year: "1991",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R196,
};
static LAY_CLTCHITRJ: SetRomLayout = SetRomLayout { shortname: "cltchitrj", regions: RL196 };
static E557: &[RomEntry] = &[
    RomEntry {
        name: "epr-14802.a4",
        size: 0x80000,
        crc32: 0x9AB93CBC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14902.a6",
        size: 0x80000,
        crc32: 0x6724E7B1,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14793.a5",
        size: 0x80000,
        crc32: 0xDC9D7AF3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14795.a7",
        size: 0x80000,
        crc32: 0x7E5BF7D9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static O94: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100000, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x100001, len: 0x80000, mode: ChunkMode::Byte16 },
];
static E558: &[RomEntry] = &[RomEntry {
    name: "317-0196.key",
    size: 0x2000,
    crc32: 0xCB942262,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E559: &[RomEntry] = &[
    RomEntry {
        name: "mpr-14781.c1",
        size: 0x100000,
        crc32: 0xC4F7D7AA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14782.c2",
        size: 0x100000,
        crc32: 0xCCC98D05,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14783.c3",
        size: 0x100000,
        crc32: 0xEF202BEC,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static O95: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x100000, mode: ChunkMode::Linear },
    RegionOp::Chunk {
        src_off: 0x100000,
        dst_off: 0x100000,
        len: 0x100000,
        mode: ChunkMode::Linear,
    },
    RegionOp::Chunk {
        src_off: 0x200000,
        dst_off: 0x200000,
        len: 0x100000,
        mode: ChunkMode::Linear,
    },
];
static E560: &[RomEntry] = &[
    RomEntry {
        name: "mpr-14788.c10",
        size: 0x100000,
        crc32: 0xB5B05536,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14796.a10",
        size: 0x100000,
        crc32: 0xC033220A,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14789.c11",
        size: 0x100000,
        crc32: 0x0F9BCB97,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14797.a11",
        size: 0x100000,
        crc32: 0x4C301CC9,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14790.c12",
        size: 0x100000,
        crc32: 0x6A07AC27,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14798.a12",
        size: 0x100000,
        crc32: 0x50634625,
        offset: 0x500000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14791.c13",
        size: 0x100000,
        crc32: 0xA4AE352B,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14799.a13",
        size: 0x100000,
        crc32: 0xAEB7B025,
        offset: 0x700000,
        flags: RomFlags::NONE,
    },
];
static O96: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x100000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x0, len: 0x100000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk {
        src_off: 0x200000,
        dst_off: 0x200001,
        len: 0x100000,
        mode: ChunkMode::Byte16,
    },
    RegionOp::Chunk {
        src_off: 0x300000,
        dst_off: 0x200000,
        len: 0x100000,
        mode: ChunkMode::Byte16,
    },
    RegionOp::Chunk {
        src_off: 0x400000,
        dst_off: 0x400001,
        len: 0x100000,
        mode: ChunkMode::Byte16,
    },
    RegionOp::Chunk {
        src_off: 0x500000,
        dst_off: 0x400000,
        len: 0x100000,
        mode: ChunkMode::Byte16,
    },
    RegionOp::Chunk {
        src_off: 0x600000,
        dst_off: 0x600001,
        len: 0x100000,
        mode: ChunkMode::Byte16,
    },
    RegionOp::Chunk {
        src_off: 0x700000,
        dst_off: 0x600000,
        len: 0x100000,
        mode: ChunkMode::Byte16,
    },
];
static E561: &[RomEntry] = &[
    RomEntry {
        name: "epr-14787.c7",
        size: 0x40000,
        crc32: 0xCC6FEEC7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14786.c6",
        size: 0x80000,
        crc32: 0xCC8349F2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14785.c5",
        size: 0x80000,
        crc32: 0x7BABBA13,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14784.c4",
        size: 0x80000,
        crc32: 0x073878E4,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
];
static O97: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x80000, len: 0x80000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x100000, len: 0x80000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x180000, len: 0x80000, mode: ChunkMode::Linear },
];
static R197: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E557 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E558 },
    RomRegionDesc { name: "tiles", total_size: 0x300000, fill_byte: 0x00, entries: E559 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E560 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1C0000, fill_byte: 0xFF, entries: E561 },
];
static RL197: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O94 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x300000, fill_byte: 0x00, ops: O95 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O96 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O97 },
];
static SET_DESERTBR: RomSetDesc = RomSetDesc {
    shortname: "desertbr",
    parent: None,
    bios: None,
    description: "Desert Breaker (World) (FD1094 317-0196)",
    year: "1992",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R197,
};
static LAY_DESERTBR: SetRomLayout = SetRomLayout { shortname: "desertbr", regions: RL197 };
static E562: &[RomEntry] = &[
    RomEntry {
        name: "epr-14792.a4",
        size: 0x80000,
        crc32: 0x453D9D02,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14794.a6",
        size: 0x80000,
        crc32: 0x4426758F,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14793.a5",
        size: 0x80000,
        crc32: 0xDC9D7AF3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14795.a7",
        size: 0x80000,
        crc32: 0x7E5BF7D9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static E563: &[RomEntry] = &[RomEntry {
    name: "317-0194.key",
    size: 0x2000,
    crc32: 0x40CBC4CB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R198: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E562 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E563 },
    RomRegionDesc { name: "tiles", total_size: 0x300000, fill_byte: 0x00, entries: E559 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E560 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1C0000, fill_byte: 0xFF, entries: E561 },
];
static RL198: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O94 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0x300000, fill_byte: 0x00, ops: O95 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O96 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O97 },
];
static SET_DESERTBRJ: RomSetDesc = RomSetDesc {
    shortname: "desertbrj",
    parent: Some("desertbr"),
    bios: None,
    description: "Desert Breaker (Japan) (FD1094 317-0194)",
    year: "1992",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R198,
};
static LAY_DESERTBRJ: SetRomLayout = SetRomLayout { shortname: "desertbrj", regions: RL198 };
static E564: &[RomEntry] = &[
    RomEntry {
        name: "epr-14160.a4",
        size: 0x40000,
        crc32: 0xB9F897B7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14161.a6",
        size: 0x40000,
        crc32: 0xBB03C1F0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14139.a5",
        size: 0x40000,
        crc32: 0x06C31531,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14141.a7",
        size: 0x40000,
        crc32: 0x080A494B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E565: &[RomEntry] = &[RomEntry {
    name: "317-0190.key",
    size: 0x2000,
    crc32: 0x2D502B11,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E566: &[RomEntry] = &[
    RomEntry {
        name: "epr-14127.c1",
        size: 0x40000,
        crc32: 0x2228CD88,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14128.c2",
        size: 0x40000,
        crc32: 0xEDBA8E10,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14129.c3",
        size: 0x40000,
        crc32: 0xE8ECC305,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E567: &[RomEntry] = &[
    RomEntry {
        name: "mpr-14134.c10",
        size: 0x80000,
        crc32: 0x4FDA6A4B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14142.a10",
        size: 0x80000,
        crc32: 0x3CBF1F2A,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14135.c11",
        size: 0x80000,
        crc32: 0xE9C74876,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14143.a11",
        size: 0x80000,
        crc32: 0x59022C31,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14136.c12",
        size: 0x80000,
        crc32: 0x720D9858,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14144.a12",
        size: 0x80000,
        crc32: 0x7775FDD4,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14137.c13",
        size: 0x80000,
        crc32: 0x846C4265,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14145.a13",
        size: 0x80000,
        crc32: 0x0E76C797,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
];
static O98: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x200001, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x400001, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x400000, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x600001, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x600000, len: 0x80000, mode: ChunkMode::Byte16 },
];
static E568: &[RomEntry] = &[
    RomEntry {
        name: "epr-14133.c7",
        size: 0x20000,
        crc32: 0xCFF96665,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14132.c6",
        size: 0x80000,
        crc32: 0x1FAE0220,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14131.c5",
        size: 0x80000,
        crc32: 0xBE5A7D0B,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14130.c4",
        size: 0x80000,
        crc32: 0x948F34A1,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
];
static O99: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x80000, len: 0x80000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xA0000, dst_off: 0x100000, len: 0x80000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x120000, dst_off: 0x180000, len: 0x80000, mode: ChunkMode::Linear },
];
static R199: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E564 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E565 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E566 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E567 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E568 },
];
static RL199: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O98 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_DDCREW: RomSetDesc = RomSetDesc {
    shortname: "ddcrew",
    parent: None,
    bios: None,
    description: "D. D. Crew (World, 3 Players) (FD1094 317-0190)",
    year: "1991",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R199,
};
static LAY_DDCREW: SetRomLayout = SetRomLayout { shortname: "ddcrew", regions: RL199 };
static E569: &[RomEntry] = &[
    RomEntry {
        name: "epr-14152.a4",
        size: 0x40000,
        crc32: 0x69C7B571,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14153.a6",
        size: 0x40000,
        crc32: 0xE01FAE0C,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14139.a5",
        size: 0x40000,
        crc32: 0x06C31531,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14141.a7",
        size: 0x40000,
        crc32: 0x080A494B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E570: &[RomEntry] = &[RomEntry {
    name: "317-0186.key",
    size: 0x2000,
    crc32: 0x7ACAF1FD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R200: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E569 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E570 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E566 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E567 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E568 },
];
static RL200: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O98 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_DDCREWU: RomSetDesc = RomSetDesc {
    shortname: "ddcrewu",
    parent: Some("ddcrew"),
    bios: None,
    description: "D. D. Crew (US, 4 Players) (FD1094 317-0186)",
    year: "1991",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R200,
};
static LAY_DDCREWU: SetRomLayout = SetRomLayout { shortname: "ddcrewu", regions: RL200 };
static E571: &[RomEntry] = &[
    RomEntry {
        name: "epr-14148.a4",
        size: 0x40000,
        crc32: 0xDF4CB0CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14149.a6",
        size: 0x40000,
        crc32: 0x380FF818,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14139.a5",
        size: 0x40000,
        crc32: 0x06C31531,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14141.a7",
        size: 0x40000,
        crc32: 0x080A494B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E572: &[RomEntry] = &[RomEntry {
    name: "317-0184.key",
    size: 0x2000,
    crc32: 0xCEE06254,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R201: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E571 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E572 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E566 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E567 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E568 },
];
static RL201: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O98 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_DDCREW2: RomSetDesc = RomSetDesc {
    shortname: "ddcrew2",
    parent: Some("ddcrew"),
    bios: None,
    description: "D. D. Crew (World, 2 Players) (FD1094 317-0184)",
    year: "1991",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R201,
};
static LAY_DDCREW2: SetRomLayout = SetRomLayout { shortname: "ddcrew2", regions: RL201 };
static E573: &[RomEntry] = &[
    RomEntry {
        name: "epr-14154.a4",
        size: 0x40000,
        crc32: 0x9A0DADF0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14155.a6",
        size: 0x40000,
        crc32: 0xE74362F4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14139.a5",
        size: 0x40000,
        crc32: 0x06C31531,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14141.a7",
        size: 0x40000,
        crc32: 0x080A494B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E574: &[RomEntry] = &[RomEntry {
    name: "317-0187.key",
    size: 0x2000,
    crc32: 0x1DFB60BE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R202: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E573 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E574 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E566 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E567 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E568 },
];
static RL202: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O98 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_DDCREW1: RomSetDesc = RomSetDesc {
    shortname: "ddcrew1",
    parent: Some("ddcrew"),
    bios: None,
    description: "D. D. Crew (World, 4 Players) (FD1094 317-0187)",
    year: "1991",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R202,
};
static LAY_DDCREW1: SetRomLayout = SetRomLayout { shortname: "ddcrew1", regions: RL202 };
static E575: &[RomEntry] = &[
    RomEntry {
        name: "epr-14150.a4",
        size: 0x40000,
        crc32: 0xFC866B19,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14151.a6",
        size: 0x40000,
        crc32: 0x46D23FE4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14139.a5",
        size: 0x40000,
        crc32: 0x06C31531,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14141.a7",
        size: 0x40000,
        crc32: 0x080A494B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E576: &[RomEntry] = &[RomEntry {
    name: "317-0185.key",
    size: 0x2000,
    crc32: 0xA650B506,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R203: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E575 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E576 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E566 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E567 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E568 },
];
static RL203: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O98 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_DDCREWJ: RomSetDesc = RomSetDesc {
    shortname: "ddcrewj",
    parent: Some("ddcrew"),
    bios: None,
    description: "D. D. Crew (Japan, 4 Players) (FD1094 317-0185)",
    year: "1991",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R203,
};
static LAY_DDCREWJ: SetRomLayout = SetRomLayout { shortname: "ddcrewj", regions: RL203 };
static E577: &[RomEntry] = &[
    RomEntry {
        name: "epr-14138.a4",
        size: 0x40000,
        crc32: 0xDF280B1B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14140.a6",
        size: 0x40000,
        crc32: 0x48F223EE,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14139.a5",
        size: 0x40000,
        crc32: 0x06C31531,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14141.a7",
        size: 0x40000,
        crc32: 0x080A494B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E578: &[RomEntry] = &[RomEntry {
    name: "317-0182.key",
    size: 0x2000,
    crc32: 0x2E8A3601,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R204: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E577 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E578 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E566 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E567 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E568 },
];
static RL204: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O98 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_DDCREWJ2: RomSetDesc = RomSetDesc {
    shortname: "ddcrewj2",
    parent: Some("ddcrew"),
    bios: None,
    description: "D. D. Crew (Japan, 2 Players) (FD1094 317-0182)",
    year: "1991",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R204,
};
static LAY_DDCREWJ2: SetRomLayout = SetRomLayout { shortname: "ddcrewj2", regions: RL204 };
static E579: &[RomEntry] = &[
    RomEntry {
        name: "4.bin",
        size: 0x40000,
        crc32: 0xCC0981E1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x40000,
        crc32: 0xE8599EE6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x40000,
        crc32: 0xFDB247FD,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x40000,
        crc32: 0x63711470,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E580: &[RomEntry] = &[
    RomEntry {
        name: "c10.bin",
        size: 0x40000,
        crc32: 0xC55CB5CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.bin",
        size: 0x40000,
        crc32: 0x33BE003F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c11.bin",
        size: 0x40000,
        crc32: 0x37787915,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.bin",
        size: 0x40000,
        crc32: 0x60CA5C9F,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c12.bin",
        size: 0x40000,
        crc32: 0xF12F1CF3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x40000,
        crc32: 0x520AA7AE,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
];
static O100: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x40000, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80000, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0xC0000, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100000, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x140000, len: 0x40000, mode: ChunkMode::Linear },
];
static E581: &[RomEntry] = &[
    RomEntry {
        name: "c17.bin",
        size: 0x40000,
        crc32: 0xAA28D7AA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x40000,
        crc32: 0xC4C95161,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c18.bin",
        size: 0x40000,
        crc32: 0x0F8FE8BB,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x40000,
        crc32: 0x2B5EACBC,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c19.bin",
        size: 0x40000,
        crc32: 0x3C616CAA,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x40000,
        crc32: 0xC7BBD579,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
];
static O101: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x80001, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0xC0000, dst_off: 0x80000, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x100001, len: 0x40000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x140000, dst_off: 0x100000, len: 0x40000, mode: ChunkMode::Byte16 },
];
static E582: &[RomEntry] = &[
    RomEntry {
        name: "c16.bin",
        size: 0x40000,
        crc32: 0x913CC18C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c15.bin",
        size: 0x40000,
        crc32: 0xB53694FC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static O102: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x40000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x40000, dst_off: 0x80000, len: 0x40000, mode: ChunkMode::Linear },
];
static R205: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E579 },
    RomRegionDesc { name: "tiles", total_size: 0x180000, fill_byte: 0x00, entries: E580 },
    RomRegionDesc { name: "sprites", total_size: 0x180000, fill_byte: 0xFF, entries: E581 },
    RomRegionDesc { name: "soundcpu", total_size: 0x80000, fill_byte: 0xFF, entries: E582 },
];
static RL205: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "tiles", logical_size: 0x180000, fill_byte: 0x00, ops: O100 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0xFF, ops: O101 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O102 },
];
static SET_HAMAWAY: RomSetDesc = RomSetDesc {
    shortname: "hamaway",
    parent: None,
    bios: None,
    description: "Hammer Away (Japan, prototype)",
    year: "1991",
    manufacturer: "Sega / Santos",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R205,
};
static LAY_HAMAWAY: SetRomLayout = SetRomLayout { shortname: "hamaway", regions: RL205 };
static E583: &[RomEntry] = &[
    RomEntry {
        name: "epr-13429.a4",
        size: 0x40000,
        crc32: 0x09BD65C0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13430.a6",
        size: 0x40000,
        crc32: 0x51009FE0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13411.a5",
        size: 0x40000,
        crc32: 0x5160167B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13413.a7",
        size: 0x40000,
        crc32: 0x656B3BD8,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E584: &[RomEntry] = &[RomEntry {
    name: "317-0166.key",
    size: 0x2000,
    crc32: 0x8379961F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E585: &[RomEntry] = &[
    RomEntry {
        name: "epr-13414.c1",
        size: 0x40000,
        crc32: 0xDADA2419,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13415.c2",
        size: 0x40000,
        crc32: 0xBBB62C48,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13416.c3",
        size: 0x40000,
        crc32: 0x1D11DBAE,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E586: &[RomEntry] = &[
    RomEntry {
        name: "epr-13603.a10",
        size: 0x80000,
        crc32: 0x5350A94E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13604.c10",
        size: 0x80000,
        crc32: 0x4009C8E5,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13421.a11",
        size: 0x80000,
        crc32: 0x2FC75890,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13424.c11",
        size: 0x80000,
        crc32: 0xFB98D920,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13422.a12",
        size: 0x80000,
        crc32: 0x48A0754D,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13425.c12",
        size: 0x80000,
        crc32: 0xF8252589,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13423.a13",
        size: 0x80000,
        crc32: 0x335BBC9D,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13426.c13",
        size: 0x80000,
        crc32: 0x5CFB1E25,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
];
static O103: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x80000, dst_off: 0x1, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x200000, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x180000, dst_off: 0x200001, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x200000, dst_off: 0x400000, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x280000, dst_off: 0x400001, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x300000, dst_off: 0x600000, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x380000, dst_off: 0x600001, len: 0x80000, mode: ChunkMode::Byte16 },
];
static E587: &[RomEntry] = &[
    RomEntry {
        name: "epr-13417.c7",
        size: 0x20000,
        crc32: 0xCD7BEB49,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13420.c6",
        size: 0x40000,
        crc32: 0x3DE0DEE4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13419.c5",
        size: 0x40000,
        crc32: 0xE7021B0A,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13418.c4",
        size: 0x40000,
        crc32: 0x0732594D,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static R206: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E583 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E584 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E585 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E586 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E587 },
];
static RL206: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O103 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
];
static SET_LGHOST: RomSetDesc = RomSetDesc {
    shortname: "lghost",
    parent: None,
    bios: None,
    description: "Laser Ghost (World) (FD1094 317-0166)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R206,
};
static LAY_LGHOST: SetRomLayout = SetRomLayout { shortname: "lghost", regions: RL206 };
static E588: &[RomEntry] = &[
    RomEntry {
        name: "epr-13427.a4",
        size: 0x40000,
        crc32: 0x5BF8FB6B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13428.a6",
        size: 0x40000,
        crc32: 0x276775F5,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13411.a5",
        size: 0x40000,
        crc32: 0x5160167B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13413.a7",
        size: 0x40000,
        crc32: 0x656B3BD8,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E589: &[RomEntry] = &[RomEntry {
    name: "317-0165.key",
    size: 0x2000,
    crc32: 0xA04267AB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R207: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E588 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E589 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E585 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E586 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E587 },
];
static RL207: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O103 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
];
static SET_LGHOSTU: RomSetDesc = RomSetDesc {
    shortname: "lghostu",
    parent: Some("lghost"),
    bios: None,
    description: "Laser Ghost (US) (FD1094 317-0165)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R207,
};
static LAY_LGHOSTU: SetRomLayout = SetRomLayout { shortname: "lghostu", regions: RL207 };
static E590: &[RomEntry] = &[
    RomEntry {
        name: "epr-13410.a4",
        size: 0x40000,
        crc32: 0x9C1D672B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13412.a6",
        size: 0x40000,
        crc32: 0x3A3155FA,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13411.a5",
        size: 0x40000,
        crc32: 0x5160167B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13413.a7",
        size: 0x40000,
        crc32: 0x656B3BD8,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static E591: &[RomEntry] = &[RomEntry {
    name: "317-0164.key",
    size: 0x2000,
    crc32: 0x6BF5CF2D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R208: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E590 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E591 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E585 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E586 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E587 },
];
static RL208: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O103 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
];
static SET_LGHOSTJ: RomSetDesc = RomSetDesc {
    shortname: "lghostj",
    parent: Some("lghost"),
    bios: None,
    description: "Laser Ghost (Japan) (FD1094 317-0164)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R208,
};
static LAY_LGHOSTJ: SetRomLayout = SetRomLayout { shortname: "lghostj", regions: RL208 };
static E592: &[RomEntry] = &[
    RomEntry {
        name: "epr-13235.a6",
        size: 0x40000,
        crc32: 0x6983E129,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13234.a5",
        size: 0x40000,
        crc32: 0xC9FD20F2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E593: &[RomEntry] = &[RomEntry {
    name: "317-0159.key",
    size: 0x2000,
    crc32: 0x507838F0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E594: &[RomEntry] = &[
    RomEntry {
        name: "mpr-13216.b1",
        size: 0x40000,
        crc32: 0x862D2C03,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13217.b2",
        size: 0x40000,
        crc32: 0x7D1AC3EC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13218.b3",
        size: 0x40000,
        crc32: 0x56D3393C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E595: &[RomEntry] = &[
    RomEntry {
        name: "mpr-13224.b11",
        size: 0x40000,
        crc32: 0xC59F107B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13231.a11",
        size: 0x40000,
        crc32: 0xA5E96346,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13223.b10",
        size: 0x40000,
        crc32: 0x364F60FF,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13230.a10",
        size: 0x40000,
        crc32: 0x9550091F,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13222.b9",
        size: 0x40000,
        crc32: 0x523DF3ED,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13229.a9",
        size: 0x40000,
        crc32: 0xF40DC45D,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13221.b8",
        size: 0x40000,
        crc32: 0x9AE7546A,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13228.a8",
        size: 0x40000,
        crc32: 0xDE3786BE,
        offset: 0x1C0000,
        flags: RomFlags::NONE,
    },
];
static E596: &[RomEntry] = &[
    RomEntry {
        name: "epr-13225.a4",
        size: 0x20000,
        crc32: 0x56C2E82B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13219.b4",
        size: 0x40000,
        crc32: 0x19E2061F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13220.b5",
        size: 0x40000,
        crc32: 0x58D4D9CE,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-13249.b6",
        size: 0x40000,
        crc32: 0x623EDC5D,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
];
static E597: &[RomEntry] = &[RomEntry {
    name: "315-5437.ic4",
    size: 0x1000,
    crc32: 0x4BF63BC1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R209: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E592 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E593 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E594 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E595 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E596 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E597 },
];
static RL209: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
    RegionLayout { name: "mcu", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
];
static SET_MWALK: RomSetDesc = RomSetDesc {
    shortname: "mwalk",
    parent: None,
    bios: None,
    description: "Michael Jackson's Moonwalker (World) (FD1094/8751 317-0159)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R209,
};
static LAY_MWALK: SetRomLayout = SetRomLayout { shortname: "mwalk", regions: RL209 };
static E598: &[RomEntry] = &[
    RomEntry {
        name: "epr-13233.a6",
        size: 0x40000,
        crc32: 0xF3DAC671,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13232.a5",
        size: 0x40000,
        crc32: 0x541D8BDF,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E599: &[RomEntry] = &[RomEntry {
    name: "317-0158.key",
    size: 0x2000,
    crc32: 0xA8A50E8C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R210: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E598 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E599 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E594 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E595 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E596 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E597 },
];
static RL210: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
    RegionLayout { name: "mcu", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
];
static SET_MWALKU: RomSetDesc = RomSetDesc {
    shortname: "mwalku",
    parent: Some("mwalk"),
    bios: None,
    description: "Michael Jackson's Moonwalker (US) (FD1094/8751 317-0158)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R210,
};
static LAY_MWALKU: SetRomLayout = SetRomLayout { shortname: "mwalku", regions: RL210 };
static E600: &[RomEntry] = &[
    RomEntry {
        name: "epr-13227.a6",
        size: 0x40000,
        crc32: 0x6C0534B3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13226.a5",
        size: 0x40000,
        crc32: 0x99765854,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E601: &[RomEntry] = &[RomEntry {
    name: "317-0157.key",
    size: 0x2000,
    crc32: 0x324D6931,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R211: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E600 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E601 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E594 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E595 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E596 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E597 },
];
static RL211: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
    RegionLayout { name: "mcu", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
];
static SET_MWALKJ: RomSetDesc = RomSetDesc {
    shortname: "mwalkj",
    parent: Some("mwalk"),
    bios: None,
    description: "Michael Jackson's Moonwalker (Japan) (FD1094/8751 317-0157)",
    year: "1990",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R211,
};
static LAY_MWALKJ: SetRomLayout = SetRomLayout { shortname: "mwalkj", regions: RL211 };
static E602: &[RomEntry] = &[
    RomEntry {
        name: "epr-12774b.a6",
        size: 0x40000,
        crc32: 0x3D5B3FA9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12773b.a5",
        size: 0x40000,
        crc32: 0x2596004E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E603: &[RomEntry] = &[
    RomEntry {
        name: "mpr-12712.b1",
        size: 0x40000,
        crc32: 0x9BDABE3D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12713.b2",
        size: 0x40000,
        crc32: 0x852D2B1C,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12714.b3",
        size: 0x40000,
        crc32: 0x448226CE,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E604: &[RomEntry] = &[
    RomEntry {
        name: "mpr-12719.b11",
        size: 0x40000,
        crc32: 0xD6888534,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12726.a11",
        size: 0x40000,
        crc32: 0xFF344945,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12718.b10",
        size: 0x40000,
        crc32: 0xBA2EFC0C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12725.a10",
        size: 0x40000,
        crc32: 0x268A0C17,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12717.b9",
        size: 0x40000,
        crc32: 0xC81CC4F8,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12724.a9",
        size: 0x40000,
        crc32: 0x0F4903DC,
        offset: 0x140000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12716.b8",
        size: 0x40000,
        crc32: 0xA870E629,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12723.a8",
        size: 0x40000,
        crc32: 0xC606CF90,
        offset: 0x1C0000,
        flags: RomFlags::NONE,
    },
];
static E605: &[RomEntry] = &[
    RomEntry {
        name: "epr-12987.a4",
        size: 0x20000,
        crc32: 0xD1C020CC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12715.b4",
        size: 0x40000,
        crc32: 0x07051A52,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static O104: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x0, len: 0x20000, mode: ChunkMode::Linear },
    RegionOp::Chunk { src_off: 0x20000, dst_off: 0x80000, len: 0x40000, mode: ChunkMode::Linear },
];
static R212: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E602 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E603 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E604 },
    RomRegionDesc { name: "soundcpu", total_size: 0x60000, fill_byte: 0xFF, entries: E605 },
];
static RL212: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O104 },
];
static SET_SHDANCER: RomSetDesc = RomSetDesc {
    shortname: "shdancer",
    parent: None,
    bios: None,
    description: "Shadow Dancer (World)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R212,
};
static LAY_SHDANCER: SetRomLayout = SetRomLayout { shortname: "shdancer", regions: RL212 };
static E606: &[RomEntry] = &[
    RomEntry {
        name: "epr-12722b.a6",
        size: 0x40000,
        crc32: 0xC00552A2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12721b.a5",
        size: 0x40000,
        crc32: 0x653D351A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E607: &[RomEntry] = &[
    RomEntry {
        name: "epr-12720.a4",
        size: 0x20000,
        crc32: 0x7A0D8DE1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-12715.b4",
        size: 0x40000,
        crc32: 0x07051A52,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R213: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E606 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E603 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E604 },
    RomRegionDesc { name: "soundcpu", total_size: 0x60000, fill_byte: 0xFF, entries: E607 },
];
static RL213: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O104 },
];
static SET_SHDANCERJ: RomSetDesc = RomSetDesc {
    shortname: "shdancerj",
    parent: Some("shdancer"),
    bios: None,
    description: "Shadow Dancer (Japan)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R213,
};
static LAY_SHDANCERJ: SetRomLayout = SetRomLayout { shortname: "shdancerj", regions: RL213 };
static E608: &[RomEntry] = &[
    RomEntry {
        name: "epr-12772b.a6",
        size: 0x40000,
        crc32: 0x6868A4D4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-12771b.a5",
        size: 0x40000,
        crc32: 0x04E30C84,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R214: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E608 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E603 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E604 },
    RomRegionDesc { name: "soundcpu", total_size: 0x60000, fill_byte: 0xFF, entries: E607 },
];
static RL214: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O104 },
];
static SET_SHDANCER1: RomSetDesc = RomSetDesc {
    shortname: "shdancer1",
    parent: Some("shdancer"),
    bios: None,
    description: "Shadow Dancer (US)",
    year: "1989",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R214,
};
static LAY_SHDANCER1: SetRomLayout = SetRomLayout { shortname: "shdancer1", regions: RL214 };
static E609: &[RomEntry] = &[
    RomEntry {
        name: "epr-14730b.a4",
        size: 0x40000,
        crc32: 0xE72BC17A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14731b.a6",
        size: 0x40000,
        crc32: 0x6E3235B9,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E610: &[RomEntry] = &[RomEntry {
    name: "317-0197b.key",
    size: 0x2000,
    crc32: 0xF5B7C5B4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static E611: &[RomEntry] = &[
    RomEntry {
        name: "mpr-14719.c1",
        size: 0x40000,
        crc32: 0x8B58C743,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14720.c2",
        size: 0x40000,
        crc32: 0xF96D19F4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14721.c3",
        size: 0x40000,
        crc32: 0xC4CED91D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static E612: &[RomEntry] = &[
    RomEntry {
        name: "mpr-14726.c10",
        size: 0x100000,
        crc32: 0x7213D1D3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14732.a10",
        size: 0x100000,
        crc32: 0x04CED549,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14727.c11",
        size: 0x100000,
        crc32: 0x3B74E0F0,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14733.a11",
        size: 0x100000,
        crc32: 0x6DA0444F,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14728.c12",
        size: 0x80000,
        crc32: 0x5B921587,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14734.a12",
        size: 0x80000,
        crc32: 0x6F3F5ED9,
        offset: 0x480000,
        flags: RomFlags::NONE,
    },
];
static O105: &[RegionOp] = &[
    RegionOp::Chunk { src_off: 0x0, dst_off: 0x1, len: 0x100000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x100000, dst_off: 0x0, len: 0x100000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk {
        src_off: 0x200000,
        dst_off: 0x200001,
        len: 0x100000,
        mode: ChunkMode::Byte16,
    },
    RegionOp::Chunk {
        src_off: 0x300000,
        dst_off: 0x200000,
        len: 0x100000,
        mode: ChunkMode::Byte16,
    },
    RegionOp::Chunk { src_off: 0x400000, dst_off: 0x400001, len: 0x80000, mode: ChunkMode::Byte16 },
    RegionOp::Chunk { src_off: 0x480000, dst_off: 0x400000, len: 0x80000, mode: ChunkMode::Byte16 },
];
static E613: &[RomEntry] = &[
    RomEntry {
        name: "epr-14725.c7",
        size: 0x20000,
        crc32: 0x2B29684F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14724.c6",
        size: 0x80000,
        crc32: 0x47CBEA86,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14723.c5",
        size: 0x80000,
        crc32: 0xBC5ADC27,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14722.c4",
        size: 0x80000,
        crc32: 0x1BD081F8,
        offset: 0x120000,
        flags: RomFlags::NONE,
    },
];
static R215: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E609 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E610 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E611 },
    RomRegionDesc { name: "sprites", total_size: 0x500000, fill_byte: 0x00, entries: E612 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E613 },
];
static RL215: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x500000, fill_byte: 0x00, ops: O105 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_WWALLYJ: RomSetDesc = RomSetDesc {
    shortname: "wwallyj",
    parent: None,
    bios: None,
    description: "Wally wo Sagase! (rev B, Japan, 2 players) (FD1094 317-0197B)",
    year: "1992",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R215,
};
static LAY_WWALLYJ: SetRomLayout = SetRomLayout { shortname: "wwallyj", regions: RL215 };
static E614: &[RomEntry] = &[
    RomEntry {
        name: "epr-14730a.a4",
        size: 0x40000,
        crc32: 0xDAA7880E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14731a.a6",
        size: 0x40000,
        crc32: 0x5E36353B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E615: &[RomEntry] = &[RomEntry {
    name: "317-0197a.key",
    size: 0x2000,
    crc32: 0x2FB6A9A1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R216: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E614 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E615 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E611 },
    RomRegionDesc { name: "sprites", total_size: 0x500000, fill_byte: 0x00, entries: E612 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E613 },
];
static RL216: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x500000, fill_byte: 0x00, ops: O105 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_WWALLYJA: RomSetDesc = RomSetDesc {
    shortname: "wwallyja",
    parent: Some("wwallyj"),
    bios: None,
    description: "Wally wo Sagase! (rev A, Japan, 2 players) (FD1094 317-0197A)",
    year: "1992",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R216,
};
static LAY_WWALLYJA: SetRomLayout = SetRomLayout { shortname: "wwallyja", regions: RL216 };
static E616: &[RomEntry] = &[
    RomEntry {
        name: "epr-14736a.a4",
        size: 0x40000,
        crc32: 0xD897BCC6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14737a.a6",
        size: 0x40000,
        crc32: 0x64328385,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E617: &[RomEntry] = &[RomEntry {
    name: "317-0198a.key",
    size: 0x2000,
    crc32: 0x32D313A4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static R217: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E616 },
    RomRegionDesc { name: "maincpu:key", total_size: 0x2000, fill_byte: 0x00, entries: E617 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E611 },
    RomRegionDesc { name: "sprites", total_size: 0x500000, fill_byte: 0x00, entries: E612 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E613 },
];
static RL217: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "maincpu:key", logical_size: 0x2000, fill_byte: 0x00, ops: O10 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x500000, fill_byte: 0x00, ops: O105 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_WWALLYJA3P: RomSetDesc = RomSetDesc {
    shortname: "wwallyja3p",
    parent: Some("wwallyj"),
    bios: None,
    description: "Wally wo Sagase! (rev A, Japan, 3 players) (FD1094 317-0198A)",
    year: "1992",
    manufacturer: "Sega",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R217,
};
static LAY_WWALLYJA3P: SetRomLayout = SetRomLayout { shortname: "wwallyja3p", regions: RL217 };
static E618: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13165.a6",
        size: 0x40000,
        crc32: 0x2A0DBFF5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13164.a5",
        size: 0x40000,
        crc32: 0xF981A183,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R218: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E618 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E531 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E532 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E536 },
];
static RL218: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
];
static SET_ASTORM3D: RomSetDesc = RomSetDesc {
    shortname: "astorm3d",
    parent: Some("astorm"),
    bios: None,
    description: "Alien Storm (World, 3 Players) (bootleg of FD1094 317-0148 set)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R218,
};
static LAY_ASTORM3D: SetRomLayout = SetRomLayout { shortname: "astorm3d", regions: RL218 };
static E619: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13095.a6",
        size: 0x40000,
        crc32: 0xA29B1EEA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13094.a5",
        size: 0x40000,
        crc32: 0x81F4C6B6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R219: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E619 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E531 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E532 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E536 },
];
static RL219: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
];
static SET_ASTORMUD: RomSetDesc = RomSetDesc {
    shortname: "astormud",
    parent: Some("astorm"),
    bios: None,
    description: "Alien Storm (US, 3 Players) (bootleg of FD1094 317-0147 set)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R219,
};
static LAY_ASTORMUD: SetRomLayout = SetRomLayout { shortname: "astormud", regions: RL219 };
static E620: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13085.a6",
        size: 0x40000,
        crc32: 0xC0D7F3C2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13084.a5",
        size: 0x40000,
        crc32: 0x006635F0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R220: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E620 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E531 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E532 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E541 },
];
static RL220: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
];
static SET_ASTORMJD: RomSetDesc = RomSetDesc {
    shortname: "astormjd",
    parent: Some("astorm"),
    bios: None,
    description: "Alien Storm (Japan, 2 Players) (bootleg of FD1094 317-0146 set)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R220,
};
static LAY_ASTORMJD: SetRomLayout = SetRomLayout { shortname: "astormjd", regions: RL220 };
static E621: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-12911.a6",
        size: 0x20000,
        crc32: 0x2D634453,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-12910.a5",
        size: 0x20000,
        crc32: 0xE6D2E9CC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];
static R221: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0x00, entries: E621 },
    RomRegionDesc { name: "tiles", total_size: 0x30000, fill_byte: 0x00, entries: E544 },
    RomRegionDesc { name: "sprites", total_size: 0x20000, fill_byte: 0x00, entries: E545 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0xFF, entries: E546 },
];
static RL221: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x40000, fill_byte: 0x00, ops: O26 },
    RegionLayout { name: "tiles", logical_size: 0x30000, fill_byte: 0x00, ops: O8 },
    RegionLayout { name: "sprites", logical_size: 0x20000, fill_byte: 0x00, ops: O17 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O68 },
];
static SET_BLOXEEDD: RomSetDesc = RomSetDesc {
    shortname: "bloxeedd",
    parent: Some("bloxeed"),
    bios: None,
    description: "Bloxeed (Japan) (bootleg of FD1094 317-0139 set)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R221,
};
static LAY_BLOXEEDD: SetRomLayout = SetRomLayout { shortname: "bloxeedd", regions: RL221 };
static E622: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13794.a4",
        size: 0x40000,
        crc32: 0xB15DE2C5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13795.a6",
        size: 0x40000,
        crc32: 0x8FC7E524,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13784.a5",
        size: 0x40000,
        crc32: 0x80C8180D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13786.a7",
        size: 0x40000,
        crc32: 0x3095DAC0,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static R222: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E622 },
    RomRegionDesc { name: "tiles", total_size: 0x180000, fill_byte: 0x00, entries: E550 },
    RomRegionDesc { name: "sprites", total_size: 0x300000, fill_byte: 0x00, entries: E551 },
    RomRegionDesc { name: "soundcpu", total_size: 0x180000, fill_byte: 0xFF, entries: E552 },
];
static RL222: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "tiles", logical_size: 0x180000, fill_byte: 0x00, ops: O90 },
    RegionLayout { name: "sprites", logical_size: 0x600000, fill_byte: 0x00, ops: O91 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O90 },
];
static SET_CLTCHITRD: RomSetDesc = RomSetDesc {
    shortname: "cltchitrd",
    parent: Some("cltchitr"),
    bios: None,
    description: "Clutch Hitter (US) (bootleg of FD1094 317-0176 set)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R222,
};
static LAY_CLTCHITRD: SetRomLayout = SetRomLayout { shortname: "cltchitrd", regions: RL222 };
static E623: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13783.a4",
        size: 0x40000,
        crc32: 0xDAFD48AF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13796.a6",
        size: 0x40000,
        crc32: 0x219AAE33,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13785.a5",
        size: 0x40000,
        crc32: 0x09714762,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13797.a7",
        size: 0x40000,
        crc32: 0x361ADE9F,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static R223: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E623 },
    RomRegionDesc { name: "tiles", total_size: 0x180000, fill_byte: 0x00, entries: E550 },
    RomRegionDesc { name: "sprites", total_size: 0x380000, fill_byte: 0x00, entries: E555 },
    RomRegionDesc { name: "soundcpu", total_size: 0x120000, fill_byte: 0xFF, entries: E556 },
];
static RL223: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "tiles", logical_size: 0x180000, fill_byte: 0x00, ops: O90 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O92 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O93 },
];
static SET_CLTCHITRJD: RomSetDesc = RomSetDesc {
    shortname: "cltchitrjd",
    parent: Some("cltchitr"),
    bios: None,
    description: "Clutch Hitter (Japan) (bootleg of FD1094 317-0175 set)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R223,
};
static LAY_CLTCHITRJD: SetRomLayout = SetRomLayout { shortname: "cltchitrjd", regions: RL223 };
static E624: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-14802.a4",
        size: 0x80000,
        crc32: 0xAF74AF1C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-14902.a6",
        size: 0x80000,
        crc32: 0xC883404B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14793.a5",
        size: 0x80000,
        crc32: 0xDC9D7AF3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14795.a7",
        size: 0x80000,
        crc32: 0x7E5BF7D9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static R224: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E624 },
    RomRegionDesc { name: "tiles", total_size: 0x300000, fill_byte: 0x00, entries: E559 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E560 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1C0000, fill_byte: 0xFF, entries: E561 },
];
static RL224: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O94 },
    RegionLayout { name: "tiles", logical_size: 0x300000, fill_byte: 0x00, ops: O95 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O96 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O97 },
];
static SET_DESERTBRD: RomSetDesc = RomSetDesc {
    shortname: "desertbrd",
    parent: Some("desertbr"),
    bios: None,
    description: "Desert Breaker (World) (bootleg of FD1094 317-0196 set)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R224,
};
static LAY_DESERTBRD: SetRomLayout = SetRomLayout { shortname: "desertbrd", regions: RL224 };
static E625: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-14792.a4",
        size: 0x80000,
        crc32: 0xFD8ED26D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-14794.a6",
        size: 0x80000,
        crc32: 0x399F167D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14793.a5",
        size: 0x80000,
        crc32: 0xDC9D7AF3,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-14795.a7",
        size: 0x80000,
        crc32: 0x7E5BF7D9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static R225: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E625 },
    RomRegionDesc { name: "tiles", total_size: 0x300000, fill_byte: 0x00, entries: E559 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E560 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1C0000, fill_byte: 0xFF, entries: E561 },
];
static RL225: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x200000, fill_byte: 0x00, ops: O94 },
    RegionLayout { name: "tiles", logical_size: 0x300000, fill_byte: 0x00, ops: O95 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O96 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O97 },
];
static SET_DESERTBRJD: RomSetDesc = RomSetDesc {
    shortname: "desertbrjd",
    parent: Some("desertbr"),
    bios: None,
    description: "Desert Breaker (Japan) (bootleg of FD1094 317-0194 set)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R225,
};
static LAY_DESERTBRJD: SetRomLayout = SetRomLayout { shortname: "desertbrjd", regions: RL225 };
static E626: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-14160.a4",
        size: 0x40000,
        crc32: 0x22A6C8E3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-14161.a6",
        size: 0x40000,
        crc32: 0xD9EABA00,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14139.a5",
        size: 0x40000,
        crc32: 0x06C31531,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14141.a7",
        size: 0x40000,
        crc32: 0x080A494B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static R226: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E626 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E566 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E567 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E568 },
];
static RL226: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O98 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_DDCREWD: RomSetDesc = RomSetDesc {
    shortname: "ddcrewd",
    parent: Some("ddcrew"),
    bios: None,
    description: "D. D. Crew (World, 3 Players) (bootleg of FD1094 317-0190 set)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R226,
};
static LAY_DDCREWD: SetRomLayout = SetRomLayout { shortname: "ddcrewd", regions: RL226 };
static E627: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-14152.a4",
        size: 0x40000,
        crc32: 0x41B782D0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-14153.a6",
        size: 0x40000,
        crc32: 0x48070486,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14139.a5",
        size: 0x40000,
        crc32: 0x06C31531,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14141.a7",
        size: 0x40000,
        crc32: 0x080A494B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static R227: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E627 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E566 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E567 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E568 },
];
static RL227: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O98 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_DDCREWUD: RomSetDesc = RomSetDesc {
    shortname: "ddcrewud",
    parent: Some("ddcrew"),
    bios: None,
    description: "D. D. Crew (US, 4 Players) (bootleg of FD1094 317-0186 set)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R227,
};
static LAY_DDCREWUD: SetRomLayout = SetRomLayout { shortname: "ddcrewud", regions: RL227 };
static E628: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-14148.a4",
        size: 0x40000,
        crc32: 0xF3DDB3B9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-14149.a6",
        size: 0x40000,
        crc32: 0x98A83EE1,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14139.a5",
        size: 0x40000,
        crc32: 0x06C31531,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14141.a7",
        size: 0x40000,
        crc32: 0x080A494B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static R228: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E628 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E566 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E567 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E568 },
];
static RL228: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O98 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_DDCREW2D: RomSetDesc = RomSetDesc {
    shortname: "ddcrew2d",
    parent: Some("ddcrew"),
    bios: None,
    description: "D. D. Crew (World, 2 Players) (bootleg of FD1094 317-0184 set)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R228,
};
static LAY_DDCREW2D: SetRomLayout = SetRomLayout { shortname: "ddcrew2d", regions: RL228 };
static E629: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-14154.a4",
        size: 0x40000,
        crc32: 0x95749C77,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-14155.a6",
        size: 0x40000,
        crc32: 0xBEF3C932,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14139.a5",
        size: 0x40000,
        crc32: 0x06C31531,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14141.a7",
        size: 0x40000,
        crc32: 0x080A494B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static R229: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E629 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E566 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E567 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E568 },
];
static RL229: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O98 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_DDCREW1D: RomSetDesc = RomSetDesc {
    shortname: "ddcrew1d",
    parent: Some("ddcrew"),
    bios: None,
    description: "D. D. Crew (World, 4 Players) (bootleg of FD1094 317-0187 set)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R229,
};
static LAY_DDCREW1D: SetRomLayout = SetRomLayout { shortname: "ddcrew1d", regions: RL229 };
static E630: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-14150.a4",
        size: 0x40000,
        crc32: 0x1F267DE5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-14151.a6",
        size: 0x40000,
        crc32: 0x35074062,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14139.a5",
        size: 0x40000,
        crc32: 0x06C31531,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14141.a7",
        size: 0x40000,
        crc32: 0x080A494B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static R230: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E630 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E566 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E567 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E568 },
];
static RL230: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O98 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_DDCREWJD: RomSetDesc = RomSetDesc {
    shortname: "ddcrewjd",
    parent: Some("ddcrew"),
    bios: None,
    description: "D. D. Crew (Japan, 4 Players) (bootleg of FD1094 317-0185 set)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R230,
};
static LAY_DDCREWJD: SetRomLayout = SetRomLayout { shortname: "ddcrewjd", regions: RL230 };
static E631: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-14138.a4",
        size: 0x40000,
        crc32: 0x1A586BB2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-14140.a6",
        size: 0x40000,
        crc32: 0x43E030AE,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14139.a5",
        size: 0x40000,
        crc32: 0x06C31531,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpr-14141.a7",
        size: 0x40000,
        crc32: 0x080A494B,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static R231: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E631 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E566 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E567 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E568 },
];
static RL231: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O98 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_DDCREWJ2D: RomSetDesc = RomSetDesc {
    shortname: "ddcrewj2d",
    parent: Some("ddcrew"),
    bios: None,
    description: "D. D. Crew (Japan, 2 Players) (bootleg of FD1094 317-0182 set)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R231,
};
static LAY_DDCREWJ2D: SetRomLayout = SetRomLayout { shortname: "ddcrewj2d", regions: RL231 };
static E632: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13429.a4",
        size: 0x40000,
        crc32: 0x3D641671,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13430.a6",
        size: 0x40000,
        crc32: 0xF0BA14BE,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13411.a5",
        size: 0x40000,
        crc32: 0x5160167B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13413.a7",
        size: 0x40000,
        crc32: 0x656B3BD8,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static R232: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E632 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E585 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E586 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E587 },
];
static RL232: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O103 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
];
static SET_LGHOSTD: RomSetDesc = RomSetDesc {
    shortname: "lghostd",
    parent: Some("lghost"),
    bios: None,
    description: "Laser Ghost (World) (bootleg of FD1094 317-0166 set)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R232,
};
static LAY_LGHOSTD: SetRomLayout = SetRomLayout { shortname: "lghostd", regions: RL232 };
static E633: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13427.a4",
        size: 0x40000,
        crc32: 0x8E9E092E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13428.a6",
        size: 0x40000,
        crc32: 0x346D4BA3,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13411.a5",
        size: 0x40000,
        crc32: 0x5160167B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-13413.a7",
        size: 0x40000,
        crc32: 0x656B3BD8,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static R233: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E633 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E585 },
    RomRegionDesc { name: "sprites", total_size: 0x400000, fill_byte: 0x00, entries: E586 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E587 },
];
static RL233: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x100000, fill_byte: 0x00, ops: O89 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x800000, fill_byte: 0x00, ops: O103 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
];
static SET_LGHOSTUD: RomSetDesc = RomSetDesc {
    shortname: "lghostud",
    parent: Some("lghost"),
    bios: None,
    description: "Laser Ghost (US) (bootleg of FD1094 317-0165 set)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: R233,
};
static LAY_LGHOSTUD: SetRomLayout = SetRomLayout { shortname: "lghostud", regions: RL233 };
static E634: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13235.a6",
        size: 0x40000,
        crc32: 0x9973F6C3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13234.a5",
        size: 0x40000,
        crc32: 0xEF5098E9,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R234: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E634 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E594 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E595 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E596 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E597 },
];
static RL234: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
    RegionLayout { name: "mcu", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
];
static SET_MWALKD: RomSetDesc = RomSetDesc {
    shortname: "mwalkd",
    parent: Some("mwalk"),
    bios: None,
    description: "Michael Jackson's Moonwalker (World) (bootleg of FD1094/8751 317-0159 set)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R234,
};
static LAY_MWALKD: SetRomLayout = SetRomLayout { shortname: "mwalkd", regions: RL234 };
static E635: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13233.a6",
        size: 0x40000,
        crc32: 0xB34FE725,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13232.a5",
        size: 0x40000,
        crc32: 0x0D100FD4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R235: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E635 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E594 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E595 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E596 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E597 },
];
static RL235: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
    RegionLayout { name: "mcu", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
];
static SET_MWALKUD: RomSetDesc = RomSetDesc {
    shortname: "mwalkud",
    parent: Some("mwalk"),
    bios: None,
    description: "Michael Jackson's Moonwalker (US) (bootleg of FD1094/8751 317-0158 set)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R235,
};
static LAY_MWALKUD: SetRomLayout = SetRomLayout { shortname: "mwalkud", regions: RL235 };
static E636: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-13227.a6",
        size: 0x40000,
        crc32: 0xD8E00521,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-13226.a5",
        size: 0x40000,
        crc32: 0xCB0BA822,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static E637: &[RomEntry] = &[RomEntry {
    name: "315-5437.ic4",
    size: 0x1000,
    crc32: 0x4BF63BC1,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static R236: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E636 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E594 },
    RomRegionDesc { name: "sprites", total_size: 0x200000, fill_byte: 0x00, entries: E595 },
    RomRegionDesc { name: "soundcpu", total_size: 0xE0000, fill_byte: 0xFF, entries: E596 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: E637 },
];
static RL236: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x200000, fill_byte: 0x00, ops: O87 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O88 },
    RegionLayout { name: "mcu", logical_size: 0x10000, fill_byte: 0x00, ops: O6 },
];
static SET_MWALKJD: RomSetDesc = RomSetDesc {
    shortname: "mwalkjd",
    parent: Some("mwalk"),
    bios: None,
    description: "Michael Jackson's Moonwalker (Japan) (bootleg of FD1094/8751 317-0157 set)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R236,
};
static LAY_MWALKJD: SetRomLayout = SetRomLayout { shortname: "mwalkjd", regions: RL236 };
static E638: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-14730b.a4",
        size: 0x40000,
        crc32: 0x1D46F791,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-14731b.a6",
        size: 0x40000,
        crc32: 0xA0F6325E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R237: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E638 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E611 },
    RomRegionDesc { name: "sprites", total_size: 0x500000, fill_byte: 0x00, entries: E612 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E613 },
];
static RL237: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x500000, fill_byte: 0x00, ops: O105 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_WWALLYJD: RomSetDesc = RomSetDesc {
    shortname: "wwallyjd",
    parent: Some("wwallyj"),
    bios: None,
    description: "Wally wo Sagase! (rev B, Japan) (bootleg of FD1094 317-0197B set)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R237,
};
static LAY_WWALLYJD: SetRomLayout = SetRomLayout { shortname: "wwallyjd", regions: RL237 };
static E639: &[RomEntry] = &[
    RomEntry {
        name: "bootleg_epr-14730a.a4",
        size: 0x40000,
        crc32: 0x0D9FB6DF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bootleg_epr-14731a.a6",
        size: 0x40000,
        crc32: 0xB88C140D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];
static R238: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E639 },
    RomRegionDesc { name: "tiles", total_size: 0xC0000, fill_byte: 0x00, entries: E611 },
    RomRegionDesc { name: "sprites", total_size: 0x500000, fill_byte: 0x00, entries: E612 },
    RomRegionDesc { name: "soundcpu", total_size: 0x1A0000, fill_byte: 0xFF, entries: E613 },
];
static RL238: &[RegionLayout] = &[
    RegionLayout { name: "maincpu", logical_size: 0x80000, fill_byte: 0x00, ops: O44 },
    RegionLayout { name: "tiles", logical_size: 0xC0000, fill_byte: 0x00, ops: O45 },
    RegionLayout { name: "sprites", logical_size: 0x500000, fill_byte: 0x00, ops: O105 },
    RegionLayout { name: "soundcpu", logical_size: 0x200000, fill_byte: 0xFF, ops: O99 },
];
static SET_WWALLYJAD: RomSetDesc = RomSetDesc {
    shortname: "wwallyjad",
    parent: Some("wwallyj"),
    bios: None,
    description: "Wally wo Sagase! (rev A, Japan) (bootleg of FD1094 317-0197A set)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "sega_s18",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0_f64,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: R238,
};
static LAY_WWALLYJAD: SetRomLayout = SetRomLayout { shortname: "wwallyjad", regions: RL238 };

/// All registered ROM set manifests in this Sega subgroup.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &SET_BODYSLAM,
    &SET_DUMPMTMT,
    &SET_MJLEAGUE,
    &SET_QUARTET,
    &SET_QUARTETA,
    &SET_QUARTET2,
    &SET_QUARTET2A,
    &SET_ALIENSYN5,
    &SET_ALIENSYN2,
    &SET_ALIENSYNJO,
    &SET_ACEATTACA,
    &SET_AFIGHTER,
    &SET_AFIGHTERA,
    &SET_AFIGHTERB,
    &SET_AFIGHTERC,
    &SET_AFIGHTERD,
    &SET_ALEXKIDD,
    &SET_ALEXKIDD1,
    &SET_FANTZONE,
    &SET_FANTZONE1,
    &SET_FANTZONEP,
    &SET_FANTZONEE,
    &SET_FANTZONEPR,
    &SET_PASSSHT16A,
    &SET_SDI,
    &SET_SDIA,
    &SET_SHINOBI,
    &SET_SHINOBI1,
    &SET_SHINOBLS,
    &SET_SHINOBLB,
    &SET_SJRYUKO1,
    &SET_TETRIS,
    &SET_TETRIS3,
    &SET_TIMESCAN1,
    &SET_WB31,
    &SET_WB35,
    &SET_WB31D,
    &SET_WB35D,
    &SET_SHINOBI1D,
    &SET_TETRISD,
    &SET_TETRIS3D,
    &SET_ACEATTAC,
    &SET_ALIENSYN,
    &SET_ALIENSYN7,
    &SET_ALIENSYN3,
    &SET_ALIENSYNJ,
    &SET_AFIGHTERE,
    &SET_AFIGHTERF,
    &SET_AFIGHTERG,
    &SET_AFIGHTERH,
    &SET_ALTBEAST,
    &SET_ALTBEASTJ,
    &SET_ALTBEAST6,
    &SET_ALTBEAST5,
    &SET_ALTBEAST4,
    &SET_ALTBEASTJ3,
    &SET_ALTBEAST2,
    &SET_ALTBEASTJ1,
    &SET_AURAIL,
    &SET_AURAIL1,
    &SET_AURAILJ,
    &SET_BAYROUTE,
    &SET_BAYROUTEJ,
    &SET_BAYROUTE1,
    &SET_BULLET,
    &SET_COTTON,
    &SET_COTTONU,
    &SET_COTTONJ,
    &SET_COTTONJA,
    &SET_DDUX,
    &SET_DDUXJ,
    &SET_DDUX1,
    &SET_DUNKSHOT,
    &SET_DUNKSHOTA,
    &SET_DUNKSHOTO,
    &SET_ESWAT,
    &SET_ESWATU,
    &SET_ESWATJ,
    &SET_ESWATJ1,
    &SET_EXCTLEAG,
    &SET_FPOINT,
    &SET_FPOINT1,
    &SET_GOLDNAXE,
    &SET_GOLDNAXEU,
    &SET_GOLDNAXEJ,
    &SET_GOLDNAXE3,
    &SET_GOLDNAXE2,
    &SET_GOLDNAXE1,
    &SET_HWCHAMP,
    &SET_HWCHAMPA,
    &SET_HWCHAMPJ,
    &SET_MVP,
    &SET_MVPJ,
    &SET_PASSSHT,
    &SET_PASSSHTA,
    &SET_PASSSHTJ,
    &SET_CENCOURT,
    &SET_RIOTCITY,
    &SET_RYUKYU,
    &SET_RYUKYUA,
    &SET_DEFENSE,
    &SET_SDIB,
    &SET_SDIBL,
    &SET_SHINOBI6,
    &SET_SHINOBI5,
    &SET_SHINOBI4,
    &SET_SHINOBI3,
    &SET_SHINOBI2,
    &SET_SONICBOM,
    &SET_SJRYUKO,
    &SET_SUPRLEAG,
    &SET_TETRIS2,
    &SET_TETRIS1,
    &SET_TIMESCAN,
    &SET_TIMESCAN3,
    &SET_TORYUMON,
    &SET_TTURF,
    &SET_TTURFU,
    &SET_ULTRACIN,
    &SET_WB3,
    &SET_WB34,
    &SET_WB33,
    &SET_WB32,
    &SET_WRESTWAR,
    &SET_WRESTWAR2,
    &SET_WRESTWAR1,
    &SET_FANTZN2X,
    &SET_FANTZN2XP,
    &SET_FANTZONETA,
    &SET_ATOMICP,
    &SET_SNAPPER,
    &SET_LOCKONPH,
    &SET_SHINOBI2D,
    &SET_FPOINTD,
    &SET_FPOINT1D,
    &SET_TETRIS2D,
    &SET_TETRIS1D,
    &SET_DDUXD,
    &SET_DDUXJD,
    &SET_ALTBEAST5D,
    &SET_ALTBEASTJ3D,
    &SET_AURAIL1D,
    &SET_AURAILJD,
    &SET_MVPD,
    &SET_MVPJD,
    &SET_COTTOND,
    &SET_COTTONUD,
    &SET_COTTONJAD,
    &SET_COTTONJD,
    &SET_BAYROUTED,
    &SET_BAYROUTEJD,
    &SET_EXCTLEAGD,
    &SET_SONICBOMD,
    &SET_RYUKYUD,
    &SET_HWCHAMPJD,
    &SET_BULLETD,
    &SET_ESWATD,
    &SET_ESWATUD,
    &SET_ESWATJD,
    &SET_ESWATJ1D,
    &SET_GOLDNAXEUD,
    &SET_GOLDNAXE3D,
    &SET_GOLDNAXE1D,
    &SET_GOLDNAXEJD,
    &SET_PASSSHTD,
    &SET_PASSSHTAD,
    &SET_PASSSHTJD,
    &SET_WB34D,
    &SET_WB33D,
    &SET_WB32D,
    &SET_WRESTWAR2D,
    &SET_WRESTWAR1D,
    &SET_SDIBL2,
    &SET_SDIBL3,
    &SET_SDIBL4,
    &SET_SDIBL5,
    &SET_SDIBL6,
    &SET_FPOINTBL,
    &SET_FPOINTBJ,
    &SET_PASSSHTB,
    &SET_WB3BBL,
    &SET_DDUXBL,
    &SET_ALTBEASTBL,
    &SET_MUTANTWARR,
    &SET_ESWATBL,
    &SET_TETRISBL,
    &SET_SHDANCBL,
    &SET_TETRBX,
    &SET_SHINFZ,
    &SET_ASTORM,
    &SET_ASTORM3,
    &SET_ASTORMU,
    &SET_ASTORMJ,
    &SET_BLOXEED,
    &SET_BLOXEEDA,
    &SET_CLTCHITR,
    &SET_CLTCHITRJ,
    &SET_DESERTBR,
    &SET_DESERTBRJ,
    &SET_DDCREW,
    &SET_DDCREWU,
    &SET_DDCREW2,
    &SET_DDCREW1,
    &SET_DDCREWJ,
    &SET_DDCREWJ2,
    &SET_HAMAWAY,
    &SET_LGHOST,
    &SET_LGHOSTU,
    &SET_LGHOSTJ,
    &SET_MWALK,
    &SET_MWALKU,
    &SET_MWALKJ,
    &SET_SHDANCER,
    &SET_SHDANCERJ,
    &SET_SHDANCER1,
    &SET_WWALLYJ,
    &SET_WWALLYJA,
    &SET_WWALLYJA3P,
    &SET_ASTORM3D,
    &SET_ASTORMUD,
    &SET_ASTORMJD,
    &SET_BLOXEEDD,
    &SET_CLTCHITRD,
    &SET_CLTCHITRJD,
    &SET_DESERTBRD,
    &SET_DESERTBRJD,
    &SET_DDCREWD,
    &SET_DDCREWUD,
    &SET_DDCREW2D,
    &SET_DDCREW1D,
    &SET_DDCREWJD,
    &SET_DDCREWJ2D,
    &SET_LGHOSTD,
    &SET_LGHOSTUD,
    &SET_MWALKD,
    &SET_MWALKUD,
    &SET_MWALKJD,
    &SET_WWALLYJD,
    &SET_WWALLYJAD,
];

/// All logical ROM unpacking recipes in this Sega subgroup.
pub static ROM_LAYOUTS: &[&SetRomLayout] = &[
    &LAY_BODYSLAM,
    &LAY_DUMPMTMT,
    &LAY_MJLEAGUE,
    &LAY_QUARTET,
    &LAY_QUARTETA,
    &LAY_QUARTET2,
    &LAY_QUARTET2A,
    &LAY_ALIENSYN5,
    &LAY_ALIENSYN2,
    &LAY_ALIENSYNJO,
    &LAY_ACEATTACA,
    &LAY_AFIGHTER,
    &LAY_AFIGHTERA,
    &LAY_AFIGHTERB,
    &LAY_AFIGHTERC,
    &LAY_AFIGHTERD,
    &LAY_ALEXKIDD,
    &LAY_ALEXKIDD1,
    &LAY_FANTZONE,
    &LAY_FANTZONE1,
    &LAY_FANTZONEP,
    &LAY_FANTZONEE,
    &LAY_FANTZONEPR,
    &LAY_PASSSHT16A,
    &LAY_SDI,
    &LAY_SDIA,
    &LAY_SHINOBI,
    &LAY_SHINOBI1,
    &LAY_SHINOBLS,
    &LAY_SHINOBLB,
    &LAY_SJRYUKO1,
    &LAY_TETRIS,
    &LAY_TETRIS3,
    &LAY_TIMESCAN1,
    &LAY_WB31,
    &LAY_WB35,
    &LAY_WB31D,
    &LAY_WB35D,
    &LAY_SHINOBI1D,
    &LAY_TETRISD,
    &LAY_TETRIS3D,
    &LAY_ACEATTAC,
    &LAY_ALIENSYN,
    &LAY_ALIENSYN7,
    &LAY_ALIENSYN3,
    &LAY_ALIENSYNJ,
    &LAY_AFIGHTERE,
    &LAY_AFIGHTERF,
    &LAY_AFIGHTERG,
    &LAY_AFIGHTERH,
    &LAY_ALTBEAST,
    &LAY_ALTBEASTJ,
    &LAY_ALTBEAST6,
    &LAY_ALTBEAST5,
    &LAY_ALTBEAST4,
    &LAY_ALTBEASTJ3,
    &LAY_ALTBEAST2,
    &LAY_ALTBEASTJ1,
    &LAY_AURAIL,
    &LAY_AURAIL1,
    &LAY_AURAILJ,
    &LAY_BAYROUTE,
    &LAY_BAYROUTEJ,
    &LAY_BAYROUTE1,
    &LAY_BULLET,
    &LAY_COTTON,
    &LAY_COTTONU,
    &LAY_COTTONJ,
    &LAY_COTTONJA,
    &LAY_DDUX,
    &LAY_DDUXJ,
    &LAY_DDUX1,
    &LAY_DUNKSHOT,
    &LAY_DUNKSHOTA,
    &LAY_DUNKSHOTO,
    &LAY_ESWAT,
    &LAY_ESWATU,
    &LAY_ESWATJ,
    &LAY_ESWATJ1,
    &LAY_EXCTLEAG,
    &LAY_FPOINT,
    &LAY_FPOINT1,
    &LAY_GOLDNAXE,
    &LAY_GOLDNAXEU,
    &LAY_GOLDNAXEJ,
    &LAY_GOLDNAXE3,
    &LAY_GOLDNAXE2,
    &LAY_GOLDNAXE1,
    &LAY_HWCHAMP,
    &LAY_HWCHAMPA,
    &LAY_HWCHAMPJ,
    &LAY_MVP,
    &LAY_MVPJ,
    &LAY_PASSSHT,
    &LAY_PASSSHTA,
    &LAY_PASSSHTJ,
    &LAY_CENCOURT,
    &LAY_RIOTCITY,
    &LAY_RYUKYU,
    &LAY_RYUKYUA,
    &LAY_DEFENSE,
    &LAY_SDIB,
    &LAY_SDIBL,
    &LAY_SHINOBI6,
    &LAY_SHINOBI5,
    &LAY_SHINOBI4,
    &LAY_SHINOBI3,
    &LAY_SHINOBI2,
    &LAY_SONICBOM,
    &LAY_SJRYUKO,
    &LAY_SUPRLEAG,
    &LAY_TETRIS2,
    &LAY_TETRIS1,
    &LAY_TIMESCAN,
    &LAY_TIMESCAN3,
    &LAY_TORYUMON,
    &LAY_TTURF,
    &LAY_TTURFU,
    &LAY_ULTRACIN,
    &LAY_WB3,
    &LAY_WB34,
    &LAY_WB33,
    &LAY_WB32,
    &LAY_WRESTWAR,
    &LAY_WRESTWAR2,
    &LAY_WRESTWAR1,
    &LAY_FANTZN2X,
    &LAY_FANTZN2XP,
    &LAY_FANTZONETA,
    &LAY_ATOMICP,
    &LAY_SNAPPER,
    &LAY_LOCKONPH,
    &LAY_SHINOBI2D,
    &LAY_FPOINTD,
    &LAY_FPOINT1D,
    &LAY_TETRIS2D,
    &LAY_TETRIS1D,
    &LAY_DDUXD,
    &LAY_DDUXJD,
    &LAY_ALTBEAST5D,
    &LAY_ALTBEASTJ3D,
    &LAY_AURAIL1D,
    &LAY_AURAILJD,
    &LAY_MVPD,
    &LAY_MVPJD,
    &LAY_COTTOND,
    &LAY_COTTONUD,
    &LAY_COTTONJAD,
    &LAY_COTTONJD,
    &LAY_BAYROUTED,
    &LAY_BAYROUTEJD,
    &LAY_EXCTLEAGD,
    &LAY_SONICBOMD,
    &LAY_RYUKYUD,
    &LAY_HWCHAMPJD,
    &LAY_BULLETD,
    &LAY_ESWATD,
    &LAY_ESWATUD,
    &LAY_ESWATJD,
    &LAY_ESWATJ1D,
    &LAY_GOLDNAXEUD,
    &LAY_GOLDNAXE3D,
    &LAY_GOLDNAXE1D,
    &LAY_GOLDNAXEJD,
    &LAY_PASSSHTD,
    &LAY_PASSSHTAD,
    &LAY_PASSSHTJD,
    &LAY_WB34D,
    &LAY_WB33D,
    &LAY_WB32D,
    &LAY_WRESTWAR2D,
    &LAY_WRESTWAR1D,
    &LAY_SDIBL2,
    &LAY_SDIBL3,
    &LAY_SDIBL4,
    &LAY_SDIBL5,
    &LAY_SDIBL6,
    &LAY_FPOINTBL,
    &LAY_FPOINTBJ,
    &LAY_PASSSHTB,
    &LAY_WB3BBL,
    &LAY_DDUXBL,
    &LAY_ALTBEASTBL,
    &LAY_MUTANTWARR,
    &LAY_ESWATBL,
    &LAY_TETRISBL,
    &LAY_SHDANCBL,
    &LAY_TETRBX,
    &LAY_SHINFZ,
    &LAY_ASTORM,
    &LAY_ASTORM3,
    &LAY_ASTORMU,
    &LAY_ASTORMJ,
    &LAY_BLOXEED,
    &LAY_BLOXEEDA,
    &LAY_CLTCHITR,
    &LAY_CLTCHITRJ,
    &LAY_DESERTBR,
    &LAY_DESERTBRJ,
    &LAY_DDCREW,
    &LAY_DDCREWU,
    &LAY_DDCREW2,
    &LAY_DDCREW1,
    &LAY_DDCREWJ,
    &LAY_DDCREWJ2,
    &LAY_HAMAWAY,
    &LAY_LGHOST,
    &LAY_LGHOSTU,
    &LAY_LGHOSTJ,
    &LAY_MWALK,
    &LAY_MWALKU,
    &LAY_MWALKJ,
    &LAY_SHDANCER,
    &LAY_SHDANCERJ,
    &LAY_SHDANCER1,
    &LAY_WWALLYJ,
    &LAY_WWALLYJA,
    &LAY_WWALLYJA3P,
    &LAY_ASTORM3D,
    &LAY_ASTORMUD,
    &LAY_ASTORMJD,
    &LAY_BLOXEEDD,
    &LAY_CLTCHITRD,
    &LAY_CLTCHITRJD,
    &LAY_DESERTBRD,
    &LAY_DESERTBRJD,
    &LAY_DDCREWD,
    &LAY_DDCREWUD,
    &LAY_DDCREW2D,
    &LAY_DDCREW1D,
    &LAY_DDCREWJD,
    &LAY_DDCREWJ2D,
    &LAY_LGHOSTD,
    &LAY_LGHOSTUD,
    &LAY_MWALKD,
    &LAY_MWALKUD,
    &LAY_MWALKJD,
    &LAY_WWALLYJD,
    &LAY_WWALLYJAD,
];

/// Per-set MAME machine/input/init metadata.
pub static GAME_META: &[SegaGameMeta] = &[
    SegaGameMeta {
        shortname: "bodyslam",
        machine: "system16a_i8751",
        input: "bodyslam",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "dumpmtmt",
        machine: "system16a_i8751",
        input: "bodyslam",
        init: "init_dumpmtmt",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "mjleague",
        machine: "system16a",
        input: "mjleague",
        init: "init_mjleague",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "quartet",
        machine: "system16a_i8751",
        input: "quartet",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "quarteta",
        machine: "system16a_i8751",
        input: "quartet",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "quartet2",
        machine: "system16a_i8751",
        input: "quart2",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "quartet2a",
        machine: "system16a",
        input: "quart2",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "aliensyn5",
        machine: "system16a_fd1089b",
        input: "aliensyn",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "aliensyn2",
        machine: "system16a_fd1089a",
        input: "aliensyn",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "aliensynjo",
        machine: "system16a_fd1089a",
        input: "aliensynj",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "aceattaca",
        machine: "aceattaca_fd1094",
        input: "aceattaca",
        init: "init_aceattaca",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "afighter",
        machine: "system16a_fd1089a_no7751",
        input: "afighter",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "afightera",
        machine: "system16a_no7751",
        input: "afighter",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "afighterb",
        machine: "system16a_no7751",
        input: "afighter_analog",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "afighterc",
        machine: "system16a_fd1089b_no7751",
        input: "afighter",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "afighterd",
        machine: "system16a_fd1089b_no7751",
        input: "afighter_analog",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "alexkidd",
        machine: "system16a",
        input: "alexkidd",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "alexkidd1",
        machine: "system16a_fd1089a",
        input: "alexkidd",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "fantzone",
        machine: "system16a_no7751",
        input: "fantzone",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "fantzone1",
        machine: "system16a_no7751",
        input: "fantzone",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "fantzonep",
        machine: "system16a_no7751p",
        input: "fantzone",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "fantzonee",
        machine: "system16a_fd1089b_no7751",
        input: "fantzone",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "fantzonepr",
        machine: "system16a_no7751",
        input: "fantzone",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "passsht16a",
        machine: "system16a_fd1094",
        input: "passsht16a",
        init: "init_passsht16a",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "sdi",
        machine: "system16a_fd1089b_no7751",
        input: "sdi",
        init: "init_sdi",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "sdia",
        machine: "system16a_fd1089b_no7751",
        input: "sdi",
        init: "init_sdi",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "shinobi",
        machine: "system16a",
        input: "shinobi",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "shinobi1",
        machine: "system16a_fd1094",
        input: "shinobi",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "shinobls",
        machine: "system16a",
        input: "shinobi",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "shinoblb",
        machine: "system16a",
        input: "shinobi",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "sjryuko1",
        machine: "system16a_fd1089b",
        input: "sjryuko",
        init: "init_sjryukoa",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "tetris",
        machine: "system16a_fd1094_no7751",
        input: "tetris",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "tetris3",
        machine: "system16a_fd1094_no7751",
        input: "tetris",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "timescan1",
        machine: "system16a_fd1089b",
        input: "timescan",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "wb31",
        machine: "system16a_fd1094_no7751",
        input: "wb3",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "wb35",
        machine: "system16a_fd1089a_no7751",
        input: "wb3",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "wb31d",
        machine: "system16a_no7751",
        input: "wb3",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "wb35d",
        machine: "system16a_no7751",
        input: "wb3",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "shinobi1d",
        machine: "system16a",
        input: "shinobi",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "tetrisd",
        machine: "system16a_no7751",
        input: "tetris",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "tetris3d",
        machine: "system16a_no7751",
        input: "tetris",
        init: "init_generic",
        source_driver: "segas16a",
    },
    SegaGameMeta {
        shortname: "aceattac",
        machine: "aceattacb_fd1094",
        input: "aceattac",
        init: "init_aceattac_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "aliensyn",
        machine: "system16b",
        input: "aliensyn",
        init: "init_generic_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "aliensyn7",
        machine: "system16b_mc8123",
        input: "aliensyn",
        init: "init_aliensyn7_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "aliensyn3",
        machine: "system16b_fd1089a",
        input: "aliensyn",
        init: "init_generic_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "aliensynj",
        machine: "system16b_fd1089a",
        input: "aliensynj",
        init: "init_generic_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "afightere",
        machine: "system16b",
        input: "afighter_analog",
        init: "init_generic_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "afighterf",
        machine: "system16b_fd1089b",
        input: "afighter_analog",
        init: "init_generic_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "afighterg",
        machine: "system16b_fd1089b",
        input: "afighter",
        init: "init_generic_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "afighterh",
        machine: "system16b_fd1089a",
        input: "afighter",
        init: "init_generic_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "altbeast",
        machine: "system16b_i8751",
        input: "altbeast",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "altbeastj",
        machine: "system16b_i8751",
        input: "altbeast",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "altbeast6",
        machine: "system16b_i8751",
        input: "altbeast",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "altbeast5",
        machine: "system16b_fd1094",
        input: "altbeast",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "altbeast4",
        machine: "system16b_mc8123",
        input: "altbeast",
        init: "init_altbeas4_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "altbeastj3",
        machine: "system16b_fd1094",
        input: "altbeast",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "altbeast2",
        machine: "system16b_mc8123",
        input: "altbeast",
        init: "init_altbeas4_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "altbeastj1",
        machine: "system16b_fd1094",
        input: "altbeast",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "aurail",
        machine: "system16b",
        input: "aurail",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "aurail1",
        machine: "system16b_fd1089b",
        input: "aurail",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "aurailj",
        machine: "system16b_fd1089a",
        input: "aurail",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "bayroute",
        machine: "system16b_fd1094",
        input: "bayroute",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "bayroutej",
        machine: "system16b_fd1094",
        input: "bayroute",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "bayroute1",
        machine: "system16b",
        input: "bayroute",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "bullet",
        machine: "system16b_fd1094",
        input: "bullet",
        init: "init_generic_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "cotton",
        machine: "system16b_fd1094",
        input: "cotton",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "cottonu",
        machine: "system16b_fd1094",
        input: "cotton",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "cottonj",
        machine: "system16b_fd1094",
        input: "cotton",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "cottonja",
        machine: "system16b_fd1094",
        input: "cotton",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "ddux",
        machine: "system16b_fd1094",
        input: "ddux",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "dduxj",
        machine: "system16b_fd1094",
        input: "ddux",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "ddux1",
        machine: "system16b_i8751",
        input: "ddux",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "dunkshot",
        machine: "system16b_fd1089a",
        input: "dunkshot",
        init: "init_dunkshot_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "dunkshota",
        machine: "system16b_fd1089a",
        input: "dunkshot",
        init: "init_dunkshot_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "dunkshoto",
        machine: "system16b_fd1089a",
        input: "dunkshoto",
        init: "init_dunkshot_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "eswat",
        machine: "system16b_fd1094_5797",
        input: "eswat",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "eswatu",
        machine: "system16b_fd1094_5797",
        input: "eswat",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "eswatj",
        machine: "system16b_fd1094_5797",
        input: "eswat",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "eswatj1",
        machine: "system16b_fd1094",
        input: "eswat",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "exctleag",
        machine: "system16b_fd1094",
        input: "exctleag",
        init: "init_exctleag_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "fpoint",
        machine: "system16b_fd1094",
        input: "fpoint",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "fpoint1",
        machine: "system16b_fd1094",
        input: "fpoint",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "goldnaxe",
        machine: "system16b_i8751_5797",
        input: "goldnaxe",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "goldnaxeu",
        machine: "system16b_fd1094_5797",
        input: "goldnaxe",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "goldnaxej",
        machine: "system16b_fd1094",
        input: "goldnaxe",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "goldnaxe3",
        machine: "system16b_fd1094",
        input: "goldnaxe",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "goldnaxe2",
        machine: "system16b_i8751",
        input: "goldnaxe",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "goldnaxe1",
        machine: "system16b_fd1094_5797",
        input: "goldnaxe",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "hwchamp",
        machine: "hwchamp",
        input: "hwchamp",
        init: "init_hwchamp_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "hwchampa",
        machine: "hwchamp",
        input: "hwchamp",
        init: "init_hwchamp_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "hwchampj",
        machine: "hwchamp_fd1094",
        input: "hwchamp",
        init: "init_hwchamp_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "mvp",
        machine: "system16b_fd1094_5797",
        input: "mvp",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "mvpj",
        machine: "system16b_fd1094",
        input: "mvp",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "passsht",
        machine: "system16b_fd1094",
        input: "passsht",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "passshta",
        machine: "system16b_fd1094",
        input: "passshtj",
        init: "init_passshtj_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "passshtj",
        machine: "system16b_fd1094",
        input: "passshtj",
        init: "init_passshtj_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "cencourt",
        machine: "system16b_mc8123",
        input: "cencourt",
        init: "init_cencourt_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "riotcity",
        machine: "system16b",
        input: "riotcity",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "ryukyu",
        machine: "system16b_fd1094",
        input: "ryukyu",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "ryukyua",
        machine: "system16b_fd1094",
        input: "ryukyu",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "defense",
        machine: "system16b_fd1089a",
        input: "sdi",
        init: "init_defense_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "sdib",
        machine: "system16b_fd1089a",
        input: "sdi",
        init: "init_defense_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "sdibl",
        machine: "system16b",
        input: "sdi",
        init: "init_sdi_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "shinobi6",
        machine: "system16b",
        input: "shinobi",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "shinobi5",
        machine: "system16b",
        input: "shinobi",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "shinobi4",
        machine: "system16b_mc8123",
        input: "shinobi",
        init: "init_shinobi4_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "shinobi3",
        machine: "system16b_mc8123",
        input: "shinobi",
        init: "init_shinobi3_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "shinobi2",
        machine: "system16b_fd1094",
        input: "shinobi",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "sonicbom",
        machine: "system16b_fd1094",
        input: "sonicbom",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "sjryuko",
        machine: "system16b_fd1089b",
        input: "sjryuko",
        init: "init_sjryuko_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "suprleag",
        machine: "system16b_fd1094",
        input: "exctleag",
        init: "init_exctleag_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "tetris2",
        machine: "system16b_fd1094",
        input: "tetris",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "tetris1",
        machine: "system16b_fd1094",
        input: "tetris",
        init: "init_generic_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "timescan",
        machine: "system16b",
        input: "timescan",
        init: "init_timescan_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "timescan3",
        machine: "system16b_fd1089b",
        input: "timescan",
        init: "init_timescan_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "toryumon",
        machine: "system16b_5797",
        input: "toryumon",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "tturf",
        machine: "system16b_i8751",
        input: "tturf",
        init: "init_tturf_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "tturfu",
        machine: "system16b_i8751",
        input: "tturf",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "ultracin",
        machine: "system16b_5797",
        input: "ultracin",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "wb3",
        machine: "system16b_i8751",
        input: "wb3",
        init: "init_wb3_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "wb34",
        machine: "system16b_fd1094",
        input: "wb3",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "wb33",
        machine: "system16b_fd1094",
        input: "wb3",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "wb32",
        machine: "system16b_fd1094",
        input: "wb3",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "wrestwar",
        machine: "system16b_i8751",
        input: "wrestwar",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "wrestwar2",
        machine: "system16b_fd1094",
        input: "wrestwar",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "wrestwar1",
        machine: "system16b_fd1094",
        input: "wrestwar",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "fantzn2x",
        machine: "system16c",
        input: "fz2",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "fantzn2xp",
        machine: "system16c",
        input: "fz2",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "fantzoneta",
        machine: "system16b",
        input: "fantzoneta",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "atomicp",
        machine: "atomicp",
        input: "atomicp",
        init: "init_generic_korean",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "snapper",
        machine: "atomicp",
        input: "snapper",
        init: "init_snapper",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "lockonph",
        machine: "lockonph",
        input: "lockonph",
        init: "init_lockonph",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "shinobi2d",
        machine: "system16b",
        input: "shinobi",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "fpointd",
        machine: "system16b",
        input: "fpoint",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "fpoint1d",
        machine: "system16b",
        input: "fpoint",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "tetris2d",
        machine: "system16b",
        input: "tetris",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "tetris1d",
        machine: "system16b",
        input: "tetris",
        init: "init_generic_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "dduxd",
        machine: "system16b",
        input: "ddux",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "dduxjd",
        machine: "system16b",
        input: "ddux",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "altbeast5d",
        machine: "system16b",
        input: "altbeast",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "altbeastj3d",
        machine: "system16b",
        input: "altbeast",
        init: "init_generic_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "aurail1d",
        machine: "system16b",
        input: "aurail",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "aurailjd",
        machine: "system16b",
        input: "aurail",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "mvpd",
        machine: "system16b_5797",
        input: "mvp",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "mvpjd",
        machine: "system16b",
        input: "mvp",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "cottond",
        machine: "system16b",
        input: "cotton",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "cottonud",
        machine: "system16b",
        input: "cotton",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "cottonjad",
        machine: "system16b",
        input: "cotton",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "cottonjd",
        machine: "system16b",
        input: "cotton",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "bayrouted",
        machine: "system16b",
        input: "bayroute",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "bayroutejd",
        machine: "system16b",
        input: "bayroute",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "exctleagd",
        machine: "system16b",
        input: "exctleag",
        init: "init_exctleag_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "sonicbomd",
        machine: "system16b",
        input: "sonicbom",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "ryukyud",
        machine: "system16b",
        input: "ryukyu",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "hwchampjd",
        machine: "hwchamp",
        input: "hwchamp",
        init: "init_hwchamp_5521",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "bulletd",
        machine: "system16b",
        input: "bullet",
        init: "init_generic_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "eswatd",
        machine: "system16b_5797",
        input: "eswat",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "eswatud",
        machine: "system16b_5797",
        input: "eswat",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "eswatjd",
        machine: "system16b_5797",
        input: "eswat",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "eswatj1d",
        machine: "system16b",
        input: "eswat",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "goldnaxeud",
        machine: "system16b_5797",
        input: "goldnaxe",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "goldnaxe3d",
        machine: "system16b",
        input: "goldnaxe",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "goldnaxe1d",
        machine: "system16b_5797",
        input: "goldnaxe",
        init: "init_generic_5797",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "goldnaxejd",
        machine: "system16b",
        input: "goldnaxe",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "passshtd",
        machine: "system16b",
        input: "passsht",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "passshtad",
        machine: "system16b",
        input: "passshtj",
        init: "init_passshtj_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "passshtjd",
        machine: "system16b",
        input: "passshtj",
        init: "init_passshtj_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "wb34d",
        machine: "system16b",
        input: "wb3",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "wb33d",
        machine: "system16b",
        input: "wb3",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "wb32d",
        machine: "system16b",
        input: "wb3",
        init: "init_generic_5358",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "wrestwar2d",
        machine: "system16b",
        input: "wrestwar",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "wrestwar1d",
        machine: "system16b",
        input: "wrestwar",
        init: "init_generic_5704",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "sdibl2",
        machine: "system16b_split",
        input: "sdi",
        init: "init_sdi_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "sdibl3",
        machine: "system16b_split",
        input: "sdi",
        init: "init_sdi_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "sdibl4",
        machine: "system16b_split",
        input: "sdi",
        init: "init_sdi_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "sdibl5",
        machine: "system16b_split",
        input: "sdi",
        init: "init_sdi_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "sdibl6",
        machine: "system16b_split",
        input: "sdi",
        init: "init_sdi_5358_small",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "fpointbl",
        machine: "fpointbl",
        input: "fpointbl",
        init: "init_generic_bootleg",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "fpointbj",
        machine: "fpointbl",
        input: "fpointbl",
        init: "init_generic_bootleg",
        source_driver: "segas16b",
    },
    SegaGameMeta {
        shortname: "passshtb",
        machine: "passshtb",
        input: "passsht",
        init: "init_passsht",
        source_driver: "system16",
    },
    SegaGameMeta {
        shortname: "wb3bbl",
        machine: "wb3bb",
        input: "wb3b",
        init: "init_wb3bbl",
        source_driver: "system16",
    },
    SegaGameMeta {
        shortname: "dduxbl",
        machine: "dduxbl",
        input: "ddux",
        init: "init_dduxbl",
        source_driver: "system16",
    },
    SegaGameMeta {
        shortname: "altbeastbl",
        machine: "altbeastbl",
        input: "tetris",
        init: "init_altbeastbl",
        source_driver: "system16",
    },
    SegaGameMeta {
        shortname: "mutantwarr",
        machine: "altbeastbl",
        input: "tetris",
        init: "init_altbeastbl",
        source_driver: "system16",
    },
    SegaGameMeta {
        shortname: "eswatbl",
        machine: "eswatbl",
        input: "eswat",
        init: "init_eswatbl",
        source_driver: "system16",
    },
    SegaGameMeta {
        shortname: "tetrisbl",
        machine: "tetrisbl",
        input: "tetris",
        init: "init_dduxbl",
        source_driver: "system16",
    },
    SegaGameMeta {
        shortname: "shdancbl",
        machine: "shdancbl",
        input: "shdancbl",
        init: "init_shdancbl",
        source_driver: "system16",
    },
    SegaGameMeta {
        shortname: "tetrbx",
        machine: "isgsm",
        input: "tetrbx",
        init: "init_tetrbx",
        source_driver: "segas16b_isgsm",
    },
    SegaGameMeta {
        shortname: "shinfz",
        machine: "isgsm",
        input: "shinfz",
        init: "init_shinfz",
        source_driver: "segas16b_isgsm",
    },
    SegaGameMeta {
        shortname: "astorm",
        machine: "system18_fd1094",
        input: "astorm2p",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "astorm3",
        machine: "system18_fd1094",
        input: "astorm",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "astormu",
        machine: "system18_fd1094",
        input: "astorm",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "astormj",
        machine: "system18_fd1094",
        input: "astorm2p",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "bloxeed",
        machine: "system18_fd1094",
        input: "bloxeed",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "bloxeeda",
        machine: "system18_fd1094",
        input: "bloxeed",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "cltchitr",
        machine: "system18_fd1094",
        input: "cltchitr",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "cltchitrj",
        machine: "system18_fd1094",
        input: "cltchitr",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "desertbr",
        machine: "system18_fd1094",
        input: "desertbr",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "desertbrj",
        machine: "system18_fd1094",
        input: "desertbr",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "ddcrew",
        machine: "system18_fd1094",
        input: "ddcrew3p",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "ddcrewu",
        machine: "ddcrew4p_fd1094",
        input: "ddcrew4p",
        init: "init_ddcrew4p",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "ddcrew2",
        machine: "system18_fd1094",
        input: "ddcrew2p",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "ddcrew1",
        machine: "ddcrew4p_fd1094",
        input: "ddcrew4p",
        init: "init_ddcrew4p",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "ddcrewj",
        machine: "ddcrew4p_fd1094",
        input: "ddcrew4p",
        init: "init_ddcrew4p",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "ddcrewj2",
        machine: "system18_fd1094",
        input: "ddcrew2p",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "hamaway",
        machine: "system18",
        input: "hamaway",
        init: "init_hamaway",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "lghost",
        machine: "lghost_fd1094",
        input: "lghost",
        init: "init_lghost",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "lghostu",
        machine: "lghost_fd1094",
        input: "lghost",
        init: "init_lghost",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "lghostj",
        machine: "lghost_fd1094",
        input: "lghost",
        init: "init_lghost",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "mwalk",
        machine: "system18_fd1094_i8751",
        input: "mwalk",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "mwalku",
        machine: "system18_fd1094_i8751",
        input: "mwalka",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "mwalkj",
        machine: "system18_fd1094_i8751",
        input: "mwalk",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "shdancer",
        machine: "system18",
        input: "shdancer",
        init: "init_generic_shad",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "shdancerj",
        machine: "system18",
        input: "shdancer",
        init: "init_generic_shad",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "shdancer1",
        machine: "system18",
        input: "shdancer",
        init: "init_generic_shad",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "wwallyj",
        machine: "wwally_fd1094",
        input: "wwally",
        init: "init_wwally",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "wwallyja",
        machine: "wwally_fd1094",
        input: "wwally",
        init: "init_wwally",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "wwallyja3p",
        machine: "wwally_fd1094",
        input: "wwally3p",
        init: "init_wwally",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "astorm3d",
        machine: "system18",
        input: "astorm",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "astormud",
        machine: "system18",
        input: "astorm",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "astormjd",
        machine: "system18",
        input: "astorm2p",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "bloxeedd",
        machine: "system18",
        input: "bloxeed",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "cltchitrd",
        machine: "system18",
        input: "cltchitr",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "cltchitrjd",
        machine: "system18",
        input: "cltchitr",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "desertbrd",
        machine: "system18",
        input: "desertbr",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "desertbrjd",
        machine: "system18",
        input: "desertbr",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "ddcrewd",
        machine: "system18",
        input: "ddcrew3p",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "ddcrewud",
        machine: "ddcrew4p",
        input: "ddcrew4p",
        init: "init_ddcrew4p",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "ddcrew2d",
        machine: "system18",
        input: "ddcrew2p",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "ddcrew1d",
        machine: "ddcrew4p",
        input: "ddcrew4p",
        init: "init_ddcrew4p",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "ddcrewjd",
        machine: "ddcrew4p",
        input: "ddcrew4p",
        init: "init_ddcrew4p",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "ddcrewj2d",
        machine: "system18",
        input: "ddcrew2p",
        init: "init_generic_5987",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "lghostd",
        machine: "lghost",
        input: "lghost",
        init: "init_lghost",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "lghostud",
        machine: "lghost",
        input: "lghost",
        init: "init_lghost",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "mwalkd",
        machine: "system18_i8751",
        input: "mwalk",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "mwalkud",
        machine: "system18_i8751",
        input: "mwalka",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "mwalkjd",
        machine: "system18_i8751",
        input: "mwalk",
        init: "init_generic_5874",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "wwallyjd",
        machine: "wwally",
        input: "wwally",
        init: "init_wwally",
        source_driver: "segas18",
    },
    SegaGameMeta {
        shortname: "wwallyjad",
        machine: "wwally",
        input: "wwally",
        init: "init_wwally",
        source_driver: "segas18",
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
