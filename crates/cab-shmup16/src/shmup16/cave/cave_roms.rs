//! Static ROM manifests for Cave 1st-Gen 68000 and Atlus 68000 sibling boards
//! (63 ROM sets: 21 parents + 42 clones).
//!
//! Derived from audited MAME `mame0289` (`src/mame/atlus/cave.cpp`,
//! `src/mame/atlus/ohmygod.cpp`, and `src/mame/atlus/patapata.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Hardware sub-board variant for Cave 1st-Gen 68000 boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CaveMachine {
    /// DonPachi (dual OKI6295 + NMK112, 3 tilemap layers, alt no-zoom sprites).
    DonPachi,
    /// DoDonPachi (YMZ280B, 3 tilemap layers, alt no-zoom sprites, 256-color granular).
    DoDonPachi,
    /// Dangun Feveron / Fever SOS (YMZ280B, 2 tilemap layers, zoomed sprites).
    DFeveron,
    /// ESP Ra.De. (YMZ280B, 3 8bpp tilemap layers, 8bpp zoomed sprites).
    Esprade,
    /// Guwange (YMZ280B, 3 8bpp tilemap layers, 8bpp zoomed sprites, alternate I/O map).
    Guwange,
    /// Puzzle Uo Poko (YMZ280B, 1 8bpp tilemap layer, zoomed sprites).
    UoPoko,
    /// Gaia Crusaders (16 MHz YMZ280B, 3 8bpp tilemap layers, DIPs, no EEPROM).
    Gaia,
    /// Thunder Heroes (Gaia Crusaders PCB with alternate DIP layout).
    Theroes,
    /// Hotdog Storm (Z80 + YM2203 + OKI6295, 384x240, 3 tilemap layers).
    HotdogSt,
    /// Mazinger Z (Z80 + YM2203 + OKI6295, 384x240, 2 tilemap layers, encrypted sprites).
    Mazinger,
    /// Metamoqester / Oni (Z80 + YM2151 + 2x OKI6295, 384x240, 3 tilemap layers).
    Metmqstr,
    /// Power Instinct 2 / Gogetsuji Legends (Z80 + YM2203 + 2x OKI6295 + NMK112, 4 layers).
    PwrInst2,
    /// Power Instinct 2 set 2 (with dash ROM patch matching MAME `init_pwrinst2a`).
    PwrInst2a,
    /// Sailor Moon (Z80 + YM2151 + 2x OKI6295, 3 layers with 6bpp banked layer 2, encrypted sprites).
    SailorMn,
    /// Air Gallet (Z80 + YM2151 + 2x OKI6295, 3 layers with 6bpp layer 2).
    Agallet,
    /// Koro Koro Quest (YMZ280B, 1 layer, medal/hopper board).
    KoroKoro,
    /// Crusher Makochan (Koro Koro variant with alternate RAM/videoreg map).
    CrusherM,
    /// Tobikose! Jumpman (14 MHz Namco EMG4 Cave board, 1 layer, OKI6295).
    TJumpMan,
}

/// Returns the [`CaveMachine`] hardware variant for a Cave 1st-Gen ROM set shortname.
#[must_use]
pub fn cave_machine_for(shortname: &str) -> CaveMachine {
    match shortname {
        "pwrinst2" => CaveMachine::PwrInst2,
        "pwrinst2a" => CaveMachine::PwrInst2a,
        "pwrinst2j" => CaveMachine::PwrInst2,
        "mazinger" => CaveMachine::Mazinger,
        "mazingerj" => CaveMachine::Mazinger,
        "donpachi" => CaveMachine::DonPachi,
        "donpachij" => CaveMachine::DonPachi,
        "donpachijs" => CaveMachine::DonPachi,
        "donpachikr" => CaveMachine::DonPachi,
        "donpachihk" => CaveMachine::DonPachi,
        "metmqstr" => CaveMachine::Metmqstr,
        "nmaster" => CaveMachine::Metmqstr,
        "plegends" => CaveMachine::PwrInst2,
        "plegendsj" => CaveMachine::PwrInst2,
        "sailormn" => CaveMachine::SailorMn,
        "sailormnu" => CaveMachine::SailorMn,
        "sailormnk" => CaveMachine::SailorMn,
        "sailormnt" => CaveMachine::SailorMn,
        "sailormnh" => CaveMachine::SailorMn,
        "sailormnnj" => CaveMachine::SailorMn,
        "sailormnnu" => CaveMachine::SailorMn,
        "sailormnnk" => CaveMachine::SailorMn,
        "sailormnnt" => CaveMachine::SailorMn,
        "sailormnnh" => CaveMachine::SailorMn,
        "sailormnoj" => CaveMachine::SailorMn,
        "sailormnou" => CaveMachine::SailorMn,
        "sailormnok" => CaveMachine::SailorMn,
        "sailormnot" => CaveMachine::SailorMn,
        "sailormnoh" => CaveMachine::SailorMn,
        "agallet" => CaveMachine::Agallet,
        "agalletu" => CaveMachine::Agallet,
        "agalletj" => CaveMachine::Agallet,
        "agalletk" => CaveMachine::Agallet,
        "agallett" => CaveMachine::Agallet,
        "agalleth" => CaveMachine::Agallet,
        "agalleta" => CaveMachine::Agallet,
        "agalletau" => CaveMachine::Agallet,
        "agalletaj" => CaveMachine::Agallet,
        "agalletak" => CaveMachine::Agallet,
        "agalletat" => CaveMachine::Agallet,
        "agalletah" => CaveMachine::Agallet,
        "hotdogst" => CaveMachine::HotdogSt,
        "ddonpach" => CaveMachine::DoDonPachi,
        "ddonpachj" => CaveMachine::DoDonPachi,
        "ddonpacha" => CaveMachine::DoDonPachi,
        "dfeveron" => CaveMachine::DFeveron,
        "feversos" => CaveMachine::DFeveron,
        "esprade" => CaveMachine::Esprade,
        "espradej" => CaveMachine::Esprade,
        "espradejo" => CaveMachine::Esprade,
        "uopoko" => CaveMachine::UoPoko,
        "uopokoj" => CaveMachine::UoPoko,
        "guwange" => CaveMachine::Guwange,
        "guwanges" => CaveMachine::Guwange,
        "gaia" => CaveMachine::Gaia,
        "korokoro" => CaveMachine::KoroKoro,
        "crusherm" => CaveMachine::CrusherM,
        "tjumpman" => CaveMachine::TJumpMan,
        "theroes" => CaveMachine::Theroes,
        "theroesa" => CaveMachine::Theroes,
        _ => CaveMachine::DonPachi,
    }
}

static PWRINST2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u45a",
        size: 0x80000,
        crc32: 0xddfff811,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "g02.u44a",
        size: 0x80000,
        crc32: 0x5561f620,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "g02.u43a",
        size: 0x80000,
        crc32: 0xc4fd5d62,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "g02.u42a",
        size: 0x80000,
        crc32: 0x56279c1c,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];
static PWRINST2_REG_1_ENTRIES: &[RomEntry] = &[];
static PWRINST2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.u3a",
    size: 0x20000,
    crc32: 0xebea5e1e,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u61",
        size: 0x200000,
        crc32: 0x91e30398,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u62",
        size: 0x200000,
        crc32: 0xd9455dd7,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u63",
        size: 0x200000,
        crc32: 0x4d20560b,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u64",
        size: 0x200000,
        crc32: 0xb17b9b6e,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u65",
        size: 0x200000,
        crc32: 0x08541878,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u66",
        size: 0x200000,
        crc32: 0xbecf2a36,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u67",
        size: 0x200000,
        crc32: 0x52fe2b8b,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static PWRINST2_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.u78",
    size: 0x200000,
    crc32: 0x1eca63d2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.u81",
    size: 0x100000,
    crc32: 0x8a3ff685,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.u89",
    size: 0x100000,
    crc32: 0x373e1f73,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.82a",
    size: 0x80000,
    crc32: 0x4b3567d6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2_REG_8_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u53",
        size: 0x200000,
        crc32: 0xc4bdd9e0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u54",
        size: 0x200000,
        crc32: 0x1357d50e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static PWRINST2_REG_9_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u55",
        size: 0x200000,
        crc32: 0x2d102898,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u56",
        size: 0x200000,
        crc32: 0x9ff50dda,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static PWRINST2_REG_10_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "peel18cv8p-15.u7",
        size: 0x155,
        crc32: 0xe02b2d2b,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "peel18cv8p-15.u21",
        size: 0x155,
        crc32: 0x7ca78400,
        offset: 0x155,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "peel18cv8p-15.u25",
        size: 0x155,
        crc32: 0x61b414df,
        offset: 0x2aa,
        flags: RomFlags::NONE,
    },
];
static PWRINST2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PWRINST2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PWRINST2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: PWRINST2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0xe00000,
        fill_byte: 0x00,
        entries: PWRINST2_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PWRINST2_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PWRINST2_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PWRINST2_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "layer3",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PWRINST2_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: PWRINST2_REG_8_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: PWRINST2_REG_9_ENTRIES,
    },
    RomRegionDesc {
        name: "pal",
        total_size: 0x3ff,
        fill_byte: 0x00,
        entries: PWRINST2_REG_10_ENTRIES,
    },
];

static PWRINST2A_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u45",
        size: 0x80000,
        crc32: 0x7b33bc43,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "g02.u44",
        size: 0x80000,
        crc32: 0x8f6f6637,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "g02.u43",
        size: 0x80000,
        crc32: 0x178e3d24,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "g02.u42",
        size: 0x80000,
        crc32: 0xa0b4ee99,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];
static PWRINST2A_REG_1_ENTRIES: &[RomEntry] = &[];
static PWRINST2A_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.u3a",
    size: 0x20000,
    crc32: 0xebea5e1e,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2A_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u61",
        size: 0x200000,
        crc32: 0x91e30398,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u62",
        size: 0x200000,
        crc32: 0xd9455dd7,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u63",
        size: 0x200000,
        crc32: 0x4d20560b,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u64",
        size: 0x200000,
        crc32: 0xb17b9b6e,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u65",
        size: 0x200000,
        crc32: 0x08541878,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u66",
        size: 0x200000,
        crc32: 0xbecf2a36,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u67",
        size: 0x200000,
        crc32: 0x52fe2b8b,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static PWRINST2A_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.u78",
    size: 0x200000,
    crc32: 0x1eca63d2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2A_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.u81",
    size: 0x100000,
    crc32: 0x8a3ff685,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2A_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.u89",
    size: 0x100000,
    crc32: 0x373e1f73,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2A_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.82a",
    size: 0x80000,
    crc32: 0x4b3567d6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2A_REG_8_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u53",
        size: 0x200000,
        crc32: 0xc4bdd9e0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u54",
        size: 0x200000,
        crc32: 0x1357d50e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static PWRINST2A_REG_9_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u55",
        size: 0x200000,
        crc32: 0x2d102898,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u56",
        size: 0x200000,
        crc32: 0x9ff50dda,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static PWRINST2A_REG_10_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "peel18cv8p-15.u7",
        size: 0x155,
        crc32: 0xe02b2d2b,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "peel18cv8p-15.u21",
        size: 0x155,
        crc32: 0x7ca78400,
        offset: 0x155,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "peel18cv8p-15.u25",
        size: 0x155,
        crc32: 0x61b414df,
        offset: 0x2aa,
        flags: RomFlags::NONE,
    },
];
static PWRINST2A_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PWRINST2A_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PWRINST2A_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: PWRINST2A_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0xe00000,
        fill_byte: 0x00,
        entries: PWRINST2A_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PWRINST2A_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PWRINST2A_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PWRINST2A_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "layer3",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PWRINST2A_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: PWRINST2A_REG_8_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: PWRINST2A_REG_9_ENTRIES,
    },
    RomRegionDesc {
        name: "pal",
        total_size: 0x3ff,
        fill_byte: 0x00,
        entries: PWRINST2A_REG_10_ENTRIES,
    },
];

static PWRINST2J_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02j.u45",
        size: 0x80000,
        crc32: 0x42d0abd7,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "g02j.u44",
        size: 0x80000,
        crc32: 0x362b7af3,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "g02j.u43",
        size: 0x80000,
        crc32: 0xc94c596b,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "g02j.u42",
        size: 0x80000,
        crc32: 0x4f4c8270,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];
