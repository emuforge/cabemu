//! Static ROM set manifests for Fast Freddie, Fly-Boy, Jump Coaster, Boggy '84, Red Robin, and Imago (from audited MAME BSD-3-Clause `galaxian/fastfred.cpp`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::meta::{GameMeta, RomPatchOp};

static FLYBOY_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "flyboy01.cpu",
        size: 0x1000,
        crc32: 0xB05AA900,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "flyboy02.cpu",
        size: 0x1000,
        crc32: 0x474867F5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom3.cpu",
        size: 0x1000,
        crc32: 0xD2F8F085,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom4.cpu",
        size: 0x1000,
        crc32: 0x19E5E15C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "flyboy05.cpu",
        size: 0x1000,
        crc32: 0x207551F7,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom6.cpu",
        size: 0x1000,
        crc32: 0xF5464C72,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom7.cpu",
        size: 0x1000,
        crc32: 0x50A1BAFF,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom8.cpu",
        size: 0x1000,
        crc32: 0xFE2AE95D,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];

static FLYBOY_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom9.cpu",
        size: 0x1000,
        crc32: 0x5D05D1A0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom10.cpu",
        size: 0x1000,
        crc32: 0x7A28005B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FLYBOY_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom14.rom",
        size: 0x1000,
        crc32: 0xAEB07260,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom17.rom",
        size: 0x1000,
        crc32: 0xA834325B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom15.rom",
        size: 0x1000,
        crc32: 0xC10C7CE2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom18.rom",
        size: 0x1000,
        crc32: 0x2F196C80,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom16.rom",
        size: 0x1000,
        crc32: 0x719246B1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom19.rom",
        size: 0x1000,
        crc32: 0x00C1C5D2,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static FLYBOY_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom11.rom",
        size: 0x1000,
        crc32: 0xEE7EC342,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom12.rom",
        size: 0x1000,
        crc32: 0x84D03124,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom13.rom",
        size: 0x1000,
        crc32: 0xFCB33FF4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static FLYBOY_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "red.9h", size: 0x100, crc32: 0xB801E294, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "green.8h",
        size: 0x100,
        crc32: 0x7DA063D0,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "blue.7h",
        size: 0x100,
        crc32: 0x85C05C18,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];

static FLYBOY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FLYBOY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FLYBOY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: FLYBOY_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: FLYBOY_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: FLYBOY_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `flyboy`.
pub static FLYBOY_DESC: RomSetDesc = RomSetDesc {
    shortname: "flyboy",
    parent: None,
    bios: None,
    description: "Fly-Boy",
    year: "1982",
    manufacturer: "Kaneko",
    driver_id: "fastfred",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FLYBOY_REGIONS,
};

static FLYBOYB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom1.cpu",
        size: 0x1000,
        crc32: 0xE9E1F527,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom2.cpu",
        size: 0x1000,
        crc32: 0x07FBE78C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom3.cpu",
        size: 0x1000,
        crc32: 0xD2F8F085,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom4.cpu",
        size: 0x1000,
        crc32: 0x19E5E15C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom5.cpu",
        size: 0x1000,
        crc32: 0xD56872EA,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom6.cpu",
        size: 0x1000,
        crc32: 0xF5464C72,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom7.cpu",
        size: 0x1000,
        crc32: 0x50A1BAFF,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom8.cpu",
        size: 0x1000,
        crc32: 0xFE2AE95D,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];

static FLYBOYB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom9.cpu",
        size: 0x1000,
        crc32: 0x5D05D1A0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom10.cpu",
        size: 0x1000,
        crc32: 0x7A28005B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FLYBOYB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom14.rom",
        size: 0x1000,
        crc32: 0xAEB07260,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom17.rom",
        size: 0x1000,
        crc32: 0xA834325B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom15.rom",
        size: 0x1000,
        crc32: 0xC10C7CE2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom18.rom",
        size: 0x1000,
        crc32: 0x2F196C80,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom16.rom",
        size: 0x1000,
        crc32: 0x719246B1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom19.rom",
        size: 0x1000,
        crc32: 0x00C1C5D2,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static FLYBOYB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rom11.rom",
        size: 0x1000,
        crc32: 0xEE7EC342,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom12.rom",
        size: 0x1000,
        crc32: 0x84D03124,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom13.rom",
        size: 0x1000,
        crc32: 0xFCB33FF4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static FLYBOYB_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "red.9h", size: 0x100, crc32: 0xB801E294, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "green.8h",
        size: 0x100,
        crc32: 0x7DA063D0,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "blue.7h",
        size: 0x100,
        crc32: 0x85C05C18,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];

