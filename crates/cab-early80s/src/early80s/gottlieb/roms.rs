//! Gottlieb ROM sets, from MAME 0.289's `src/mame/gottlieb/gottlieb.cpp` (BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

const fn rom(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

const fn region(
    name: &'static str,
    total_size: usize,
    fill_byte: u8,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte, entries }
}

/// Q*bert (US set 1).
pub static QBERT: RomSetDesc = RomSetDesc {
    shortname: "qbert",
    parent: None,
    bios: None,
    description: "Q*bert (US set 1)",
    year: "1982",
    manufacturer: "Gottlieb",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("qb-rom2.bin", 0xa000, 0x2000, 0xFE434526),
                rom("qb-rom1.bin", 0xc000, 0x2000, 0x55635447),
                rom("qb-rom0.bin", 0xe000, 0x2000, 0x8E318641),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("qb-snd1.bin", 0x7000, 0x800, 0x15787C07),
                rom("qb-snd2.bin", 0x7800, 0x800, 0x58437508),
            ],
        ),
        region(
            "bgtiles",
            0x2000,
            0x00,
            &[
                rom("qb-bg0.bin", 0x0, 0x1000, 0x7A9BA824),
                rom("qb-bg1.bin", 0x1000, 0x1000, 0x22E5B891),
            ],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("qb-fg3.bin", 0x0, 0x2000, 0xDD436D3A),
                rom("qb-fg2.bin", 0x2000, 0x2000, 0xF69B9483),
                rom("qb-fg1.bin", 0x4000, 0x2000, 0x224E8356),
                rom("qb-fg0.bin", 0x6000, 0x2000, 0x2F695B85),
            ],
        ),
    ],
};

/// Faster, Harder, More Challenging Q*bert (prototype).
pub static SQBERT: RomSetDesc = RomSetDesc {
    shortname: "sqbert",
    parent: None,
    bios: None,
    description: "Faster, Harder, More Challenging Q*bert (prototype)",
    year: "1983",
    manufacturer: "Mylstar",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("qb-rom2.bin", 0xa000, 0x2000, 0x1E3D4038),
                rom("qb-rom1.bin", 0xc000, 0x2000, 0xEAF3076C),
                rom("qb-rom0.bin", 0xe000, 0x2000, 0x61260A7E),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("qb-snd1.bin", 0x7000, 0x800, 0x15787C07),
                rom("qb-snd2.bin", 0x7800, 0x800, 0x58437508),
            ],
        ),
        region(
            "bgtiles",
            0x2000,
            0x00,
            &[
                rom("qb-bg0.bin", 0x0, 0x1000, 0xC3118EEF),
                rom("qb-bg1.bin", 0x1000, 0x1000, 0x4F6D8075),
            ],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("qb-fg3.bin", 0x0, 0x2000, 0xEE595EDA),
                rom("qb-fg2.bin", 0x2000, 0x2000, 0x59884C78),
                rom("qb-fg1.bin", 0x4000, 0x2000, 0x2A60E3AD),
                rom("qb-fg0.bin", 0x6000, 0x2000, 0xB11AD9D8),
            ],
        ),
    ],
};

/// Q*bert's Qubes.
pub static QBERTQUB: RomSetDesc = RomSetDesc {
    shortname: "qbertqub",
    parent: None,
    bios: None,
    description: "Q*bert's Qubes",
    year: "1983",
    manufacturer: "Mylstar",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("qq-rom3.bin", 0x8000, 0x2000, 0xC4DBDCD7),
                rom("qq-rom2.bin", 0xa000, 0x2000, 0x21A6C6CC),
                rom("qq-rom1.bin", 0xc000, 0x2000, 0x63E6C43D),
                rom("qq-rom0.bin", 0xe000, 0x2000, 0x8DDBE438),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("qq-snd1.bin", 0x7000, 0x800, 0xE704B450),
                rom("qq-snd2.bin", 0x7800, 0x800, 0xC6A98BF8),
            ],
        ),
        region(
            "bgtiles",
            0x2000,
            0x00,
            &[
                rom("qq-bg0.bin", 0x0, 0x1000, 0x050BADDE),
                rom("qq-bg1.bin", 0x1000, 0x1000, 0x8875902F),
            ],
        ),
        region(
            "sprites",
            0x10000,
            0x00,
            &[
                rom("qq-fg3.bin", 0x0, 0x4000, 0x91A949CC),
                rom("qq-fg2.bin", 0x4000, 0x4000, 0x782D9431),
                rom("qq-fg1.bin", 0x8000, 0x4000, 0x71C3AC4C),
                rom("qq-fg0.bin", 0xc000, 0x4000, 0x6192853F),
            ],
        ),
    ],
};