static PWRINST2J_REG_1_ENTRIES: &[RomEntry] = &[];
static PWRINST2J_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02j.u3a",
    size: 0x20000,
    crc32: 0xeead01f1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2J_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u61",
        size: 0x200000,
        crc32: 0x91e30398,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u62",
        size: 0x200000,
        crc32: 0xd9455dd7,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u63",
        size: 0x200000,
        crc32: 0x4d20560b,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u64",
        size: 0x200000,
        crc32: 0xb17b9b6e,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u65",
        size: 0x200000,
        crc32: 0x08541878,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u66",
        size: 0x200000,
        crc32: 0xbecf2a36,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u67",
        size: 0x200000,
        crc32: 0x52fe2b8b,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static PWRINST2J_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.u78",
    size: 0x200000,
    crc32: 0x1eca63d2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2J_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.u81",
    size: 0x100000,
    crc32: 0x8a3ff685,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2J_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02.u89",
    size: 0x100000,
    crc32: 0x373e1f73,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2J_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "g02j.82a",
    size: 0x80000,
    crc32: 0x3be86fe1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PWRINST2J_REG_8_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u53",
        size: 0x200000,
        crc32: 0xc4bdd9e0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u54",
        size: 0x200000,
        crc32: 0x1357d50e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static PWRINST2J_REG_9_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u55",
        size: 0x200000,
        crc32: 0x2d102898,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u56",
        size: 0x200000,
        crc32: 0x9ff50dda,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static PWRINST2J_REG_10_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "peel18cv8p-15.u7",
        size: 0x155,
        crc32: 0xe02b2d2b,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "peel18cv8p-15.u21",
        size: 0x155,
        crc32: 0x7ca78400,
        offset: 0x155,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "peel18cv8p-15.u25",
        size: 0x155,
        crc32: 0x61b414df,
        offset: 0x2aa,
        flags: RomFlags::NONE,
    },
];
static PWRINST2J_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PWRINST2J_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PWRINST2J_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: PWRINST2J_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0xe00000,
        fill_byte: 0x00,
        entries: PWRINST2J_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PWRINST2J_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PWRINST2J_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PWRINST2J_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "layer3",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PWRINST2J_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: PWRINST2J_REG_8_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: PWRINST2J_REG_9_ENTRIES,
    },
    RomRegionDesc {
        name: "pal",
        total_size: 0x3ff,
        fill_byte: 0x00,
        entries: PWRINST2J_REG_10_ENTRIES,
    },
];

static MAZINGER_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mzp-0.u24",
    size: 0x80000,
    crc32: 0x43a4279f,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static MAZINGER_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mzp-1.924",
    size: 0x80000,
    crc32: 0xdb40acba,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static MAZINGER_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mzs.u21",
    size: 0x20000,
    crc32: 0xc5b4f7ed,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MAZINGER_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp943a-2.u56",
        size: 0x200000,
        crc32: 0x97e13959,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp943a-3.u55",
        size: 0x80000,
        crc32: 0x9c4957dd,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static MAZINGER_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp943a-1.u60",
    size: 0x200000,
    crc32: 0x46327415,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MAZINGER_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp943a-0.u63",
    size: 0x200000,
    crc32: 0xc1fed98a,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MAZINGER_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp943a-4.u64",
    size: 0x80000,
    crc32: 0x3fc7f29a,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MAZINGER_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mazinger_world.nv",
    size: 0x80,
    crc32: 0x4f6225c6,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static MAZINGER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MAZINGER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MAZINGER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: MAZINGER_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0xff,
        entries: MAZINGER_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: MAZINGER_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: MAZINGER_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MAZINGER_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: MAZINGER_REG_7_ENTRIES,
    },
];

static MAZINGERJ_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mzp-0.u24",
    size: 0x80000,
    crc32: 0x43a4279f,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static MAZINGERJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mzp-1.924",
    size: 0x80000,
    crc32: 0xdb40acba,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static MAZINGERJ_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mzs.u21",
    size: 0x20000,
    crc32: 0xc5b4f7ed,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MAZINGERJ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp943a-2.u56",
        size: 0x200000,
        crc32: 0x97e13959,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp943a-3.u55",
        size: 0x80000,
        crc32: 0x9c4957dd,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static MAZINGERJ_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp943a-1.u60",
    size: 0x200000,
    crc32: 0x46327415,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MAZINGERJ_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp943a-0.u63",
    size: 0x200000,
    crc32: 0xc1fed98a,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MAZINGERJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp943a-4.u64",
    size: 0x80000,
    crc32: 0x3fc7f29a,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static MAZINGERJ_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mazinger_japan.nv",
    size: 0x80,
    crc32: 0xf84a2a45,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static MAZINGERJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MAZINGERJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MAZINGERJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: MAZINGERJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0xff,
        entries: MAZINGERJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: MAZINGERJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: MAZINGERJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MAZINGERJ_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: MAZINGERJ_REG_7_ENTRIES,
    },
];

static DONPACHI_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prgu.u29",
    size: 0x80000,
    crc32: 0x89c36802,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static DONPACHI_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atdp.u44",
        size: 0x200000,
        crc32: 0x7189e953,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "atdp.u45",
        size: 0x200000,
        crc32: 0x6984173f,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static DONPACHI_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u54",
    size: 0x100000,
    crc32: 0x6bda6b66,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHI_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u57",
    size: 0x100000,
    crc32: 0x0a0e72b9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHI_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "text.u58",
    size: 0x40000,
    crc32: 0x5dba06e7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHI_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u33",
    size: 0x200000,
    crc32: 0xd749de00,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHI_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atdp.u32",
        size: 0x100000,
        crc32: 0x0d89fcca,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atdp.u33",
        size: 0x200000,
        crc32: 0xd749de00,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];
static DONPACHI_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-donpachi.u10",
    size: 0x80,
    crc32: 0x315fb546,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static DONPACHI_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "peel18cv8p-15.u18",
    size: 0x155,
    crc32: 0x3f4787e9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: DONPACHI_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: DONPACHI_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DONPACHI_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DONPACHI_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: DONPACHI_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DONPACHI_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x300000,
        fill_byte: 0x00,
        entries: DONPACHI_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: DONPACHI_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "pal",
        total_size: 0x155,
        fill_byte: 0x00,
        entries: DONPACHI_REG_8_ENTRIES,
    },
];

static DONPACHIJ_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prg.u29",
    size: 0x80000,
    crc32: 0x6be14af6,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static DONPACHIJ_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atdp.u44",
        size: 0x200000,
        crc32: 0x7189e953,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "atdp.u45",
        size: 0x200000,
        crc32: 0x6984173f,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static DONPACHIJ_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u54",
    size: 0x100000,
    crc32: 0x6bda6b66,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIJ_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u57",
    size: 0x100000,
    crc32: 0x0a0e72b9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIJ_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u58.bin",
    size: 0x40000,
    crc32: 0x285379ff,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIJ_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u33",
    size: 0x200000,
    crc32: 0xd749de00,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIJ_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atdp.u32",
        size: 0x100000,
        crc32: 0x0d89fcca,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atdp.u33",
        size: 0x200000,
        crc32: 0xd749de00,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];
static DONPACHIJ_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-donpachi.bin",
    size: 0x80,
    crc32: 0x315fb546,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static DONPACHIJ_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "peel18cv8p-15.u18",
    size: 0x155,
    crc32: 0x3f4787e9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: DONPACHIJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: DONPACHIJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DONPACHIJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DONPACHIJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: DONPACHIJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DONPACHIJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x300000,
        fill_byte: 0x00,
        entries: DONPACHIJ_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: DONPACHIJ_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "pal",
        total_size: 0x155,
        fill_byte: 0x00,
        entries: DONPACHIJ_REG_8_ENTRIES,
    },
];

static DONPACHIJS_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prg.u29",
    size: 0x80000,
    crc32: 0x810dbd42,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static DONPACHIJS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atdp.u44",
        size: 0x200000,
        crc32: 0x7189e953,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "atdp.u45",
        size: 0x200000,
        crc32: 0x6984173f,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static DONPACHIJS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u54",
    size: 0x100000,
    crc32: 0x6bda6b66,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIJS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u57",
    size: 0x100000,
    crc32: 0x0a0e72b9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIJS_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u58.bin",
    size: 0x40000,
    crc32: 0x285379ff,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIJS_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u33",
    size: 0x200000,
    crc32: 0xd749de00,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIJS_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atdp.u32",
        size: 0x100000,
        crc32: 0x0d89fcca,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atdp.u33",
        size: 0x200000,
        crc32: 0xd749de00,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];
static DONPACHIJS_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-donpachi.u10",
    size: 0x80,
    crc32: 0x315fb546,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static DONPACHIJS_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "peel18cv8p-15.u18",
    size: 0x155,
    crc32: 0x3f4787e9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIJS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: DONPACHIJS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: DONPACHIJS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DONPACHIJS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DONPACHIJS_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: DONPACHIJS_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DONPACHIJS_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x300000,
        fill_byte: 0x00,
        entries: DONPACHIJS_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: DONPACHIJS_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "pal",
        total_size: 0x155,
        fill_byte: 0x00,
        entries: DONPACHIJS_REG_8_ENTRIES,
    },
];

static DONPACHIKR_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prgk.u26",
    size: 0x80000,
    crc32: 0xbbaf4c8b,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static DONPACHIKR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atdp.u44",
        size: 0x200000,
        crc32: 0x7189e953,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "atdp.u45",
        size: 0x200000,
        crc32: 0x6984173f,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static DONPACHIKR_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u54",
    size: 0x100000,
    crc32: 0x6bda6b66,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIKR_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u57",
    size: 0x100000,
    crc32: 0x0a0e72b9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIKR_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "text.u58",
    size: 0x40000,
    crc32: 0x5dba06e7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIKR_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u33",
    size: 0x200000,
    crc32: 0xd749de00,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIKR_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atdp.u32",
        size: 0x100000,
        crc32: 0x0d89fcca,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atdp.u33",
        size: 0x200000,
        crc32: 0xd749de00,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];
static DONPACHIKR_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-donpachi.bin",
    size: 0x80,
    crc32: 0x315fb546,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static DONPACHIKR_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "peel18cv8p-15.u18",
    size: 0x155,
    crc32: 0x3f4787e9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIKR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: DONPACHIKR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: DONPACHIKR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DONPACHIKR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DONPACHIKR_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: DONPACHIKR_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DONPACHIKR_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x300000,
        fill_byte: 0x00,
        entries: DONPACHIKR_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: DONPACHIKR_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "pal",
        total_size: 0x155,
        fill_byte: 0x00,
        entries: DONPACHIKR_REG_8_ENTRIES,
    },
];

static DONPACHIHK_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "37.u29",
    size: 0x80000,
    crc32: 0x71f39f30,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static DONPACHIHK_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atdp.u44",
        size: 0x200000,
        crc32: 0x7189e953,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "atdp.u45",
        size: 0x200000,
        crc32: 0x6984173f,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static DONPACHIHK_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u54",
    size: 0x100000,
    crc32: 0x6bda6b66,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIHK_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u57",
    size: 0x100000,
    crc32: 0x0a0e72b9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIHK_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u58.bin",
    size: 0x40000,
    crc32: 0x285379ff,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIHK_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atdp.u33",
    size: 0x200000,
    crc32: 0xd749de00,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIHK_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atdp.u32",
        size: 0x100000,
        crc32: 0x0d89fcca,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atdp.u33",
        size: 0x200000,
        crc32: 0xd749de00,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];
static DONPACHIHK_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-donpachi.bin",
    size: 0x80,
    crc32: 0x315fb546,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static DONPACHIHK_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "peel18cv8p-15.u18",
    size: 0x155,
    crc32: 0x3f4787e9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DONPACHIHK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: DONPACHIHK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: DONPACHIHK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DONPACHIHK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DONPACHIHK_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: DONPACHIHK_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DONPACHIHK_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x300000,
        fill_byte: 0x00,
        entries: DONPACHIHK_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: DONPACHIHK_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "pal",
        total_size: 0x155,
        fill_byte: 0x00,
        entries: DONPACHIHK_REG_8_ENTRIES,
    },
];

static METMQSTR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp947a.u25",
        size: 0x80000,
        crc32: 0x0a5c3442,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bp947a.u28",
        size: 0x80000,
        crc32: 0x8c55decf,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bp947a.u29",
        size: 0x80000,
        crc32: 0xcf0f3f3b,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static METMQSTR_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp947a.u20",
    size: 0x40000,
    crc32: 0xa4a36170,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static METMQSTR_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp947a.u49",
        size: 0x200000,
        crc32: 0x09749531,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp947a.u50",
        size: 0x200000,
        crc32: 0x19cea8b2,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp947a.u51",
        size: 0x200000,
        crc32: 0xc19bed67,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp947a.u52",
        size: 0x200000,
        crc32: 0x70c64875,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
];
static METMQSTR_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp947a.u48",
    size: 0x200000,
    crc32: 0x04ff6a3d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static METMQSTR_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp947a.u47",
    size: 0x200000,
    crc32: 0x0de42827,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static METMQSTR_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp947a.u46",
    size: 0x200000,
    crc32: 0x0f9c906e,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static METMQSTR_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp947a.u42",
    size: 0x200000,
    crc32: 0x2ce8ff2a,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static METMQSTR_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp947a.u37",
    size: 0x200000,
    crc32: 0xc3077c8f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static METMQSTR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x280000,
        fill_byte: 0x00,
        entries: METMQSTR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: METMQSTR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: METMQSTR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: METMQSTR_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: METMQSTR_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: METMQSTR_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: METMQSTR_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: METMQSTR_REG_7_ENTRIES,
    },
];