static FLYBOYB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FLYBOYB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FLYBOYB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: FLYBOYB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: FLYBOYB_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: FLYBOYB_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `flyboyb`.
pub static FLYBOYB_DESC: RomSetDesc = RomSetDesc {
    shortname: "flyboyb",
    parent: Some("flyboy"),
    bios: None,
    description: "Fly-Boy (bootleg)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "fastfred",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FLYBOYB_REGIONS,
};

static FASTFRED_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ffr.01",
        size: 0x1000,
        crc32: 0x15032C13,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.02",
        size: 0x1000,
        crc32: 0xF9642744,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.03",
        size: 0x1000,
        crc32: 0xF0919727,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.04",
        size: 0x1000,
        crc32: 0xC778751E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.05",
        size: 0x1000,
        crc32: 0xCD6E160A,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.06",
        size: 0x1000,
        crc32: 0x67F7F9B3,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.07",
        size: 0x1000,
        crc32: 0x2935C76A,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.08",
        size: 0x1000,
        crc32: 0x0FB79E7B,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];

static FASTFRED_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ffr.09",
        size: 0x1000,
        crc32: 0xA1EC8D7E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.10",
        size: 0x1000,
        crc32: 0x460CA837,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FASTFRED_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ffr.14",
        size: 0x1000,
        crc32: 0xE8A00E81,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.17",
        size: 0x1000,
        crc32: 0x701E0F01,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.15",
        size: 0x1000,
        crc32: 0xB49B053F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.18",
        size: 0x1000,
        crc32: 0x4B208C8B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.16",
        size: 0x1000,
        crc32: 0x8C686BC2,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.19",
        size: 0x1000,
        crc32: 0x75B613F6,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static FASTFRED_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ffr.11",
        size: 0x1000,
        crc32: 0x0E1316D4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.12",
        size: 0x1000,
        crc32: 0x94C06686,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ffr.13",
        size: 0x1000,
        crc32: 0x3FCFAA8E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static FASTFRED_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "red.9h", size: 0x100, crc32: 0xB801E294, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "green.8h",
        size: 0x100,
        crc32: 0x7DA063D0,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "blue.7h",
        size: 0x100,
        crc32: 0x85C05C18,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];

static FASTFRED_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FASTFRED_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FASTFRED_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: FASTFRED_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: FASTFRED_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: FASTFRED_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `fastfred`.
pub static FASTFRED_DESC: RomSetDesc = RomSetDesc {
    shortname: "fastfred",
    parent: Some("flyboy"),
    bios: None,
    description: "Fast Freddie",
    year: "1982",
    manufacturer: "Kaneko (Atari license)",
    driver_id: "fastfred",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FASTFRED_REGIONS,
};

static JUMPCOAS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.d1", size: 0x2000, crc32: 0x418B4B3D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.d2",
        size: 0x2000,
        crc32: 0x4BBA794B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.d3",
        size: 0x2000,
        crc32: 0x6383C0B0,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.d5",
        size: 0x2000,
        crc32: 0x340F4C3C,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static JUMPCOAS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5.h10", size: 0x1000, crc32: 0x2DCE6B07, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6.h11",
        size: 0x1000,
        crc32: 0x0D24AA1B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.h12",
        size: 0x1000,
        crc32: 0x14C21E67,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static JUMPCOAS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tbp24s10n_r.e10",
        size: 0x100,
        crc32: 0x13714880,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tbp24s10n_g.e11",
        size: 0x100,
        crc32: 0x05354848,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tbp24s10n_b.e12",
        size: 0x100,
        crc32: 0xF4662DB7,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];

static JUMPCOAS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JUMPCOAS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: JUMPCOAS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: JUMPCOAS_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `jumpcoas`.
pub static JUMPCOAS_DESC: RomSetDesc = RomSetDesc {
    shortname: "jumpcoas",
    parent: None,
    bios: None,
    description: "Jump Coaster (World)",
    year: "1983",
    manufacturer: "Kaneko Elc. Co.",
    driver_id: "fastfred",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JUMPCOAS_REGIONS,
};