/// Mad Planets.
pub static MPLANETS: RomSetDesc = RomSetDesc {
    shortname: "mplanets",
    parent: None,
    bios: None,
    description: "Mad Planets",
    year: "1983",
    manufacturer: "Gottlieb",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("rom4.c16", 0x6000, 0x2000, 0x5402077F),
                rom("rom3.c14-15", 0x8000, 0x2000, 0x5D18D740),
                rom("rom2.c13-14", 0xa000, 0x2000, 0x960C3BB1),
                rom("rom1.c12-13", 0xc000, 0x2000, 0xEB515F10),
                rom("rom0.c11-12", 0xe000, 0x2000, 0x74DE78AA),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[rom("snd1", 0x7000, 0x800, 0x453193A1), rom("snd2", 0x7800, 0x800, 0xF5FFC98F)],
        ),
        region(
            "bgtiles",
            0x2000,
            0x00,
            &[
                rom("bg0.e11-12", 0x0, 0x1000, 0x709AA24C),
                rom("bg1.e13", 0x1000, 0x1000, 0x4921E345),
            ],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("fg3.k7-8", 0x0, 0x2000, 0xC990B39F),
                rom("fg2.k6", 0x2000, 0x2000, 0x735E2522),
                rom("fg1.k5", 0x4000, 0x2000, 0x6456CC1C),
                rom("fg0.k4", 0x6000, 0x2000, 0xA920E325),
            ],
        ),
    ],
};

/// Krull.
pub static KRULL: RomSetDesc = RomSetDesc {
    shortname: "krull",
    parent: None,
    bios: None,
    description: "Krull",
    year: "1983",
    manufacturer: "Gottlieb",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("gv-105_ram_2.c7", 0x1000, 0x1000, 0x302FEADF),
                rom("gv-105_ram_4.c9-10", 0x2000, 0x1000, 0x79355A60),
                rom("gv-105_rom_4.c16", 0x6000, 0x2000, 0x2B696394),
                rom("gv-105_rom_3.c14-15", 0x8000, 0x2000, 0x14B0EE42),
                rom("gv-105_rom_2.c13-14", 0xa000, 0x2000, 0xB5FAD94A),
                rom("gv-105_rom_1.c12-13", 0xc000, 0x2000, 0x1AD956A3),
                rom("gv-105_rom_0.c11-12", 0xe000, 0x2000, 0xA466AFAE),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("snd1.bin", 0x6000, 0x1000, 0xDD2B30B4),
                rom("snd2.bin", 0x7000, 0x1000, 0x8CAB901B),
            ],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("gv-105_fg_3.k7-8", 0x0, 0x2000, 0x82D77A45),
                rom("gv-105_fg_2.k6", 0x2000, 0x2000, 0x25A24317),
                rom("gv-105_fg_1.k5", 0x4000, 0x2000, 0x7E3AD7B0),
                rom("gv-105_fg_0.k4", 0x6000, 0x2000, 0x7402DC19),
            ],
        ),
    ],
};