static NMASTER_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp947a_n.u25",
        size: 0x80000,
        crc32: 0x748cc514,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bp947a.u28",
        size: 0x80000,
        crc32: 0x8c55decf,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bp947a.u29",
        size: 0x80000,
        crc32: 0xcf0f3f3b,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static NMASTER_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp947a.u20",
    size: 0x40000,
    crc32: 0xa4a36170,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static NMASTER_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp947a.u49",
        size: 0x200000,
        crc32: 0x09749531,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp947a.u50",
        size: 0x200000,
        crc32: 0x19cea8b2,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp947a.u51",
        size: 0x200000,
        crc32: 0xc19bed67,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp947a.u52",
        size: 0x200000,
        crc32: 0x70c64875,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
];
static NMASTER_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp947a.u48",
    size: 0x200000,
    crc32: 0x04ff6a3d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static NMASTER_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp947a.u47",
    size: 0x200000,
    crc32: 0x0de42827,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static NMASTER_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp947a.u46",
    size: 0x200000,
    crc32: 0x0f9c906e,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static NMASTER_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp947a.u42",
    size: 0x200000,
    crc32: 0x2ce8ff2a,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static NMASTER_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp947a.u37",
    size: 0x200000,
    crc32: 0xc3077c8f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static NMASTER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x280000,
        fill_byte: 0x00,
        entries: NMASTER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: NMASTER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: NMASTER_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: NMASTER_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: NMASTER_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: NMASTER_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: NMASTER_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: NMASTER_REG_7_ENTRIES,
    },
];

static PLEGENDS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "d12.u45",
        size: 0x80000,
        crc32: 0xed8a2e3d,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "d13.u44",
        size: 0x80000,
        crc32: 0x25821731,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "d14.u2",
        size: 0x80000,
        crc32: 0xc2cb1402,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "d16.u3",
        size: 0x80000,
        crc32: 0x50a1c63e,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];
static PLEGENDS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "d15.u4",
        size: 0x80000,
        crc32: 0x6352cec0,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "d17.u5",
        size: 0x80000,
        crc32: 0x7af810d8,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static PLEGENDS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "d19.u3",
    size: 0x40000,
    crc32: 0x47598459,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PLEGENDS_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u61",
        size: 0x200000,
        crc32: 0x91e30398,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u62",
        size: 0x200000,
        crc32: 0xd9455dd7,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u63",
        size: 0x200000,
        crc32: 0x4d20560b,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u64",
        size: 0x200000,
        crc32: 0xb17b9b6e,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u65",
        size: 0x200000,
        crc32: 0x08541878,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u66",
        size: 0x200000,
        crc32: 0xbecf2a36,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atgs.u1",
        size: 0x200000,
        crc32: 0xaa6f34a9,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atgs.u2",
        size: 0x200000,
        crc32: 0x553eda27,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static PLEGENDS_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atgs.u78",
    size: 0x200000,
    crc32: 0x16710ecb,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PLEGENDS_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atgs.u81",
    size: 0x200000,
    crc32: 0xcb2aca91,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PLEGENDS_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atgs.u89",
    size: 0x200000,
    crc32: 0x65f45a0f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PLEGENDS_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "text.u82",
    size: 0x80000,
    crc32: 0xf57333ea,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PLEGENDS_REG_8_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u53",
        size: 0x200000,
        crc32: 0xc4bdd9e0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u54",
        size: 0x200000,
        crc32: 0x1357d50e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static PLEGENDS_REG_9_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u55",
        size: 0x200000,
        crc32: 0x2d102898,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u56",
        size: 0x200000,
        crc32: 0x9ff50dda,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static PLEGENDS_REG_10_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "peel18cv8p-15.u7",
        size: 0x155,
        crc32: 0xe02b2d2b,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "peel18cv8p-15.u21",
        size: 0x155,
        crc32: 0x7ca78400,
        offset: 0x155,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "peel18cv8p-15.u25",
        size: 0x155,
        crc32: 0x61b414df,
        offset: 0x2aa,
        flags: RomFlags::NONE,
    },
];
static PLEGENDS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PLEGENDS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PLEGENDS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: PLEGENDS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: PLEGENDS_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PLEGENDS_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PLEGENDS_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PLEGENDS_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "layer3",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PLEGENDS_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: PLEGENDS_REG_8_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: PLEGENDS_REG_9_ENTRIES,
    },
    RomRegionDesc {
        name: "pal",
        total_size: 0x3ff,
        fill_byte: 0x00,
        entries: PLEGENDS_REG_10_ENTRIES,
    },
];

static PLEGENDSJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prog.u45",
        size: 0x80000,
        crc32: 0x94f53db2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "prog.u44",
        size: 0x80000,
        crc32: 0xdb0ad756,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pr12.u2",
        size: 0x80000,
        crc32: 0x0e202559,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pr12.u3",
        size: 0x80000,
        crc32: 0x54742f21,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];
static PLEGENDSJ_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "d15.u4",
        size: 0x80000,
        crc32: 0x6352cec0,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "d17.u5",
        size: 0x80000,
        crc32: 0x7af810d8,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static PLEGENDSJ_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sound.u3",
    size: 0x20000,
    crc32: 0x36f71520,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PLEGENDSJ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u61",
        size: 0x200000,
        crc32: 0x91e30398,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u62",
        size: 0x200000,
        crc32: 0xd9455dd7,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u63",
        size: 0x200000,
        crc32: 0x4d20560b,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u64",
        size: 0x200000,
        crc32: 0xb17b9b6e,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u65",
        size: 0x200000,
        crc32: 0x08541878,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u66",
        size: 0x200000,
        crc32: 0xbecf2a36,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atgs.u1",
        size: 0x200000,
        crc32: 0xaa6f34a9,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atgs.u2",
        size: 0x200000,
        crc32: 0x553eda27,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static PLEGENDSJ_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atgs.u78",
    size: 0x200000,
    crc32: 0x16710ecb,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PLEGENDSJ_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atgs.u81",
    size: 0x200000,
    crc32: 0xcb2aca91,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PLEGENDSJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atgs.u89",
    size: 0x200000,
    crc32: 0x65f45a0f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PLEGENDSJ_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "text.u82",
    size: 0x80000,
    crc32: 0xf57333ea,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static PLEGENDSJ_REG_8_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u53",
        size: 0x200000,
        crc32: 0xc4bdd9e0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u54",
        size: 0x200000,
        crc32: 0x1357d50e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static PLEGENDSJ_REG_9_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g02.u55",
        size: 0x200000,
        crc32: 0x2d102898,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g02.u56",
        size: 0x200000,
        crc32: 0x9ff50dda,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static PLEGENDSJ_REG_10_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "peel18cv8p-15.u7",
        size: 0x155,
        crc32: 0xe02b2d2b,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "peel18cv8p-15.u21",
        size: 0x155,
        crc32: 0x7ca78400,
        offset: 0x155,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "peel18cv8p-15.u25",
        size: 0x155,
        crc32: 0x61b414df,
        offset: 0x2aa,
        flags: RomFlags::NONE,
    },
];
static PLEGENDSJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PLEGENDSJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PLEGENDSJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: PLEGENDSJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: PLEGENDSJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PLEGENDSJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PLEGENDSJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: PLEGENDSJ_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "layer3",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PLEGENDSJ_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: PLEGENDSJ_REG_8_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: PLEGENDSJ_REG_9_ENTRIES,
    },
    RomRegionDesc {
        name: "pal",
        total_size: 0x3ff,
        fill_byte: 0x00,
        entries: PLEGENDSJ_REG_10_ENTRIES,
    },
];

static SAILORMN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm945a.u45",
        size: 0x80000,
        crc32: 0x898c9515,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMN_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMN_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMN_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMN_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMN_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMN_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMN_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_japan.nv",
    size: 0x80,
    crc32: 0xea03c30a,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMN_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMN_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMN_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMN_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMN_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMN_REG_8_ENTRIES,
    },
];

static SAILORMNU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm945a.u45",
        size: 0x80000,
        crc32: 0x898c9515,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNU_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNU_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNU_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNU_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNU_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNU_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNU_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNU_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_usa.nv",
    size: 0x80,
    crc32: 0x3915abe3,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNU_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNU_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNU_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNU_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNU_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNU_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNU_REG_8_ENTRIES,
    },
];

static SAILORMNK_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm945a.u45",
        size: 0x80000,
        crc32: 0x898c9515,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNK_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNK_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNK_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNK_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNK_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNK_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNK_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_korea.nv",
    size: 0x80,
    crc32: 0x0e7de398,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNK_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNK_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNK_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNK_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNK_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNK_REG_8_ENTRIES,
    },
];

static SAILORMNT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm945a.u45",
        size: 0x80000,
        crc32: 0x898c9515,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNT_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNT_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNT_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNT_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNT_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNT_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNT_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_taiwan.nv",
    size: 0x80,
    crc32: 0x6c7e8c2a,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNT_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNT_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNT_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNT_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNT_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNT_REG_8_ENTRIES,
    },
];

static SAILORMNH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm945a.u45",
        size: 0x80000,
        crc32: 0x898c9515,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNH_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNH_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNH_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNH_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNH_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNH_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNH_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_hongkong.nv",
    size: 0x80,
    crc32: 0x4d24c874,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNH_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNH_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNH_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNH_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNH_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNH_REG_8_ENTRIES,
    },
];

static SAILORMNNJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "smprg.u45",
        size: 0x80000,
        crc32: 0x234f1152,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNNJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNJ_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNJ_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNJ_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNJ_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNJ_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNJ_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_japan.nv",
    size: 0x80,
    crc32: 0xea03c30a,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNNJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNNJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNNJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNNJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNNJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNJ_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNJ_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNNJ_REG_8_ENTRIES,
    },
];

static SAILORMNNU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "smprg.u45",
        size: 0x80000,
        crc32: 0x234f1152,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNNU_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNU_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNU_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNU_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNU_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNU_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNU_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNU_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_usa.nv",
    size: 0x80,
    crc32: 0x3915abe3,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNNU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNNU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNNU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNNU_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNU_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNU_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNNU_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNU_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNU_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNNU_REG_8_ENTRIES,
    },
];

static SAILORMNNK_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "smprg.u45",
        size: 0x80000,
        crc32: 0x234f1152,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNNK_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNK_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNK_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNK_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNK_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNK_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNK_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_korea.nv",
    size: 0x80,
    crc32: 0x0e7de398,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNNK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNNK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNNK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNNK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNK_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNK_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNNK_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNK_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNK_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNNK_REG_8_ENTRIES,
    },
];

static SAILORMNNT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "smprg.u45",
        size: 0x80000,
        crc32: 0x234f1152,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNNT_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNT_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNT_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNT_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNT_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNT_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNT_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_taiwan.nv",
    size: 0x80,
    crc32: 0x6c7e8c2a,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNNT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNNT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNNT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNNT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNT_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNT_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNNT_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNT_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNT_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNNT_REG_8_ENTRIES,
    },
];

static SAILORMNNH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "smprg.u45",
        size: 0x80000,
        crc32: 0x234f1152,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNNH_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNH_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNH_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNH_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNH_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNNH_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNNH_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_hongkong.nv",
    size: 0x80,
    crc32: 0x4d24c874,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNNH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNNH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNNH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNNH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNH_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNH_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNNH_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNH_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNNH_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNNH_REG_8_ENTRIES,
    },
];

static SAILORMNOJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "smprg.u45",
        size: 0x80000,
        crc32: 0x97837ab4,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNOJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOJ_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOJ_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOJ_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOJ_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOJ_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOJ_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_japan.nv",
    size: 0x80,
    crc32: 0xea03c30a,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNOJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNOJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNOJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNOJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNOJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOJ_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOJ_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNOJ_REG_8_ENTRIES,
    },
];

static SAILORMNOU_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "smprg.u45",
        size: 0x80000,
        crc32: 0x97837ab4,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNOU_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOU_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOU_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOU_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOU_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOU_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOU_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOU_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_usa.nv",
    size: 0x80,
    crc32: 0x3915abe3,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNOU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNOU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNOU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNOU_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOU_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOU_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNOU_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOU_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOU_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNOU_REG_8_ENTRIES,
    },
];

static SAILORMNOK_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "smprg.u45",
        size: 0x80000,
        crc32: 0x97837ab4,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNOK_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOK_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOK_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOK_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOK_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOK_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOK_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_korea.nv",
    size: 0x80,
    crc32: 0x0e7de398,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNOK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNOK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNOK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNOK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOK_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOK_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNOK_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOK_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOK_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNOK_REG_8_ENTRIES,
    },
];