static JUMPCOASA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.d1", size: 0x2000, crc32: 0x0778C953, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.d2",
        size: 0x2000,
        crc32: 0x57F59CE1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.d3",
        size: 0x2000,
        crc32: 0xD9FC93BE,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.d5",
        size: 0x2000,
        crc32: 0xDC108FC1,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static JUMPCOASA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5.h10", size: 0x1000, crc32: 0x2DCE6B07, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6.h11",
        size: 0x1000,
        crc32: 0x0D24AA1B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.h12",
        size: 0x1000,
        crc32: 0x14C21E67,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static JUMPCOASA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tbp24s10n_r.e10",
        size: 0x100,
        crc32: 0x13714880,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tbp24s10n_g.e11",
        size: 0x100,
        crc32: 0x05354848,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tbp24s10n_b.e12",
        size: 0x100,
        crc32: 0xF4662DB7,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];

static JUMPCOASA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JUMPCOASA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: JUMPCOASA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: JUMPCOASA_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `jumpcoasa`.
pub static JUMPCOASA_DESC: RomSetDesc = RomSetDesc {
    shortname: "jumpcoasa",
    parent: Some("jumpcoas"),
    bios: None,
    description: "Jump Coaster",
    year: "1983",
    manufacturer: "Kaneko",
    driver_id: "fastfred",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JUMPCOASA_REGIONS,
};

static JUMPCOAST_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.d1", size: 0x2000, crc32: 0x8AC220C5, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.d2",
        size: 0x2000,
        crc32: 0x57F59CE1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.d3",
        size: 0x2000,
        crc32: 0x17E4DEBA,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.d5",
        size: 0x2000,
        crc32: 0xDC108FC1,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static JUMPCOAST_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5.h10", size: 0x1000, crc32: 0x2DCE6B07, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6.h11",
        size: 0x1000,
        crc32: 0x0D24AA1B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.h12",
        size: 0x1000,
        crc32: 0x14C21E67,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static JUMPCOAST_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tbp24s10n_r.e10",
        size: 0x100,
        crc32: 0x13714880,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tbp24s10n_g.e11",
        size: 0x100,
        crc32: 0x05354848,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tbp24s10n_b.e12",
        size: 0x100,
        crc32: 0xF4662DB7,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];

static JUMPCOAST_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JUMPCOAST_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: JUMPCOAST_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: JUMPCOAST_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `jumpcoast`.
pub static JUMPCOAST_DESC: RomSetDesc = RomSetDesc {
    shortname: "jumpcoast",
    parent: Some("jumpcoas"),
    bios: None,
    description: "Jump Coaster (Taito)",
    year: "1983",
    manufacturer: "Kaneko (Taito license)",
    driver_id: "fastfred",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JUMPCOAST_REGIONS,
};

static BOGGY84_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p1.d1", size: 0x2000, crc32: 0x722CC0EC, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p2.d2",
        size: 0x2000,
        crc32: 0x6C096798,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p3.d3",
        size: 0x2000,
        crc32: 0x9DA59104,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p4.d4",
        size: 0x2000,
        crc32: 0x73EF6807,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static BOGGY84_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g1.h10",
        size: 0x1000,
        crc32: 0xF4238C68,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g2.h11",
        size: 0x1000,
        crc32: 0xCE285BD2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g3.h12",
        size: 0x1000,
        crc32: 0x02F5F4FA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static BOGGY84_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "r.e10", size: 0x100, crc32: 0xF3862912, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "g.e11",
        size: 0x100,
        crc32: 0x80B87220,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b.e12",
        size: 0x100,
        crc32: 0x52B7F445,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];

static BOGGY84_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BOGGY84_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: BOGGY84_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: BOGGY84_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `boggy84`.
pub static BOGGY84_DESC: RomSetDesc = RomSetDesc {
    shortname: "boggy84",
    parent: None,
    bios: None,
    description: "Boggy '84",
    year: "1983",
    manufacturer: "Kaneko",
    driver_id: "fastfred",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BOGGY84_REGIONS,
};

static BOGGY84B_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cpurom1.bin",
        size: 0x2000,
        crc32: 0x665266C0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpurom2.bin",
        size: 0x2000,
        crc32: 0x6C096798,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpurom3.bin",
        size: 0x2000,
        crc32: 0x9DA59104,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cpurom4.bin",
        size: 0x2000,
        crc32: 0x73EF6807,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
];