/// Curve Ball.
pub static CURVEBAL: RomSetDesc = RomSetDesc {
    shortname: "curvebal",
    parent: None,
    bios: None,
    description: "Curve Ball",
    year: "1984",
    manufacturer: "Mylstar",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("gv-134_rom_3.rom3_c14-15", 0x8000, 0x2000, 0x72AD4D45),
                rom("gv-134_rom_2.rom2_c13-14", 0xa000, 0x2000, 0xD46C3DB5),
                rom("gv-134_rom_1.rom1_c12-13", 0xc000, 0x2000, 0xEB1E08BD),
                rom("gv-134_rom_0.rom0_c11-12", 0xe000, 0x2000, 0x401FC7E3),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("yrom.sbd", 0x6000, 0x1000, 0x4C313D9B),
                rom("drom.sbd", 0x7000, 0x1000, 0xCECECE88),
            ],
        ),
        region(
            "bgtiles",
            0x2000,
            0x00,
            &[
                rom("gv-134_bg_0.bg0_e11-12", 0x0, 0x1000, 0xD666A179),
                rom("gv-134_bg_1.bg1_e13", 0x1000, 0x1000, 0x5E34FF4E),
            ],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("gv-134_fg_3.fg3_k7-8", 0x0, 0x2000, 0x9C9452FE),
                rom("gv-134_fg_2.fg2_k6", 0x2000, 0x2000, 0x065131AF),
                rom("gv-134_fg_1.fg1_k5", 0x4000, 0x2000, 0x1B7B7F94),
                rom("gv-134_fg_0.fg0_k4", 0x6000, 0x2000, 0xE3A8230E),
            ],
        ),
    ],
};

/// Insector (prototype).
pub static INSECTOR: RomSetDesc = RomSetDesc {
    shortname: "insector",
    parent: None,
    bios: None,
    description: "Insector (prototype)",
    year: "1982",
    manufacturer: "Gottlieb",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("rom3", 0x8000, 0x2000, 0x640881FD),
                rom("rom2", 0xa000, 0x2000, 0x456BC3F4),
                rom("rom1", 0xc000, 0x2000, 0x706962AF),
                rom("rom0", 0xe000, 0x2000, 0x31CEE24B),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("gv106s.bin", 0x7000, 0x1000, 0x25BCC8BC)]),
        region(
            "bgtiles",
            0x2000,
            0x00,
            &[rom("bg0", 0x0, 0x1000, 0x0DC2037E), rom("bg1", 0x1000, 0x1000, 0x3DD73B94)],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("fg3", 0x0, 0x2000, 0x9BBF5B6B),
                rom("fg2", 0x2000, 0x2000, 0x5ADF9986),
                rom("fg1", 0x4000, 0x2000, 0x4BB16111),
                rom("fg0", 0x6000, 0x2000, 0x965F6B76),
            ],
        ),
    ],
};

/// Tylz (prototype).
pub static TYLZ: RomSetDesc = RomSetDesc {
    shortname: "tylz",
    parent: None,
    bios: None,
    description: "Tylz (prototype)",
    year: "1982",
    manufacturer: "Mylstar",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("tylz.s4t", 0x8000, 0x2000, 0x28ED146D),
                rom("tylz.s4b", 0xa000, 0x2000, 0x18EE09F9),
                rom("tylz.r4", 0xc000, 0x2000, 0x657C3D2E),
                rom("tylz.n4", 0xe000, 0x2000, 0xB2A15510),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("tylz.f2", 0x7000, 0x1000, 0xEBCEDBA9)]),
        region(
            "bgtiles",
            0x2000,
            0x00,
            &[rom("tylz.m6", 0x0, 0x1000, 0x5E300B9B), rom("tylz.n6", 0x1000, 0x1000, 0xAF56292E)],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("tylz.f12", 0x6000, 0x2000, 0x6D2C5AD8),
                rom("tylz.g12", 0x4000, 0x2000, 0x1EB26E6F),
                rom("tylz.j12", 0x2000, 0x2000, 0xBC319067),
                rom("tylz.k12", 0x0, 0x2000, 0xFF62BC4B),
            ],
        ),
    ],
};