static SAILORMNOT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "smprg.u45",
        size: 0x80000,
        crc32: 0x97837ab4,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNOT_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOT_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOT_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOT_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOT_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOT_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOT_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_taiwan.nv",
    size: 0x80,
    crc32: 0x6c7e8c2a,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNOT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNOT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNOT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNOT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOT_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOT_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNOT_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOT_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOT_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNOT_REG_8_ENTRIES,
    },
];

static SAILORMNOH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "smprg.u45",
        size: 0x80000,
        crc32: 0x97837ab4,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "bpsm.u46",
        size: 0x200000,
        crc32: 0x32084e80,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
];
static SAILORMNOH_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm945a.u9",
    size: 0x80000,
    crc32: 0x438de548,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u76",
        size: 0x200000,
        crc32: 0xa243a5ba,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u77",
        size: 0x200000,
        crc32: 0x5179a4ac,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOH_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u53",
    size: 0x200000,
    crc32: 0xb9b15f83,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOH_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u54",
    size: 0x200000,
    crc32: 0x8f00679d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOH_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u57",
        size: 0x200000,
        crc32: 0x86be7b63,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u58",
        size: 0x200000,
        crc32: 0xe0bba83b,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u62",
        size: 0x200000,
        crc32: 0xa1e3bfac,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u61",
        size: 0x200000,
        crc32: 0x6a014b52,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u60",
        size: 0x200000,
        crc32: 0x992468c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u65",
        size: 0x200000,
        crc32: 0xf60fb7b5,
        offset: 0xa00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u64",
        size: 0x200000,
        crc32: 0x6559d31c,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u63",
        size: 0x200000,
        crc32: 0xd57a56b4,
        offset: 0xe00000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOH_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bpsm.u48",
    size: 0x200000,
    crc32: 0x498e4ed1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static SAILORMNOH_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bpsm.u47",
        size: 0x80000,
        crc32: 0x0f2901b9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static SAILORMNOH_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sailormn_hongkong.nv",
    size: 0x80,
    crc32: 0x4d24c874,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static SAILORMNOH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNOH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SAILORMNOH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SAILORMNOH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOH_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOH_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x1400000,
        fill_byte: 0x00,
        entries: SAILORMNOH_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOH_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: SAILORMNOH_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: SAILORMNOH_REG_8_ENTRIES,
    },
];

static AGALLET_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u45",
    size: 0x80000,
    crc32: 0x24815046,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static AGALLET_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u9",
    size: 0x80000,
    crc32: 0x06caddbe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLET_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u76",
        size: 0x200000,
        crc32: 0x858da439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u77",
        size: 0x200000,
        crc32: 0xea2ba35e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLET_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u53",
    size: 0x200000,
    crc32: 0xfcd9a107,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLET_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u54",
    size: 0x200000,
    crc32: 0x0cfa3409,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLET_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u57",
        size: 0x200000,
        crc32: 0x6d608957,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u65",
        size: 0x200000,
        crc32: 0x135fcf9a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLET_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u48",
    size: 0x200000,
    crc32: 0xae00a1ce,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLET_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u47",
    size: 0x200000,
    crc32: 0x6d4e9737,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLET_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "agallet_europe.nv",
    size: 0x80,
    crc32: 0xec38bf65,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AGALLET_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLET_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AGALLET_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLET_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLET_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLET_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLET_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLET_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLET_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: AGALLET_REG_8_ENTRIES,
    },
];

static AGALLETU_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u45",
    size: 0x80000,
    crc32: 0x24815046,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static AGALLETU_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u9",
    size: 0x80000,
    crc32: 0x06caddbe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETU_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u76",
        size: 0x200000,
        crc32: 0x858da439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u77",
        size: 0x200000,
        crc32: 0xea2ba35e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETU_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u53",
    size: 0x200000,
    crc32: 0xfcd9a107,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETU_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u54",
    size: 0x200000,
    crc32: 0x0cfa3409,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETU_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u57",
        size: 0x200000,
        crc32: 0x6d608957,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u65",
        size: 0x200000,
        crc32: 0x135fcf9a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETU_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u48",
    size: 0x200000,
    crc32: 0xae00a1ce,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETU_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u47",
    size: 0x200000,
    crc32: 0x6d4e9737,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETU_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "agallet_usa.nv",
    size: 0x80,
    crc32: 0x72e65056,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AGALLETU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AGALLETU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETU_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETU_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETU_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETU_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETU_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETU_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: AGALLETU_REG_8_ENTRIES,
    },
];

static AGALLETJ_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u45",
    size: 0x80000,
    crc32: 0x24815046,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static AGALLETJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u9",
    size: 0x80000,
    crc32: 0x06caddbe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETJ_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u76",
        size: 0x200000,
        crc32: 0x858da439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u77",
        size: 0x200000,
        crc32: 0xea2ba35e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETJ_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u53",
    size: 0x200000,
    crc32: 0xfcd9a107,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETJ_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u54",
    size: 0x200000,
    crc32: 0x0cfa3409,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETJ_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u57",
        size: 0x200000,
        crc32: 0x6d608957,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u65",
        size: 0x200000,
        crc32: 0x135fcf9a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u48",
    size: 0x200000,
    crc32: 0xae00a1ce,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETJ_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u47",
    size: 0x200000,
    crc32: 0x6d4e9737,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETJ_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "agallet_japan.nv",
    size: 0x80,
    crc32: 0x0753f547,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AGALLETJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AGALLETJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETJ_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETJ_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: AGALLETJ_REG_8_ENTRIES,
    },
];

static AGALLETK_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u45",
    size: 0x80000,
    crc32: 0x24815046,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static AGALLETK_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u9",
    size: 0x80000,
    crc32: 0x06caddbe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u76",
        size: 0x200000,
        crc32: 0x858da439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u77",
        size: 0x200000,
        crc32: 0xea2ba35e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETK_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u53",
    size: 0x200000,
    crc32: 0xfcd9a107,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETK_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u54",
    size: 0x200000,
    crc32: 0x0cfa3409,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETK_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u57",
        size: 0x200000,
        crc32: 0x6d608957,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u65",
        size: 0x200000,
        crc32: 0x135fcf9a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETK_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u48",
    size: 0x200000,
    crc32: 0xae00a1ce,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETK_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u47",
    size: 0x200000,
    crc32: 0x6d4e9737,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETK_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "agallet_korea.nv",
    size: 0x80,
    crc32: 0x7f41c253,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AGALLETK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AGALLETK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETK_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETK_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETK_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETK_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETK_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: AGALLETK_REG_8_ENTRIES,
    },
];

static AGALLETT_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u45",
    size: 0x80000,
    crc32: 0x24815046,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static AGALLETT_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u9",
    size: 0x80000,
    crc32: 0x06caddbe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u76",
        size: 0x200000,
        crc32: 0x858da439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u77",
        size: 0x200000,
        crc32: 0xea2ba35e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETT_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u53",
    size: 0x200000,
    crc32: 0xfcd9a107,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETT_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u54",
    size: 0x200000,
    crc32: 0x0cfa3409,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETT_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u57",
        size: 0x200000,
        crc32: 0x6d608957,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u65",
        size: 0x200000,
        crc32: 0x135fcf9a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETT_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u48",
    size: 0x200000,
    crc32: 0xae00a1ce,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETT_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u47",
    size: 0x200000,
    crc32: 0x6d4e9737,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETT_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "agallet_taiwan.nv",
    size: 0x80,
    crc32: 0x0af46742,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AGALLETT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AGALLETT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETT_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETT_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETT_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETT_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETT_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: AGALLETT_REG_8_ENTRIES,
    },
];

static AGALLETH_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u45",
    size: 0x80000,
    crc32: 0x24815046,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static AGALLETH_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u9",
    size: 0x80000,
    crc32: 0x06caddbe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u76",
        size: 0x200000,
        crc32: 0x858da439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u77",
        size: 0x200000,
        crc32: 0xea2ba35e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETH_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u53",
    size: 0x200000,
    crc32: 0xfcd9a107,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETH_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u54",
    size: 0x200000,
    crc32: 0x0cfa3409,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETH_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u57",
        size: 0x200000,
        crc32: 0x6d608957,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u65",
        size: 0x200000,
        crc32: 0x135fcf9a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETH_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u48",
    size: 0x200000,
    crc32: 0xae00a1ce,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETH_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u47",
    size: 0x200000,
    crc32: 0x6d4e9737,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETH_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "agallet_hongkong.nv",
    size: 0x80,
    crc32: 0x998d1a74,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AGALLETH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AGALLETH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETH_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETH_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETH_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETH_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETH_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: AGALLETH_REG_8_ENTRIES,
    },
];

static AGALLETA_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u45",
    size: 0x80000,
    crc32: 0x2cab18b0,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static AGALLETA_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u9",
    size: 0x80000,
    crc32: 0x06caddbe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u76",
        size: 0x200000,
        crc32: 0x858da439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u77",
        size: 0x200000,
        crc32: 0xea2ba35e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u53",
    size: 0x200000,
    crc32: 0xfcd9a107,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETA_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u54",
    size: 0x200000,
    crc32: 0x0cfa3409,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u57",
        size: 0x200000,
        crc32: 0x6d608957,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u65",
        size: 0x200000,
        crc32: 0x135fcf9a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETA_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u48",
    size: 0x200000,
    crc32: 0xae00a1ce,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETA_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u47",
    size: 0x200000,
    crc32: 0x6d4e9737,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETA_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "agallet_europe.nv",
    size: 0x80,
    crc32: 0xec38bf65,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AGALLETA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AGALLETA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETA_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETA_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: AGALLETA_REG_8_ENTRIES,
    },
];

static AGALLETAU_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u45",
    size: 0x80000,
    crc32: 0x2cab18b0,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static AGALLETAU_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u9",
    size: 0x80000,
    crc32: 0x06caddbe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAU_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u76",
        size: 0x200000,
        crc32: 0x858da439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u77",
        size: 0x200000,
        crc32: 0xea2ba35e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETAU_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u53",
    size: 0x200000,
    crc32: 0xfcd9a107,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAU_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u54",
    size: 0x200000,
    crc32: 0x0cfa3409,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAU_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u57",
        size: 0x200000,
        crc32: 0x6d608957,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u65",
        size: 0x200000,
        crc32: 0x135fcf9a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETAU_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u48",
    size: 0x200000,
    crc32: 0xae00a1ce,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAU_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u47",
    size: 0x200000,
    crc32: 0x6d4e9737,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAU_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "agallet_usa.nv",
    size: 0x80,
    crc32: 0x72e65056,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AGALLETAU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAU_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AGALLETAU_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAU_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAU_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAU_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAU_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAU_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAU_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: AGALLETAU_REG_8_ENTRIES,
    },
];

static AGALLETAJ_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u45",
    size: 0x80000,
    crc32: 0x2cab18b0,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static AGALLETAJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u9",
    size: 0x80000,
    crc32: 0x06caddbe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAJ_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u76",
        size: 0x200000,
        crc32: 0x858da439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u77",
        size: 0x200000,
        crc32: 0xea2ba35e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETAJ_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u53",
    size: 0x200000,
    crc32: 0xfcd9a107,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAJ_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u54",
    size: 0x200000,
    crc32: 0x0cfa3409,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAJ_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u57",
        size: 0x200000,
        crc32: 0x6d608957,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u65",
        size: 0x200000,
        crc32: 0x135fcf9a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETAJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u48",
    size: 0x200000,
    crc32: 0xae00a1ce,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAJ_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u47",
    size: 0x200000,
    crc32: 0x6d4e9737,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAJ_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "agallet_japan.nv",
    size: 0x80,
    crc32: 0x0753f547,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AGALLETAJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AGALLETAJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAJ_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAJ_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: AGALLETAJ_REG_8_ENTRIES,
    },
];

static AGALLETAK_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u45",
    size: 0x80000,
    crc32: 0x2cab18b0,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static AGALLETAK_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u9",
    size: 0x80000,
    crc32: 0x06caddbe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u76",
        size: 0x200000,
        crc32: 0x858da439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u77",
        size: 0x200000,
        crc32: 0xea2ba35e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETAK_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u53",
    size: 0x200000,
    crc32: 0xfcd9a107,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAK_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u54",
    size: 0x200000,
    crc32: 0x0cfa3409,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAK_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u57",
        size: 0x200000,
        crc32: 0x6d608957,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u65",
        size: 0x200000,
        crc32: 0x135fcf9a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETAK_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u48",
    size: 0x200000,
    crc32: 0xae00a1ce,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAK_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u47",
    size: 0x200000,
    crc32: 0x6d4e9737,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAK_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "agallet_korea.nv",
    size: 0x80,
    crc32: 0x7f41c253,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AGALLETAK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AGALLETAK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAK_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAK_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAK_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAK_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAK_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: AGALLETAK_REG_8_ENTRIES,
    },
];