static BOGGY84B_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gfx1.bin",
        size: 0x1000,
        crc32: 0xF4238C68,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx2.bin",
        size: 0x1000,
        crc32: 0xCE285BD2,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gfx3.bin",
        size: 0x1000,
        crc32: 0x02F5F4FA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static BOGGY84B_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "r12e", size: 0x100, crc32: 0xF3862912, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "g12e", size: 0x100, crc32: 0x80B87220, offset: 0x100, flags: RomFlags::NONE },
    RomEntry { name: "b12e", size: 0x100, crc32: 0x52B7F445, offset: 0x200, flags: RomFlags::NONE },
];

static BOGGY84B_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BOGGY84B_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: BOGGY84B_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: BOGGY84B_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `boggy84b`.
pub static BOGGY84B_DESC: RomSetDesc = RomSetDesc {
    shortname: "boggy84b",
    parent: Some("boggy84"),
    bios: None,
    description: "Boggy '84 (bootleg, set 1)",
    year: "1983",
    manufacturer: "bootleg (Eddie's Games)",
    driver_id: "fastfred",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BOGGY84B_REGIONS,
};

static BOGGY84B2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "boggy84-1.bin",
        size: 0x1000,
        crc32: 0x97235E3A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boggy84-2.bin",
        size: 0x1000,
        crc32: 0x282F8830,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boggy84-3.bin",
        size: 0x1000,
        crc32: 0xB49C835A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boggy84-4.bin",
        size: 0x1000,
        crc32: 0x1F98CE07,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boggy84-5.bin",
        size: 0x1000,
        crc32: 0x7B3FD5FB,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boggy84-6.bin",
        size: 0x1000,
        crc32: 0xA4083CC2,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boggy84-7.bin",
        size: 0x1000,
        crc32: 0x9DA29EB9,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boggy84-8.bin",
        size: 0x1000,
        crc32: 0x00000000,
        offset: 0x7000,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
];

static BOGGY84B2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "boggy84-11.7a",
        size: 0x1000,
        crc32: 0xF4238C68,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boggy84-10.9a",
        size: 0x1000,
        crc32: 0x1979D9A6,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boggy84-9.bin",
        size: 0x800,
        crc32: 0xDE3D8F06,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static BOGGY84B2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6331.10f",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BOGGY84B2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BOGGY84B2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: BOGGY84B2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BOGGY84B2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `boggy84b2`.
pub static BOGGY84B2_DESC: RomSetDesc = RomSetDesc {
    shortname: "boggy84b2",
    parent: Some("boggy84"),
    bios: None,
    description: "Boggy '84 (bootleg, set 2)",
    year: "1983",
    manufacturer: "bootleg",
    driver_id: "fastfred",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BOGGY84B2_REGIONS,
};

static REDROBIN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "redro01f.16d",
        size: 0x1000,
        crc32: 0x0788CE10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob02.17d",
        size: 0x1000,
        crc32: 0xBF9B95B4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob03.14b",
        size: 0x1000,
        crc32: 0x9386E40B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob04.16b",
        size: 0x1000,
        crc32: 0x5CAFFFC4,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob05.17b",
        size: 0x1000,
        crc32: 0xA224D41E,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob06.14a",
        size: 0x1000,
        crc32: 0x822E0BD7,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob07.15a",
        size: 0x1000,
        crc32: 0x0DEACF17,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob08.17a",
        size: 0x1000,
        crc32: 0x095CF908,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob20.15e",
        size: 0x4000,
        crc32: 0x5CCE22B7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static REDROBIN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "redrob09.1f",
        size: 0x1000,
        crc32: 0x21AF2D03,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redro10f.1e",
        size: 0x1000,
        crc32: 0xBF0E772F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static REDROBIN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "redrob14.17l",
        size: 0x1000,
        crc32: 0xF6C571E0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob17.17j",
        size: 0x1000,
        crc32: 0x86DCDF21,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob15.15k",
        size: 0x1000,
        crc32: 0x05F7DF48,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob18.16j",
        size: 0x1000,
        crc32: 0x7AEB2BB9,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob16.14l",
        size: 0x1000,
        crc32: 0x21349D09,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob19.14j",
        size: 0x1000,
        crc32: 0x7184D999,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static REDROBIN_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "redrob11.17m",
        size: 0x1000,
        crc32: 0x559F7894,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob12.15m",
        size: 0x1000,
        crc32: 0xA763B11D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "redrob13.14m",
        size: 0x1000,
        crc32: 0xD667F45B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static REDROBIN_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "red.9h", size: 0x100, crc32: 0xB801E294, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "green.8h",
        size: 0x100,
        crc32: 0x7DA063D0,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "blue.7h",
        size: 0x100,
        crc32: 0x85C05C18,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];