/// Argus (Gottlieb, prototype).
pub static ARGUSG: RomSetDesc = RomSetDesc {
    shortname: "argusg",
    parent: None,
    bios: None,
    description: "Argus (Gottlieb, prototype)",
    year: "1984",
    manufacturer: "Gottlieb",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("arg_ram2_2732.c7", 0x1000, 0x1000, 0x5D35B83E),
                rom("arg_ram4_2732.c9c10", 0x2000, 0x1000, 0x7180E823),
                rom("arg_rom4_2764.c16", 0x6000, 0x2000, 0x2F48BD78),
                rom("arg_rom3_2764.c14c15", 0x8000, 0x2000, 0x4DC2914C),
                rom("arg_rom2_2764.c13c14", 0xa000, 0x2000, 0xB5E9EE77),
                rom("arg_rom1_2764.c12c13", 0xc000, 0x2000, 0x733D3D44),
                rom("arg_rom0_2764.c11c12", 0xe000, 0x2000, 0xE1906355),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("arg_snd1_2716.u5", 0x7000, 0x800, 0x3A6CF455),
                rom("arg_snd2_2716.u6", 0x7800, 0x800, 0xDDF32040),
            ],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("arg_fg3_2764.k7k8", 0x0, 0x2000, 0xCDB6E25C),
                rom("arg_fg2_2764.k6", 0x2000, 0x2000, 0xF10AF1BE),
                rom("arg_fg1_2764.k5", 0x4000, 0x2000, 0x5ADD96E5),
                rom("arg_fg0_2764.k4", 0x6000, 0x2000, 0x5B7BD588),
            ],
        ),
    ],
};

/// Screw Loose (prototype).
pub static SCREWLOO: RomSetDesc = RomSetDesc {
    shortname: "screwloo",
    parent: None,
    bios: None,
    description: "Screw Loose (prototype)",
    year: "1983",
    manufacturer: "Mylstar",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("rom4", 0x6000, 0x2000, 0x744A2513),
                rom("rom3", 0x8000, 0x2000, 0xFFDE5B5D),
                rom("rom2", 0xa000, 0x2000, 0x97932B05),
                rom("rom1", 0xc000, 0x2000, 0x571B65CA),
                rom("rom0", 0xe000, 0x2000, 0x6447FE54),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("drom1", 0xc000, 0x2000, 0xAE965ADE)]),
        region("speechcpu", 0x10000, 0x00, &[rom("yrom1", 0xe000, 0x2000, 0x3719B0B5)]),
        region(
            "bgtiles",
            0x2000,
            0x00,
            &[rom("bg0", 0x0, 0x1000, 0x1FD5B649), rom("bg1", 0x1000, 0x1000, 0xC8DDB8BA)],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("fg3", 0x0, 0x2000, 0x97D4E63B),
                rom("fg2", 0x2000, 0x2000, 0xF76E56CA),
                rom("fg1", 0x4000, 0x2000, 0x698C395F),
                rom("fg0", 0x6000, 0x2000, 0xF23269FB),
            ],
        ),
    ],
};

/// The Three Stooges In Brides Is Brides (set 1).
pub static N3STOOGES: RomSetDesc = RomSetDesc {
    shortname: "3stooges",
    parent: None,
    bios: None,
    description: "The Three Stooges In Brides Is Brides (set 1)",
    year: "1984",
    manufacturer: "Mylstar",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Horizontal,
    },
    players: 3,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("gv113ram.4", 0x2000, 0x1000, 0x533BFF2A),
                rom("gv113rom.4", 0x6000, 0x2000, 0x8B6E52B8),
                rom("gv113rom.3", 0x8000, 0x2000, 0xB816D8C4),
                rom("gv113rom.2", 0xa000, 0x2000, 0xB45B2A79),
                rom("gv113rom.1", 0xc000, 0x2000, 0x34AB051E),
                rom("gv113rom.0", 0xe000, 0x2000, 0xAB124329),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("drom1", 0xc000, 0x2000, 0x87A9FA10)]),
        region(
            "speechcpu",
            0x10000,
            0x00,
            &[rom("yrom2", 0xc000, 0x2000, 0x90F9C940), rom("yrom1", 0xe000, 0x2000, 0x55F8AB30)],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("gv113fg3", 0x0, 0x2000, 0x28071212),
                rom("gv113fg2", 0x2000, 0x2000, 0x9FA3DFDE),
                rom("gv113fg1", 0x4000, 0x2000, 0xFB223854),
                rom("gv113fg0", 0x6000, 0x2000, 0x95762C53),
            ],
        ),
    ],
};