static AGALLETAT_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u45",
    size: 0x80000,
    crc32: 0x2cab18b0,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static AGALLETAT_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u9",
    size: 0x80000,
    crc32: 0x06caddbe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u76",
        size: 0x200000,
        crc32: 0x858da439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u77",
        size: 0x200000,
        crc32: 0xea2ba35e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETAT_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u53",
    size: 0x200000,
    crc32: 0xfcd9a107,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAT_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u54",
    size: 0x200000,
    crc32: 0x0cfa3409,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAT_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u57",
        size: 0x200000,
        crc32: 0x6d608957,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u65",
        size: 0x200000,
        crc32: 0x135fcf9a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETAT_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u48",
    size: 0x200000,
    crc32: 0xae00a1ce,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAT_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u47",
    size: 0x200000,
    crc32: 0x6d4e9737,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAT_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "agallet_taiwan.nv",
    size: 0x80,
    crc32: 0x0af46742,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AGALLETAT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AGALLETAT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAT_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAT_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAT_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAT_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAT_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: AGALLETAT_REG_8_ENTRIES,
    },
];

static AGALLETAH_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u45",
    size: 0x80000,
    crc32: 0x2cab18b0,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static AGALLETAH_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u9",
    size: 0x80000,
    crc32: 0x06caddbe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u76",
        size: 0x200000,
        crc32: 0x858da439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u77",
        size: 0x200000,
        crc32: 0xea2ba35e,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETAH_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u53",
    size: 0x200000,
    crc32: 0xfcd9a107,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAH_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u54",
    size: 0x200000,
    crc32: 0x0cfa3409,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAH_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bp962a.u57",
        size: 0x200000,
        crc32: 0x6d608957,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp962a.u65",
        size: 0x200000,
        crc32: 0x135fcf9a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static AGALLETAH_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u48",
    size: 0x200000,
    crc32: 0xae00a1ce,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAH_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bp962a.u47",
    size: 0x200000,
    crc32: 0x6d4e9737,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static AGALLETAH_REG_8_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "agallet_hongkong.nv",
    size: 0x80,
    crc32: 0x998d1a74,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static AGALLETAH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: AGALLETAH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAH_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAH_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: AGALLETAH_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAH_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: AGALLETAH_REG_7_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: AGALLETAH_REG_8_ENTRIES,
    },
];

static HOTDOGST_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mp3.u29",
        size: 0x80000,
        crc32: 0x1f4e5479,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mp4.u28",
        size: 0x80000,
        crc32: 0x6f1c3c4b,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static HOTDOGST_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mp2.u19",
    size: 0x40000,
    crc32: 0xff979ebe,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HOTDOGST_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mp9.u55",
        size: 0x200000,
        crc32: 0x258d49ec,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mp8.u54",
        size: 0x200000,
        crc32: 0xbdb4d7b8,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static HOTDOGST_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mp7.u56",
    size: 0x80000,
    crc32: 0x87c21c50,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HOTDOGST_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mp6.u61",
    size: 0x80000,
    crc32: 0x4dafb288,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HOTDOGST_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mp5.u64",
    size: 0x80000,
    crc32: 0x9b26458c,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HOTDOGST_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mp1.u65",
    size: 0x80000,
    crc32: 0x4868be1b,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static HOTDOGST_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-hotdogst.u14",
    size: 0x80,
    crc32: 0x12b4f934,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static HOTDOGST_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: HOTDOGST_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: HOTDOGST_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: HOTDOGST_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HOTDOGST_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HOTDOGST_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HOTDOGST_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: HOTDOGST_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: HOTDOGST_REG_7_ENTRIES,
    },
];

static DDONPACH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b1.u27",
        size: 0x80000,
        crc32: 0xb5cdc8d3,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "b2.u26",
        size: 0x80000,
        crc32: 0x6bbb063a,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static DDONPACH_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u50.bin",
        size: 0x200000,
        crc32: 0x14b260ec,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "u51.bin",
        size: 0x200000,
        crc32: 0xe7ba8cce,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "u52.bin",
        size: 0x200000,
        crc32: 0x02492ee0,
        offset: 0x400000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "u53.bin",
        size: 0x200000,
        crc32: 0xcb4c10f0,
        offset: 0x600000,
        flags: RomFlags::SWAP_16,
    },
];
static DDONPACH_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u60.bin",
    size: 0x200000,
    crc32: 0x903096a7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DDONPACH_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u61.bin",
    size: 0x200000,
    crc32: 0xd89b7631,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DDONPACH_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u62.bin",
    size: 0x200000,
    crc32: 0x292bfb6b,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DDONPACH_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u6.bin",
        size: 0x200000,
        crc32: 0x9dfdafaf,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u7.bin",
        size: 0x200000,
        crc32: 0x795b17d5,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static DDONPACH_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-ddonpach.bin",
    size: 0x80,
    crc32: 0x315fb546,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static DDONPACH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DDONPACH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: DDONPACH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DDONPACH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DDONPACH_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DDONPACH_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: DDONPACH_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: DDONPACH_REG_6_ENTRIES,
    },
];

static DDONPACHJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u27.bin",
        size: 0x80000,
        crc32: 0x2432ff9b,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "u26.bin",
        size: 0x80000,
        crc32: 0x4f3a914a,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static DDONPACHJ_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u50.bin",
        size: 0x200000,
        crc32: 0x14b260ec,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "u51.bin",
        size: 0x200000,
        crc32: 0xe7ba8cce,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "u52.bin",
        size: 0x200000,
        crc32: 0x02492ee0,
        offset: 0x400000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "u53.bin",
        size: 0x200000,
        crc32: 0xcb4c10f0,
        offset: 0x600000,
        flags: RomFlags::SWAP_16,
    },
];
static DDONPACHJ_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u60.bin",
    size: 0x200000,
    crc32: 0x903096a7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DDONPACHJ_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u61.bin",
    size: 0x200000,
    crc32: 0xd89b7631,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DDONPACHJ_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u62.bin",
    size: 0x200000,
    crc32: 0x292bfb6b,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DDONPACHJ_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u6.bin",
        size: 0x200000,
        crc32: 0x9dfdafaf,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u7.bin",
        size: 0x200000,
        crc32: 0x795b17d5,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static DDONPACHJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-ddonpach.bin",
    size: 0x80,
    crc32: 0x315fb546,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static DDONPACHJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DDONPACHJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: DDONPACHJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DDONPACHJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DDONPACHJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DDONPACHJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: DDONPACHJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: DDONPACHJ_REG_6_ENTRIES,
    },
];

static DDONPACHA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "arrange_u27.bin",
        size: 0x80000,
        crc32: 0x44b899ae,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "arrange_u26.bin",
        size: 0x80000,
        crc32: 0x727a09a8,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static DDONPACHA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u50.bin",
        size: 0x200000,
        crc32: 0x14b260ec,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "arrange_u51.bin",
        size: 0x200000,
        crc32: 0x0f3e5148,
        offset: 0x200000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "u52.bin",
        size: 0x200000,
        crc32: 0x02492ee0,
        offset: 0x400000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "u53.bin",
        size: 0x200000,
        crc32: 0xcb4c10f0,
        offset: 0x600000,
        flags: RomFlags::SWAP_16,
    },
];
static DDONPACHA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u60.bin",
    size: 0x200000,
    crc32: 0x903096a7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DDONPACHA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u61.bin",
    size: 0x200000,
    crc32: 0xd89b7631,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DDONPACHA_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "arrange_u62.bin",
    size: 0x200000,
    crc32: 0x42e4c6c5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DDONPACHA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u6.bin",
        size: 0x200000,
        crc32: 0x9dfdafaf,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u7.bin",
        size: 0x200000,
        crc32: 0x795b17d5,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static DDONPACHA_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-ddonpach.bin",
    size: 0x80,
    crc32: 0x2df16438,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static DDONPACHA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DDONPACHA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: DDONPACHA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DDONPACHA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DDONPACHA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DDONPACHA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: DDONPACHA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: DDONPACHA_REG_6_ENTRIES,
    },
];

static DFEVERON_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cv01-u34.bin",
        size: 0x80000,
        crc32: 0xbe87f19d,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cv01-u33.bin",
        size: 0x80000,
        crc32: 0xe53a7db3,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static DFEVERON_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cv01-u25.bin",
        size: 0x400000,
        crc32: 0xa6f6a95d,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cv01-u26.bin",
        size: 0x400000,
        crc32: 0x32edb62a,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static DFEVERON_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cv01-u50.bin",
    size: 0x200000,
    crc32: 0x7a344417,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DFEVERON_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cv01-u49.bin",
    size: 0x200000,
    crc32: 0xd21cdda7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DFEVERON_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cv01-u19.bin",
    size: 0x400000,
    crc32: 0x5f5514da,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static DFEVERON_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-dfeveron.bin",
    size: 0x80,
    crc32: 0xc3174959,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static DFEVERON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DFEVERON_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: DFEVERON_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DFEVERON_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: DFEVERON_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: DFEVERON_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: DFEVERON_REG_5_ENTRIES,
    },
];

static FEVERSOS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cv01-u34.sos",
        size: 0x80000,
        crc32: 0x24ef3ce6,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cv01-u33.sos",
        size: 0x80000,
        crc32: 0x64ff73fd,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static FEVERSOS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cv01-u25.bin",
        size: 0x400000,
        crc32: 0xa6f6a95d,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cv01-u26.bin",
        size: 0x400000,
        crc32: 0x32edb62a,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static FEVERSOS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cv01-u50.bin",
    size: 0x200000,
    crc32: 0x7a344417,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static FEVERSOS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cv01-u49.bin",
    size: 0x200000,
    crc32: 0xd21cdda7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static FEVERSOS_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cv01-u19.bin",
    size: 0x400000,
    crc32: 0x5f5514da,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static FEVERSOS_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-feversos.bin",
    size: 0x80,
    crc32: 0xd80303aa,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static FEVERSOS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: FEVERSOS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: FEVERSOS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: FEVERSOS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: FEVERSOS_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: FEVERSOS_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: FEVERSOS_REG_5_ENTRIES,
    },
];

static ESPRADE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u42.int",
        size: 0x80000,
        crc32: 0x3b510a73,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "u41.int",
        size: 0x80000,
        crc32: 0x97c1b649,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static ESPRADE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "esp_u63.u63",
        size: 0x400000,
        crc32: 0x2f2fe92c,
        offset: 0x0,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "esp_u64.u64",
        size: 0x400000,
        crc32: 0x491a3da4,
        offset: 0x2,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "esp_u65.u65",
        size: 0x400000,
        crc32: 0x06563efe,
        offset: 0x800000,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "esp_u66.u66",
        size: 0x400000,
        crc32: 0x7bbe4cfc,
        offset: 0x800002,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
];
static ESPRADE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "esp_u54.u54",
        size: 0x400000,
        crc32: 0xe7ca6936,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "esp_u55.u55",
        size: 0x400000,
        crc32: 0xf53bd94f,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ESPRADE_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "esp_u52.u52",
        size: 0x400000,
        crc32: 0xe7abe7b4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "esp_u53.u53",
        size: 0x400000,
        crc32: 0x51a0f391,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ESPRADE_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "esp_u51.u51",
    size: 0x400000,
    crc32: 0x0b9b875c,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ESPRADE_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "esp_u19.u19",
    size: 0x400000,
    crc32: 0xf54b1cab,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ESPRADE_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-esprade.bin",
    size: 0x80,
    crc32: 0x315fb546,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static ESPRADE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ESPRADE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ESPRADE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ESPRADE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ESPRADE_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ESPRADE_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ESPRADE_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: ESPRADE_REG_6_ENTRIES,
    },
];

static ESPRADEJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u42_ver.2",
        size: 0x80000,
        crc32: 0x75d03c42,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "u41_ver.2",
        size: 0x80000,
        crc32: 0x734b3ef0,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static ESPRADEJ_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "esp_u63.u63",
        size: 0x400000,
        crc32: 0x2f2fe92c,
        offset: 0x0,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "esp_u64.u64",
        size: 0x400000,
        crc32: 0x491a3da4,
        offset: 0x2,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "esp_u65.u65",
        size: 0x400000,
        crc32: 0x06563efe,
        offset: 0x800000,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "esp_u66.u66",
        size: 0x400000,
        crc32: 0x7bbe4cfc,
        offset: 0x800002,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
];
static ESPRADEJ_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "esp_u54.u54",
        size: 0x400000,
        crc32: 0xe7ca6936,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "esp_u55.u55",
        size: 0x400000,
        crc32: 0xf53bd94f,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ESPRADEJ_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "esp_u52.u52",
        size: 0x400000,
        crc32: 0xe7abe7b4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "esp_u53.u53",
        size: 0x400000,
        crc32: 0x51a0f391,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ESPRADEJ_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "esp_u51.u51",
    size: 0x400000,
    crc32: 0x0b9b875c,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ESPRADEJ_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "esp_u19.u19",
    size: 0x400000,
    crc32: 0xf54b1cab,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ESPRADEJ_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-esprade.bin",
    size: 0x80,
    crc32: 0x315fb546,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static ESPRADEJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ESPRADEJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ESPRADEJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ESPRADEJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ESPRADEJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ESPRADEJ_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ESPRADEJ_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: ESPRADEJ_REG_6_ENTRIES,
    },
];

static ESPRADEJO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u42.bin",
        size: 0x80000,
        crc32: 0x0718c7e5,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "u41.bin",
        size: 0x80000,
        crc32: 0xdef30539,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static ESPRADEJO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "esp_u63.u63",
        size: 0x400000,
        crc32: 0x2f2fe92c,
        offset: 0x0,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "esp_u64.u64",
        size: 0x400000,
        crc32: 0x491a3da4,
        offset: 0x2,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "esp_u65.u65",
        size: 0x400000,
        crc32: 0x06563efe,
        offset: 0x800000,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "esp_u66.u66",
        size: 0x400000,
        crc32: 0x7bbe4cfc,
        offset: 0x800002,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
];
static ESPRADEJO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "esp_u54.u54",
        size: 0x400000,
        crc32: 0xe7ca6936,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "esp_u55.u55",
        size: 0x400000,
        crc32: 0xf53bd94f,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ESPRADEJO_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "esp_u52.u52",
        size: 0x400000,
        crc32: 0xe7abe7b4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "esp_u53.u53",
        size: 0x400000,
        crc32: 0x51a0f391,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ESPRADEJO_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "esp_u51.u51",
    size: 0x400000,
    crc32: 0x0b9b875c,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ESPRADEJO_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "esp_u19.u19",
    size: 0x400000,
    crc32: 0xf54b1cab,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ESPRADEJO_REG_6_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-esprade.bin",
    size: 0x80,
    crc32: 0x315fb546,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static ESPRADEJO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ESPRADEJO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ESPRADEJO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ESPRADEJO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ESPRADEJO_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ESPRADEJO_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ESPRADEJO_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: ESPRADEJO_REG_6_ENTRIES,
    },
];

static UOPOKO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u26.u26",
        size: 0x80000,
        crc32: 0xb445c9ac,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "u25.u25",
        size: 0x80000,
        crc32: 0xa1258482,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static UOPOKO_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cave_cv-02_u33.u33",
    size: 0x400000,
    crc32: 0x5d142ad2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static UOPOKO_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cave_cv-02_u49.u49",
    size: 0x400000,
    crc32: 0x12fb11bb,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static UOPOKO_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cave_cv-02_u4.u4",
    size: 0x200000,
    crc32: 0xa2d0d755,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static UOPOKO_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-uopoko.bin",
    size: 0x80,
    crc32: 0xf4a24b95,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static UOPOKO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: UOPOKO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: UOPOKO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: UOPOKO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: UOPOKO_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: UOPOKO_REG_4_ENTRIES,
    },
];

static UOPOKOJ_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u26j.u26",
        size: 0x80000,
        crc32: 0xe7eec050,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "u25j.u25",
        size: 0x80000,
        crc32: 0x68cb6211,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static UOPOKOJ_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cave_cv-02_u33.u33",
    size: 0x400000,
    crc32: 0x5d142ad2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static UOPOKOJ_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cave_cv-02_u49.u49",
    size: 0x400000,
    crc32: 0x12fb11bb,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static UOPOKOJ_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cave_cv-02_u4.u4",
    size: 0x200000,
    crc32: 0xa2d0d755,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static UOPOKOJ_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-uopoko.bin",
    size: 0x80,
    crc32: 0xf4a24b95,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static UOPOKOJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: UOPOKOJ_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: UOPOKOJ_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: UOPOKOJ_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: UOPOKOJ_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: UOPOKOJ_REG_4_ENTRIES,
    },
];

static GUWANGE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gu-u0127.bin",
        size: 0x80000,
        crc32: 0xf86b5293,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gu-u0129.bin",
        size: 0x80000,
        crc32: 0x6c0e3b93,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static GUWANGE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u083.bin",
        size: 0x800000,
        crc32: 0xadc4b9c4,
        offset: 0x0,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "u082.bin",
        size: 0x800000,
        crc32: 0x3d75876c,
        offset: 0x2,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "u086.bin",
        size: 0x400000,
        crc32: 0x188e4f81,
        offset: 0x1000000,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "u086.bin",
        size: 0x400000,
        crc32: 0x188e4f81,
        offset: 0x1800000,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "u085.bin",
        size: 0x400000,
        crc32: 0xa7d5659e,
        offset: 0x1000002,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "u085.bin",
        size: 0x400000,
        crc32: 0xa7d5659e,
        offset: 0x1800002,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
];
static GUWANGE_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u101.bin",
    size: 0x800000,
    crc32: 0x0369491f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GUWANGE_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u10102.bin",
    size: 0x400000,
    crc32: 0xe28d6855,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GUWANGE_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u10103.bin",
    size: 0x400000,
    crc32: 0x0fe91b8e,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GUWANGE_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u0462.bin",
    size: 0x400000,
    crc32: 0xb3d75691,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GUWANGE_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atc05-1.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "u0259.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "u108.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "u084.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
];
static GUWANGE_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-guwange.bin",
    size: 0x80,
    crc32: 0xc3174959,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static GUWANGE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: GUWANGE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: GUWANGE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: GUWANGE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: GUWANGE_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: GUWANGE_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: GUWANGE_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x4,
        fill_byte: 0x00,
        entries: GUWANGE_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: GUWANGE_REG_7_ENTRIES,
    },
];

static GUWANGES_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gu-u0127b.bin",
        size: 0x80000,
        crc32: 0x64667d2e,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gu-u0129b.bin",
        size: 0x80000,
        crc32: 0xa99c6b6c,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static GUWANGES_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u083.bin",
        size: 0x800000,
        crc32: 0xadc4b9c4,
        offset: 0x0,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "u082.bin",
        size: 0x800000,
        crc32: 0x3d75876c,
        offset: 0x2,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "u086.bin",
        size: 0x400000,
        crc32: 0x188e4f81,
        offset: 0x1000000,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "u086.bin",
        size: 0x400000,
        crc32: 0x188e4f81,
        offset: 0x1800000,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "u085.bin",
        size: 0x400000,
        crc32: 0xa7d5659e,
        offset: 0x1000002,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
    RomEntry {
        name: "u085.bin",
        size: 0x400000,
        crc32: 0xa7d5659e,
        offset: 0x1800002,
        flags: RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16),
    },
];
static GUWANGES_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u101.bin",
    size: 0x800000,
    crc32: 0x0369491f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GUWANGES_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u10102.bin",
    size: 0x400000,
    crc32: 0xe28d6855,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GUWANGES_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u10103.bin",
    size: 0x400000,
    crc32: 0x0fe91b8e,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GUWANGES_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "u0462.bin",
    size: 0x400000,
    crc32: 0xb3d75691,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GUWANGES_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atc05-1.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "u0259.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "u108.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "u084.bin",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
];
static GUWANGES_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "eeprom-guwange.bin",
    size: 0x80,
    crc32: 0xc3174959,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static GUWANGES_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: GUWANGES_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: GUWANGES_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: GUWANGES_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: GUWANGES_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: GUWANGES_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: GUWANGES_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x4,
        fill_byte: 0x00,
        entries: GUWANGES_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: GUWANGES_REG_7_ENTRIES,
    },
];

static GAIA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prg1.127",
        size: 0x80000,
        crc32: 0x47b904b2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "prg2.128",
        size: 0x80000,
        crc32: 0x469b7794,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static GAIA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "obj1.736",
        size: 0x400000,
        crc32: 0xf4f84e5d,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "obj2.738",
        size: 0x400000,
        crc32: 0x15c2a9ce,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static GAIA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bg1.989",
    size: 0x400000,
    crc32: 0x013a693d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GAIA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bg2.995",
    size: 0x400000,
    crc32: 0x783cc62f,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GAIA_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "bg3.998",
    size: 0x400000,
    crc32: 0xbcd61d1c,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static GAIA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "snd1.447",
        size: 0x400000,
        crc32: 0x92770a52,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "snd2.454",
        size: 0x400000,
        crc32: 0x329ae1cf,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "snd3.455",
        size: 0x400000,
        crc32: 0x4048d64e,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static GAIA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: GAIA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: GAIA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: GAIA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: GAIA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: GAIA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0xc00000,
        fill_byte: 0x00,
        entries: GAIA_REG_5_ENTRIES,
    },
];

static KOROKORO_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mp-001_ver07.u0130",
    size: 0x80000,
    crc32: 0x86c7241f,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static KOROKORO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mp-001_ver01.u1066",
        size: 0x100000,
        crc32: 0xc5c6af7e,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mp-001_ver01.u1051",
        size: 0x80000,
        crc32: 0xfe5e28e8,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];
static KOROKORO_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mp-001_ver01.u1060",
    size: 0x100000,
    crc32: 0xec9cf9d8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static KOROKORO_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mp-001_ver01.u1186",
    size: 0x100000,
    crc32: 0xd16e7c5d,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static KOROKORO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: KOROKORO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x180000,
        fill_byte: 0x00,
        entries: KOROKORO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: KOROKORO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: KOROKORO_REG_3_ENTRIES,
    },
];

static CRUSHERM_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mp-003ver01.u0130",
    size: 0x80000,
    crc32: 0xa4f56e6b,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static CRUSHERM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mp-003ver01.u1067",
        size: 0x100000,
        crc32: 0x268a4921,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mp-003ver01.u1066",
        size: 0x100000,
        crc32: 0x79e77a6e,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];
static CRUSHERM_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mp-003ver01.u1060",
    size: 0x100000,
    crc32: 0x7661893e,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static CRUSHERM_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mp-003ver01.u1186",
        size: 0x100000,
        crc32: 0xc3aeb745,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mp-003ver01.u1187",
        size: 0x100000,
        crc32: 0xd9312497,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];
static CRUSHERM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CRUSHERM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: CRUSHERM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: CRUSHERM_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: CRUSHERM_REG_3_ENTRIES,
    },
];

static TJUMPMAN_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "tj1_mpr-0c.u41",
    size: 0x80000,
    crc32: 0xde3030b8,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static TJUMPMAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tj1_obj-0a.u52",
        size: 0x80000,
        crc32: 0xb42cf8e8,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "tj1_obj-1a.u53",
        size: 0x80000,
        crc32: 0x5f0124d7,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static TJUMPMAN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tj1_cha-0a.u60",
        size: 0x40000,
        crc32: 0x8aa08a38,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "tj1_cha-1a.u61",
        size: 0x40000,
        crc32: 0x50072c82,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static TJUMPMAN_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "tj1_voi-0a.u27",
    size: 0x40000,
    crc32: 0xb5693aae,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static TJUMPMAN_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "n44u1g.u1",
        size: 0x117,
        crc32: 0xe226ec18,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n44u3b.u3",
        size: 0x117,
        crc32: 0x4cd79750,
        offset: 0x117,
        flags: RomFlags::NONE,
    },
];
static TJUMPMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TJUMPMAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: TJUMPMAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: TJUMPMAN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: TJUMPMAN_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x22e,
        fill_byte: 0x00,
        entries: TJUMPMAN_REG_4_ENTRIES,
    },
];

static THEROES_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "t-hero-epm1.u0127",
        size: 0x80000,
        crc32: 0x09db7195,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "t-hero-epm0.u0129",
        size: 0x80000,
        crc32: 0x2d4e3310,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static THEROES_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "t-hero-obj1.u0736",
        size: 0x400000,
        crc32: 0x35090f7c,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t-hero-obj2.u0738",
        size: 0x400000,
        crc32: 0x71605108,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static THEROES_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t-hero-bg1.u0999",
    size: 0x400000,
    crc32: 0x47b0fb40,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static THEROES_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t-hero-bg2.u0995",
    size: 0x400000,
    crc32: 0xb16237a1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static THEROES_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t-hero-bg3.u0998",
    size: 0x400000,
    crc32: 0x08eb5604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static THEROES_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "crvsaders-snd1.u0447",
        size: 0x400000,
        crc32: 0x92770a52,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crvsaders-snd2.u0454",
        size: 0x400000,
        crc32: 0x329ae1cf,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t-hero-snd3.u0455",
        size: 0x400000,
        crc32: 0x52b0b2c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static THEROES_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: THEROES_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: THEROES_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: THEROES_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: THEROES_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: THEROES_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0xc00000,
        fill_byte: 0x00,
        entries: THEROES_REG_5_ENTRIES,
    },
];