static REDROBIN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: REDROBIN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: REDROBIN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: REDROBIN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: REDROBIN_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: REDROBIN_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `redrobin`.
pub static REDROBIN_DESC: RomSetDesc = RomSetDesc {
    shortname: "redrobin",
    parent: None,
    bios: None,
    description: "Red Robin",
    year: "1986",
    manufacturer: "Elettronolo",
    driver_id: "fastfred",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REDROBIN_REGIONS,
};

static IMAGO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "imago12.83",
        size: 0x2000,
        crc32: 0x8DFF98C0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x2000,
        crc32: 0xAE684602,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static IMAGO_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "imago08.60",
    size: 0x1000,
    crc32: 0x4F77C2C9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static IMAGO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x1000, crc32: 0xF80A0B69, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "imago02.40",
        size: 0x1000,
        crc32: 0x71354480,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x1000,
        crc32: 0x722FD625,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static IMAGO_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "imago04.51",
        size: 0x1000,
        crc32: 0xED987B3E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago05.52",
        size: 0x1000,
        crc32: 0x77EE68CE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago07.56",
        size: 0x1000,
        crc32: 0x48B35190,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago06.55",
        size: 0x1000,
        crc32: 0x136990FC,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago09.64",
        size: 0x1000,
        crc32: 0x9EFB806D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago10.65",
        size: 0x1000,
        crc32: 0x801A18D3,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static IMAGO_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "imago14.170",
        size: 0x1000,
        crc32: 0xEDED37F6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "", size: 0x2000, crc32: 0x00000000, offset: 0x1000, flags: RomFlags::FILL },
];

static IMAGO_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "imago15.191",
    size: 0x1000,
    crc32: 0x85FCC195,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static IMAGO_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "imago.96",
        size: 0x100,
        crc32: 0x5BA81EDC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago.95",
        size: 0x100,
        crc32: 0xE2B7AA09,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago.97",
        size: 0x100,
        crc32: 0xE28A7F00,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];

static IMAGO_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "imago11.82",
    size: 0x2000,
    crc32: 0x3CCE69B4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static IMAGO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: IMAGO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: IMAGO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: IMAGO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: IMAGO_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: IMAGO_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx4",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: IMAGO_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: IMAGO_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: IMAGO_REG_7_ENTRIES,
    },
];

static IMAGO_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x1000,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x1000,
    },
];

/// ROM set descriptor for `imago`.
pub static IMAGO_DESC: RomSetDesc = RomSetDesc {
    shortname: "imago",
    parent: None,
    bios: None,
    description: "Imago (cocktail set)",
    year: "1984",
    manufacturer: "Acom",
    driver_id: "fastfred",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: IMAGO_REGIONS,
};

static IMAGOA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "imago12.83",
        size: 0x2000,
        crc32: 0x8DFF98C0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago13.84",
        size: 0x2000,
        crc32: 0xF0F14B4D,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static IMAGOA_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "imago08.60",
    size: 0x1000,
    crc32: 0x4F77C2C9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static IMAGOA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "imago01.39",
        size: 0x1000,
        crc32: 0xF09FE0D4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago02.40",
        size: 0x1000,
        crc32: 0x71354480,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago03.41",
        size: 0x1000,
        crc32: 0x7ABA3D98,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static IMAGOA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "imago04.51",
        size: 0x1000,
        crc32: 0xED987B3E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago05.52",
        size: 0x1000,
        crc32: 0x77EE68CE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago07.56",
        size: 0x1000,
        crc32: 0x48B35190,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago06.55",
        size: 0x1000,
        crc32: 0x136990FC,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago09.64",
        size: 0x1000,
        crc32: 0x9EFB806D,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago10.65",
        size: 0x1000,
        crc32: 0x801A18D3,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static IMAGOA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "imago14.170",
        size: 0x1000,
        crc32: 0xEDED37F6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "", size: 0x2000, crc32: 0x00000000, offset: 0x1000, flags: RomFlags::FILL },
];