/// Video Vince and the Game Factory (prototype).
pub static VIDVINCE: RomSetDesc = RomSetDesc {
    shortname: "vidvince",
    parent: None,
    bios: None,
    description: "Video Vince and the Game Factory (prototype)",
    year: "1984",
    manufacturer: "Mylstar",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("gv132_ram4_2732.c9c10", 0x2000, 0x1000, 0x67A4927B),
                rom("gv132_rom4_2764.c16", 0x6000, 0x2000, 0x3C5F39F5),
                rom("gv132_rom3_2764.c14c15", 0x8000, 0x2000, 0x3983CB79),
                rom("gv132_rom2_2764.c13c14", 0xa000, 0x2000, 0x0F5EBAB9),
                rom("gv132_rom1_2764.c12c13", 0xc000, 0x2000, 0xA5BF40B7),
                rom("gv132_rom0_2764.c11c12", 0xe000, 0x2000, 0x2C02B598),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[rom("gv132_drom_snd_2764.k2", 0xc000, 0x2000, 0x18D9D72F)],
        ),
        region(
            "speechcpu",
            0x10000,
            0x00,
            &[
                rom("gv132_yrom2_snd_2764.k3", 0xc000, 0x2000, 0xFF59F618),
                rom("gv132_yrom1_snd_2764.n3", 0xe000, 0x2000, 0xBEFA4B97),
            ],
        ),
        region("bgtiles", 0x2000, 0x00, &[rom("gv132_bg0_2732.e11e12", 0x0, 0x1000, 0x1521BB4A)]),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("gv132_fg3_2764.k7k8", 0x0, 0x2000, 0x42A78A52),
                rom("gv132_fg2_2764.k6", 0x2000, 0x2000, 0x8AE428BA),
                rom("gv132_fg1_2764.k5", 0x4000, 0x2000, 0xEA423550),
                rom("gv132_fg0_2764.k4", 0x6000, 0x2000, 0x74C996A6),
            ],
        ),
    ],
};

/// Wiz Warz (prototype).
pub static WIZWARZ: RomSetDesc = RomSetDesc {
    shortname: "wizwarz",
    parent: None,
    bios: None,
    description: "Wiz Warz (prototype)",
    year: "1984",
    manufacturer: "Mylstar",
    driver_id: "gottlieb",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 61.419_027,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("gv110_rom4_2764.c16", 0x6000, 0x2000, 0xE4E6C29B),
                rom("gv110_rom3_2764.c14c15", 0x8000, 0x2000, 0xAA8E0FC4),
                rom("gv110_rom2_2764.c13c14", 0xa000, 0x2000, 0x16C7D8BA),
                rom("gv110_rom1_2764.c12c13", 0xc000, 0x2000, 0x358895B5),
                rom("gv110_rom0_2764.c11c12", 0xe000, 0x2000, 0xF7157E17),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[rom("gv110_drom1_snd_2732.k2", 0xd000, 0x1000, 0x05CA79DA)],
        ),
        region(
            "speechcpu",
            0x10000,
            0x00,
            &[rom("gv110_yrom1_snd_2732.n3", 0xf000, 0x1000, 0x1E3DE643)],
        ),
        region(
            "bgtiles",
            0x2000,
            0x00,
            &[
                rom("gv110_bg0_2732.e11e12", 0x0, 0x1000, 0x7437813C),
                rom("gv110_bg1_2732.e13", 0x1000, 0x1000, 0x70A54CC5),
            ],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("gv110_fg3_2764.k7k8", 0x0, 0x2000, 0xCE0C3E8B),
                rom("gv110_fg2_2764.k6", 0x2000, 0x2000, 0xE42A166F),
                rom("gv110_fg1_2764.k5", 0x4000, 0x2000, 0xB947CF84),
                rom("gv110_fg0_2764.k4", 0x6000, 0x2000, 0xF7BA0FCB),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &QBERT, &SQBERT, &QBERTQUB, &MPLANETS, &KRULL, &CURVEBAL, &INSECTOR, &TYLZ, &ARGUSG, &SCREWLOO,
    &N3STOOGES, &VIDVINCE, &WIZWARZ,
];