static THEROESA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u0127",
        size: 0x80000,
        crc32: 0xa2c599a7,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "u0129",
        size: 0x80000,
        crc32: 0xf205a715,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static THEROESA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "t-hero-obj1.u0736",
        size: 0x400000,
        crc32: 0x35090f7c,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t-hero-obj2.u0738",
        size: 0x400000,
        crc32: 0x71605108,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static THEROESA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t-hero-bg1.u0999",
    size: 0x400000,
    crc32: 0x47b0fb40,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static THEROESA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t-hero-bg2.u0995",
    size: 0x400000,
    crc32: 0xb16237a1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static THEROESA_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t-hero-bg3.u0998",
    size: 0x400000,
    crc32: 0x08eb5604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static THEROESA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "crvsaders-snd1.u0447",
        size: 0x400000,
        crc32: 0x92770a52,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crvsaders-snd2.u0454",
        size: 0x400000,
        crc32: 0x329ae1cf,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t-hero-snd3.u0455",
        size: 0x400000,
        crc32: 0x52b0b2c0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static THEROESA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: THEROESA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites0",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: THEROESA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "layer0",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: THEROESA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "layer1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: THEROESA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "layer2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: THEROESA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0xc00000,
        fill_byte: 0x00,
        entries: THEROESA_REG_5_ENTRIES,
    },
];

static OHMYGOD_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "omg-p.114",
    size: 0x80000,
    crc32: 0x48fa40ca,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static OHMYGOD_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "omg-b.117",
    size: 0x80000,
    crc32: 0x73621fa6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static OHMYGOD_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "omg-s.120",
    size: 0x80000,
    crc32: 0x6413bd36,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static OHMYGOD_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "omg-g.107",
    size: 0x200000,
    crc32: 0x7405573c,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static OHMYGOD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: OHMYGOD_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: OHMYGOD_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: OHMYGOD_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: OHMYGOD_REG_3_ENTRIES,
    },
];

static NANAME_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "036-prg.114",
    size: 0x80000,
    crc32: 0x3b7362f7,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static NANAME_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "036-bg.117",
    size: 0x80000,
    crc32: 0xf53e8da5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static NANAME_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "036-spr.120",
    size: 0x80000,
    crc32: 0xe36d8731,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static NANAME_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "036-snd.107",
    size: 0x200000,
    crc32: 0xa3e0caf4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static NANAME_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: NANAME_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: NANAME_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: NANAME_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: NANAME_REG_3_ENTRIES,
    },
];

static PATAPATA_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rw-93085-7.u132",
    size: 0x80000,
    crc32: 0xf8084e30,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static PATAPATA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rw-93085-9.u5",
        size: 0x40000,
        crc32: 0xc2e243ff,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rw-93085-10.u15",
        size: 0x40000,
        crc32: 0x546be459,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static PATAPATA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rw-93085-17.u9",
        size: 0x80000,
        crc32: 0xe19afa04,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rw-93085-18.u19",
        size: 0x80000,
        crc32: 0x5cf4582e,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rw-93085-19.u19",
        size: 0x40000,
        crc32: 0xdfd7bdcf,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rw-93085-20.u20",
        size: 0x40000,
        crc32: 0xdd821f74,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
];
static PATAPATA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rw-93085-5.u22",
        size: 0x80000,
        crc32: 0x0c0d2835,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rw-93085-6.u23",
        size: 0x80000,
        crc32: 0x882c25d0,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static PATAPATA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rw-93085-1.u3",
        size: 0x80000,
        crc32: 0xd9776d50,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rw-93085-2.u4",
        size: 0x80000,
        crc32: 0x3698fafa,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static PATAPATA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "n82s131n.u119",
        size: 0x200,
        crc32: 0x33f63fc8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n82s135n.u137",
        size: 0x100,
        crc32: 0xcb90eedc,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
];
static PATAPATA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PATAPATA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "tilesa",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: PATAPATA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "tilesb",
        total_size: 0x180000,
        fill_byte: 0x00,
        entries: PATAPATA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PATAPATA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: PATAPATA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PATAPATA_REG_5_ENTRIES,
    },
];

static DESC_PWRINST2: RomSetDesc = RomSetDesc {
    shortname: "pwrinst2",
    parent: None,
    bios: None,
    description: "Power Instinct 2 (US, Ver. 94.04.08, set 1)",
    year: "1994",
    manufacturer: "Atlus",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PWRINST2_REGIONS,
};

static DESC_PWRINST2A: RomSetDesc = RomSetDesc {
    shortname: "pwrinst2a",
    parent: Some("pwrinst2"),
    bios: None,
    description: "Power Instinct 2 (US, Ver. 94.04.08, set 2)",
    year: "1994",
    manufacturer: "Atlus",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PWRINST2A_REGIONS,
};

static DESC_PWRINST2J: RomSetDesc = RomSetDesc {
    shortname: "pwrinst2j",
    parent: Some("pwrinst2"),
    bios: None,
    description: "Gouketsuji Ichizoku 2 (Japan, Ver. 94.04.08, set 1)",
    year: "1994",
    manufacturer: "Atlus",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PWRINST2J_REGIONS,
};

static DESC_MAZINGER: RomSetDesc = RomSetDesc {
    shortname: "mazinger",
    parent: None,
    bios: None,
    description: "Mazinger Z (World)",
    year: "1994",
    manufacturer: "Banpresto / Dynamic Pl. Toei Animation",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: MAZINGER_REGIONS,
};

static DESC_MAZINGERJ: RomSetDesc = RomSetDesc {
    shortname: "mazingerj",
    parent: Some("mazinger"),
    bios: None,
    description: "Mazinger Z (Japan)",
    year: "1994",
    manufacturer: "Banpresto / Dynamic Pl. Toei Animation",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: MAZINGERJ_REGIONS,
};

static DESC_DONPACHI: RomSetDesc = RomSetDesc {
    shortname: "donpachi",
    parent: None,
    bios: None,
    description: "DonPachi (US)",
    year: "1995",
    manufacturer: "Cave (Atlus license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DONPACHI_REGIONS,
};

static DESC_DONPACHIJ: RomSetDesc = RomSetDesc {
    shortname: "donpachij",
    parent: Some("donpachi"),
    bios: None,
    description: "DonPachi (Japan)",
    year: "1995",
    manufacturer: "Cave (Atlus license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DONPACHIJ_REGIONS,
};

static DESC_DONPACHIJS: RomSetDesc = RomSetDesc {
    shortname: "donpachijs",
    parent: Some("donpachi"),
    bios: None,
    description: "DonPachi (Japan, Satsuei version)",
    year: "1995",
    manufacturer: "Cave (Atlus license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DONPACHIJS_REGIONS,
};

static DESC_DONPACHIKR: RomSetDesc = RomSetDesc {
    shortname: "donpachikr",
    parent: Some("donpachi"),
    bios: None,
    description: "DonPachi (Korea)",
    year: "1995",
    manufacturer: "Cave (Atlus license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DONPACHIKR_REGIONS,
};

static DESC_DONPACHIHK: RomSetDesc = RomSetDesc {
    shortname: "donpachihk",
    parent: Some("donpachi"),
    bios: None,
    description: "DonPachi (Hong Kong)",
    year: "1995",
    manufacturer: "Cave (Atlus license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DONPACHIHK_REGIONS,
};

static DESC_METMQSTR: RomSetDesc = RomSetDesc {
    shortname: "metmqstr",
    parent: None,
    bios: None,
    description: "Metamoqester (World)",
    year: "1995",
    manufacturer: "Banpresto / Pandorabox",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: METMQSTR_REGIONS,
};

static DESC_NMASTER: RomSetDesc = RomSetDesc {
    shortname: "nmaster",
    parent: Some("metmqstr"),
    bios: None,
    description: "Oni - The Ninja Master (Japan)",
    year: "1995",
    manufacturer: "Banpresto / Pandorabox",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: NMASTER_REGIONS,
};

static DESC_PLEGENDS: RomSetDesc = RomSetDesc {
    shortname: "plegends",
    parent: None,
    bios: None,
    description: "Gogetsuji Legends (US, Ver. 95.06.20)",
    year: "1995",
    manufacturer: "Atlus",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PLEGENDS_REGIONS,
};

static DESC_PLEGENDSJ: RomSetDesc = RomSetDesc {
    shortname: "plegendsj",
    parent: Some("plegends"),
    bios: None,
    description: "Gouketsuji Gaiden - Saikyou Densetsu (Japan, Ver. 95.06.20)",
    year: "1995",
    manufacturer: "Atlus",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PLEGENDSJ_REGIONS,
};

static DESC_SAILORMN: RomSetDesc = RomSetDesc {
    shortname: "sailormn",
    parent: None,
    bios: None,
    description: "Bishoujo Senshi Sailor Moon (Version 95/03/22B, Japan)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMN_REGIONS,
};

static DESC_SAILORMNU: RomSetDesc = RomSetDesc {
    shortname: "sailormnu",
    parent: Some("sailormn"),
    bios: None,
    description: "Pretty Soldier Sailor Moon (Version 95/03/22B, USA)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNU_REGIONS,
};

static DESC_SAILORMNK: RomSetDesc = RomSetDesc {
    shortname: "sailormnk",
    parent: Some("sailormn"),
    bios: None,
    description: "Pretty Soldier Sailor Moon (Version 95/03/22B, Korea)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNK_REGIONS,
};

static DESC_SAILORMNT: RomSetDesc = RomSetDesc {
    shortname: "sailormnt",
    parent: Some("sailormn"),
    bios: None,
    description: "Bishoujo Senshi Sailor Moon (Version 95/03/22B, Taiwan)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNT_REGIONS,
};

static DESC_SAILORMNH: RomSetDesc = RomSetDesc {
    shortname: "sailormnh",
    parent: Some("sailormn"),
    bios: None,
    description: "Bishoujo Senshi Sailor Moon (Version 95/03/22B, Hong Kong)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNH_REGIONS,
};

static DESC_SAILORMNNJ: RomSetDesc = RomSetDesc {
    shortname: "sailormnnj",
    parent: Some("sailormn"),
    bios: None,
    description: "Bishoujo Senshi Sailor Moon (Version 95/03/22, Japan)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNNJ_REGIONS,
};

static DESC_SAILORMNNU: RomSetDesc = RomSetDesc {
    shortname: "sailormnnu",
    parent: Some("sailormn"),
    bios: None,
    description: "Pretty Soldier Sailor Moon (Version 95/03/22, USA)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNNU_REGIONS,
};

static DESC_SAILORMNNK: RomSetDesc = RomSetDesc {
    shortname: "sailormnnk",
    parent: Some("sailormn"),
    bios: None,
    description: "Pretty Soldier Sailor Moon (Version 95/03/22, Korea)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNNK_REGIONS,
};

static DESC_SAILORMNNT: RomSetDesc = RomSetDesc {
    shortname: "sailormnnt",
    parent: Some("sailormn"),
    bios: None,
    description: "Bishoujo Senshi Sailor Moon (Version 95/03/22, Taiwan)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNNT_REGIONS,
};

static DESC_SAILORMNNH: RomSetDesc = RomSetDesc {
    shortname: "sailormnnh",
    parent: Some("sailormn"),
    bios: None,
    description: "Bishoujo Senshi Sailor Moon (Version 95/03/22, Hong Kong)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNNH_REGIONS,
};

static DESC_SAILORMNOJ: RomSetDesc = RomSetDesc {
    shortname: "sailormnoj",
    parent: Some("sailormn"),
    bios: None,
    description: "Bishoujo Senshi Sailor Moon (Version 95/03/21, Japan)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNOJ_REGIONS,
};

static DESC_SAILORMNOU: RomSetDesc = RomSetDesc {
    shortname: "sailormnou",
    parent: Some("sailormn"),
    bios: None,
    description: "Pretty Soldier Sailor Moon (Version 95/03/21, USA)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNOU_REGIONS,
};

static DESC_SAILORMNOK: RomSetDesc = RomSetDesc {
    shortname: "sailormnok",
    parent: Some("sailormn"),
    bios: None,
    description: "Pretty Soldier Sailor Moon (Version 95/03/21, Korea)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNOK_REGIONS,
};

static DESC_SAILORMNOT: RomSetDesc = RomSetDesc {
    shortname: "sailormnot",
    parent: Some("sailormn"),
    bios: None,
    description: "Bishoujo Senshi Sailor Moon (Version 95/03/21, Taiwan)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNOT_REGIONS,
};