static IMAGOA_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "imago15.191",
    size: 0x1000,
    crc32: 0x85FCC195,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static IMAGOA_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "imago.96",
        size: 0x100,
        crc32: 0x5BA81EDC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago.95",
        size: 0x100,
        crc32: 0xE2B7AA09,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "imago.97",
        size: 0x100,
        crc32: 0xE28A7F00,
        offset: 0x200,
        flags: RomFlags::NONE,
    },
];

static IMAGOA_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "imago11.82",
    size: 0x2000,
    crc32: 0x3CCE69B4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static IMAGOA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: IMAGOA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: IMAGOA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: IMAGOA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: IMAGOA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: IMAGOA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx4",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: IMAGOA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: IMAGOA_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: IMAGOA_REG_7_ENTRIES,
    },
];

static IMAGOA_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x1000,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x1000,
        dst_region: "maincpu",
        dst_offset: 0x2000,
        len: 0x1000,
    },
];

/// ROM set descriptor for `imagoa`.
pub static IMAGOA_DESC: RomSetDesc = RomSetDesc {
    shortname: "imagoa",
    parent: Some("imago"),
    bios: None,
    description: "Imago (no cocktail set)",
    year: "1983",
    manufacturer: "Acom",
    driver_id: "fastfred",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: IMAGOA_REGIONS,
};

/// All static ROM set descriptors in this module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &FLYBOY_DESC,
    &FLYBOYB_DESC,
    &FASTFRED_DESC,
    &JUMPCOAS_DESC,
    &JUMPCOASA_DESC,
    &JUMPCOAST_DESC,
    &BOGGY84_DESC,
    &BOGGY84B_DESC,
    &BOGGY84B2_DESC,
    &REDROBIN_DESC,
    &IMAGO_DESC,
    &IMAGOA_DESC,
];

/// Per-set MAME hardware configuration and post-load ROM patch table.
pub static GAME_META: &[GameMeta] = &[
    GameMeta {
        shortname: "flyboy",
        machine: "fastfred",
        input: "flyboy",
        init: "init_flyboy",
        patches: &[],
    },
    GameMeta {
        shortname: "flyboyb",
        machine: "fastfred",
        input: "flyboy",
        init: "init_flyboyb",
        patches: &[],
    },
    GameMeta {
        shortname: "fastfred",
        machine: "fastfred",
        input: "fastfred",
        init: "init_fastfred",
        patches: &[],
    },
    GameMeta {
        shortname: "jumpcoas",
        machine: "jumpcoas",
        input: "jumpcoas",
        init: "init_jumpcoas",
        patches: &[],
    },
    GameMeta {
        shortname: "jumpcoasa",
        machine: "jumpcoas",
        input: "jumpcoas",
        init: "init_jumpcoas",
        patches: &[],
    },
    GameMeta {
        shortname: "jumpcoast",
        machine: "jumpcoas",
        input: "jumpcoas",
        init: "init_jumpcoas",
        patches: &[],
    },
    GameMeta {
        shortname: "boggy84",
        machine: "jumpcoas",
        input: "boggy84",
        init: "init_boggy84",
        patches: &[],
    },
    GameMeta {
        shortname: "boggy84b",
        machine: "jumpcoas",
        input: "boggy84",
        init: "init_boggy84b",
        patches: &[],
    },
    GameMeta {
        shortname: "boggy84b2",
        machine: "jumpcoas",
        input: "boggy84",
        init: "init_boggy84",
        patches: &[],
    },
    GameMeta {
        shortname: "redrobin",
        machine: "fastfred",
        input: "redrobin",
        init: "init_flyboyb",
        patches: &[],
    },
    GameMeta {
        shortname: "imago",
        machine: "imago",
        input: "imago",
        init: "init_imago",
        patches: IMAGO_PATCHES,
    },
    GameMeta {
        shortname: "imagoa",
        machine: "imago",
        input: "imagoa",
        init: "init_imago",
        patches: IMAGOA_PATCHES,
    },
];

/// Looks up hardware metadata for a shortname.
#[must_use]
pub fn find_meta(shortname: &str) -> Option<&'static GameMeta> {
    GAME_META.iter().find(|m| m.shortname.eq_ignore_ascii_case(shortname))
}