static DESC_SAILORMNOH: RomSetDesc = RomSetDesc {
    shortname: "sailormnoh",
    parent: Some("sailormn"),
    bios: None,
    description: "Bishoujo Senshi Sailor Moon (Version 95/03/21, Hong Kong)",
    year: "1995",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SAILORMNOH_REGIONS,
};

static DESC_AGALLET: RomSetDesc = RomSetDesc {
    shortname: "agallet",
    parent: None,
    bios: None,
    description: "Air Gallet (Europe)",
    year: "1996",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: AGALLET_REGIONS,
};

static DESC_AGALLETU: RomSetDesc = RomSetDesc {
    shortname: "agalletu",
    parent: Some("agallet"),
    bios: None,
    description: "Air Gallet (USA)",
    year: "1996",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: AGALLETU_REGIONS,
};

static DESC_AGALLETJ: RomSetDesc = RomSetDesc {
    shortname: "agalletj",
    parent: Some("agallet"),
    bios: None,
    description: "Akuu Gallet (Japan)",
    year: "1996",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: AGALLETJ_REGIONS,
};

static DESC_AGALLETK: RomSetDesc = RomSetDesc {
    shortname: "agalletk",
    parent: Some("agallet"),
    bios: None,
    description: "Air Gallet (Korea)",
    year: "1996",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: AGALLETK_REGIONS,
};

static DESC_AGALLETT: RomSetDesc = RomSetDesc {
    shortname: "agallett",
    parent: Some("agallet"),
    bios: None,
    description: "Air Gallet (Taiwan)",
    year: "1996",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: AGALLETT_REGIONS,
};

static DESC_AGALLETH: RomSetDesc = RomSetDesc {
    shortname: "agalleth",
    parent: Some("agallet"),
    bios: None,
    description: "Air Gallet (Hong Kong)",
    year: "1996",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: AGALLETH_REGIONS,
};

static DESC_AGALLETA: RomSetDesc = RomSetDesc {
    shortname: "agalleta",
    parent: Some("agallet"),
    bios: None,
    description: "Air Gallet (older, Europe)",
    year: "1996",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: AGALLETA_REGIONS,
};

static DESC_AGALLETAU: RomSetDesc = RomSetDesc {
    shortname: "agalletau",
    parent: Some("agallet"),
    bios: None,
    description: "Air Gallet (older, USA)",
    year: "1996",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: AGALLETAU_REGIONS,
};

static DESC_AGALLETAJ: RomSetDesc = RomSetDesc {
    shortname: "agalletaj",
    parent: Some("agallet"),
    bios: None,
    description: "Akuu Gallet (older, Japan)",
    year: "1996",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: AGALLETAJ_REGIONS,
};

static DESC_AGALLETAK: RomSetDesc = RomSetDesc {
    shortname: "agalletak",
    parent: Some("agallet"),
    bios: None,
    description: "Air Gallet (older, Korea)",
    year: "1996",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: AGALLETAK_REGIONS,
};

static DESC_AGALLETAT: RomSetDesc = RomSetDesc {
    shortname: "agalletat",
    parent: Some("agallet"),
    bios: None,
    description: "Air Gallet (older, Taiwan)",
    year: "1996",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: AGALLETAT_REGIONS,
};

static DESC_AGALLETAH: RomSetDesc = RomSetDesc {
    shortname: "agalletah",
    parent: Some("agallet"),
    bios: None,
    description: "Air Gallet (older, Hong Kong)",
    year: "1996",
    manufacturer: "Gazelle (Banpresto license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: AGALLETAH_REGIONS,
};

static DESC_HOTDOGST: RomSetDesc = RomSetDesc {
    shortname: "hotdogst",
    parent: None,
    bios: None,
    description: "Hotdog Storm (Korea)",
    year: "1996",
    manufacturer: "Marble (Ace International license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: HOTDOGST_REGIONS,
};

static DESC_DDONPACH: RomSetDesc = RomSetDesc {
    shortname: "ddonpach",
    parent: None,
    bios: None,
    description: "DoDonPachi (World, 1997 2/ 5 Master Ver.)",
    year: "1997",
    manufacturer: "Cave (Atlus license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DDONPACH_REGIONS,
};

static DESC_DDONPACHJ: RomSetDesc = RomSetDesc {
    shortname: "ddonpachj",
    parent: Some("ddonpach"),
    bios: None,
    description: "DoDonPachi (Japan, 1997 2/ 5 Master Ver.)",
    year: "1997",
    manufacturer: "Cave (Atlus license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DDONPACHJ_REGIONS,
};

static DESC_DDONPACHA: RomSetDesc = RomSetDesc {
    shortname: "ddonpacha",
    parent: Some("ddonpach"),
    bios: None,
    description: "DoDonPachi (2012/02/12 Arrange Ver. 1.1) (hack)",
    year: "2012",
    manufacturer: "hack (trap15)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DDONPACHA_REGIONS,
};

static DESC_DFEVERON: RomSetDesc = RomSetDesc {
    shortname: "dfeveron",
    parent: Some("feversos"),
    bios: None,
    description: "Dangun Feveron (Japan, 98/09/17 VER.)",
    year: "1998",
    manufacturer: "Cave (Nihon System license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DFEVERON_REGIONS,
};

static DESC_FEVERSOS: RomSetDesc = RomSetDesc {
    shortname: "feversos",
    parent: None,
    bios: None,
    description: "Fever SOS (World, 98/09/25 VER)",
    year: "1998",
    manufacturer: "Cave (Nihon System license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: FEVERSOS_REGIONS,
};

static DESC_ESPRADE: RomSetDesc = RomSetDesc {
    shortname: "esprade",
    parent: None,
    bios: None,
    description: "ESP Ra.De. (World, 1998 4/22 International Ver.)",
    year: "1998",
    manufacturer: "Cave (Atlus license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ESPRADE_REGIONS,
};

static DESC_ESPRADEJ: RomSetDesc = RomSetDesc {
    shortname: "espradej",
    parent: Some("esprade"),
    bios: None,
    description: "ESP Ra.De. (Japan, 1998 4/21 Master Ver.)",
    year: "1998",
    manufacturer: "Cave (Atlus license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ESPRADEJ_REGIONS,
};

static DESC_ESPRADEJO: RomSetDesc = RomSetDesc {
    shortname: "espradejo",
    parent: Some("esprade"),
    bios: None,
    description: "ESP Ra.De. (Japan, 1998 4/14 Master Ver.)",
    year: "1998",
    manufacturer: "Cave (Atlus license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ESPRADEJO_REGIONS,
};

static DESC_UOPOKO: RomSetDesc = RomSetDesc {
    shortname: "uopoko",
    parent: None,
    bios: None,
    description: "Puzzle Uo Poko (World)",
    year: "1998",
    manufacturer: "Cave (Jaleco license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: UOPOKO_REGIONS,
};

static DESC_UOPOKOJ: RomSetDesc = RomSetDesc {
    shortname: "uopokoj",
    parent: Some("uopoko"),
    bios: None,
    description: "Puzzle Uo Poko (Japan)",
    year: "1998",
    manufacturer: "Cave (Jaleco license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: UOPOKOJ_REGIONS,
};

static DESC_GUWANGE: RomSetDesc = RomSetDesc {
    shortname: "guwange",
    parent: None,
    bios: None,
    description: "Guwange (Japan, 1999 6/24 Master Ver 16:55)",
    year: "1999",
    manufacturer: "Cave (Atlus license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: GUWANGE_REGIONS,
};

static DESC_GUWANGES: RomSetDesc = RomSetDesc {
    shortname: "guwanges",
    parent: Some("guwange"),
    bios: None,
    description: "Guwange (Japan, 2000 7/ 7 Special Ver 13:22)",
    year: "1999",
    manufacturer: "Cave (Atlus license)",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: GUWANGES_REGIONS,
};

static DESC_GAIA: RomSetDesc = RomSetDesc {
    shortname: "gaia",
    parent: None,
    bios: None,
    description: "Gaia Crusaders",
    year: "1999",
    manufacturer: "Noise Factory",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: GAIA_REGIONS,
};

static DESC_KOROKORO: RomSetDesc = RomSetDesc {
    shortname: "korokoro",
    parent: None,
    bios: None,
    description: "Koro Koro Quest (Japan)",
    year: "1999",
    manufacturer: "Takumi",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KOROKORO_REGIONS,
};

static DESC_CRUSHERM: RomSetDesc = RomSetDesc {
    shortname: "crusherm",
    parent: None,
    bios: None,
    description: "Crusher Makochan (Japan)",
    year: "1999",
    manufacturer: "Takumi",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CRUSHERM_REGIONS,
};

static DESC_TJUMPMAN: RomSetDesc = RomSetDesc {
    shortname: "tjumpman",
    parent: None,
    bios: None,
    description: "Tobikose! Jumpman",
    year: "1999",
    manufacturer: "Namco",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TJUMPMAN_REGIONS,
};

static DESC_THEROES: RomSetDesc = RomSetDesc {
    shortname: "theroes",
    parent: None,
    bios: None,
    description: "Thunder Heroes (set 1)",
    year: "2001",
    manufacturer: "Primetek Investments",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: THEROES_REGIONS,
};

static DESC_THEROESA: RomSetDesc = RomSetDesc {
    shortname: "theroesa",
    parent: Some("theroes"),
    bios: None,
    description: "Thunder Heroes (set 2)",
    year: "2001",
    manufacturer: "Primetek Investments",
    driver_id: "cave68k",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 57.5506,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: THEROESA_REGIONS,
};

static DESC_OHMYGOD: RomSetDesc = RomSetDesc {
    shortname: "ohmygod",
    parent: None,
    bios: None,
    description: "Oh My God! (Japan)",
    year: "1993",
    manufacturer: "Atlus",
    driver_id: "atlus_ohmygod",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: OHMYGOD_REGIONS,
};

static DESC_NANAME: RomSetDesc = RomSetDesc {
    shortname: "naname",
    parent: None,
    bios: None,
    description: "Naname de Magic! (Japan)",
    year: "1994",
    manufacturer: "Atlus",
    driver_id: "atlus_ohmygod",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: NANAME_REGIONS,
};

static DESC_PATAPATA: RomSetDesc = RomSetDesc {
    shortname: "patapata",
    parent: None,
    bios: None,
    description: "Pata Pata Panic",
    year: "1993",
    manufacturer: "Atlus",
    driver_id: "atlus_patapata",
    screen: ScreenSpec {
        width: 480,
        height: 352,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PATAPATA_REGIONS,
};

/// All Cave 1st-Gen 68000 and Atlus 68000 ROM set descriptors.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &DESC_PWRINST2,
    &DESC_PWRINST2A,
    &DESC_PWRINST2J,
    &DESC_MAZINGER,
    &DESC_MAZINGERJ,
    &DESC_DONPACHI,
    &DESC_DONPACHIJ,
    &DESC_DONPACHIJS,
    &DESC_DONPACHIKR,
    &DESC_DONPACHIHK,
    &DESC_METMQSTR,
    &DESC_NMASTER,
    &DESC_PLEGENDS,
    &DESC_PLEGENDSJ,
    &DESC_SAILORMN,
    &DESC_SAILORMNU,
    &DESC_SAILORMNK,
    &DESC_SAILORMNT,
    &DESC_SAILORMNH,
    &DESC_SAILORMNNJ,
    &DESC_SAILORMNNU,
    &DESC_SAILORMNNK,
    &DESC_SAILORMNNT,
    &DESC_SAILORMNNH,
    &DESC_SAILORMNOJ,
    &DESC_SAILORMNOU,
    &DESC_SAILORMNOK,
    &DESC_SAILORMNOT,
    &DESC_SAILORMNOH,
    &DESC_AGALLET,
    &DESC_AGALLETU,
    &DESC_AGALLETJ,
    &DESC_AGALLETK,
    &DESC_AGALLETT,
    &DESC_AGALLETH,
    &DESC_AGALLETA,
    &DESC_AGALLETAU,
    &DESC_AGALLETAJ,
    &DESC_AGALLETAK,
    &DESC_AGALLETAT,
    &DESC_AGALLETAH,
    &DESC_HOTDOGST,
    &DESC_DDONPACH,
    &DESC_DDONPACHJ,
    &DESC_DDONPACHA,
    &DESC_DFEVERON,
    &DESC_FEVERSOS,
    &DESC_ESPRADE,
    &DESC_ESPRADEJ,
    &DESC_ESPRADEJO,
    &DESC_UOPOKO,
    &DESC_UOPOKOJ,
    &DESC_GUWANGE,
    &DESC_GUWANGES,
    &DESC_GAIA,
    &DESC_KOROKORO,
    &DESC_CRUSHERM,
    &DESC_TJUMPMAN,
    &DESC_THEROES,
    &DESC_THEROESA,
    &DESC_OHMYGOD,
    &DESC_NANAME,
    &DESC_PATAPATA,
];
