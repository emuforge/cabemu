//! Berzerk, Frenzy and Moon War ROM sets, from MAME 0.289's `src/mame/stern/berzerk.cpp`
//! (BSD-3-Clause).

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

/// A ROM that the board has and the emulation does not use.
const fn extra(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { flags: RomFlags::OPTIONAL, ..rom(name, offset, size, crc32) }
}

/// Berzerk (revision RC31A).
pub static BERZERK: RomSetDesc = RomSetDesc {
    shortname: "berzerk",
    parent: None,
    bios: None,
    description: "Berzerk (revision RC31A)",
    year: "1980",
    manufacturer: "Stern Electronics",
    driver_id: "berzerk",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.637_405,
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
            0xff,
            &[
                rom("berzerk_rc31_1c.rom0.1c", 0x0, 0x800, 0xCA566DBC),
                rom("berzerk_rc31_1d.rom1.1d", 0x1000, 0x800, 0x7BA69FDE),
                rom("berzerk_rc31_3d.rom2.3d", 0x1800, 0x800, 0xA1D5248B),
                rom("berzerk_rc31_5d.rom3.5d", 0x2000, 0x800, 0xFCAEFA95),
                rom("berzerk_rc31_6d.rom4.6d", 0x2800, 0x800, 0x1E35B9A0),
                rom("berzerk_rc31a_5c.rom5.5c", 0x3000, 0x800, 0xE0FAB8F5),
            ],
        ),
        region(
            "speech",
            0x1000,
            0x00,
            &[
                rom("berzerk_r_vo_1c.1c", 0x0, 0x800, 0x2CFE825D),
                rom("berzerk_r_vo_2c.2c", 0x800, 0x800, 0xD2B6324E),
            ],
        ),
    ],
};

/// Frenzy (revision RA1).
pub static FRENZY: RomSetDesc = RomSetDesc {
    shortname: "frenzy",
    parent: None,
    bios: None,
    description: "Frenzy (revision RA1)",
    year: "1982",
    manufacturer: "Stern Electronics",
    driver_id: "berzerk",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.637_405,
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
                rom("frenzy_ra1_rom1.1d", 0x0, 0x1000, 0xABDD25B8),
                rom("frenzy_ra1_rom2.3d", 0x1000, 0x1000, 0x536E4AE8),
                rom("frenzy_ra1_rom3.5d", 0x2000, 0x1000, 0x3EB9BC9B),
                rom("frenzy_ra1_rom4.6d", 0x3000, 0x1000, 0xE1D3133C),
                rom("frenzy_ra1_rom5.5c", 0xc000, 0x1000, 0x5581A7B1),
            ],
        ),
        region(
            "speech",
            0x1000,
            0x00,
            &[
                rom("e169-1cvo.1c", 0x0, 0x800, 0x2CFE825D),
                rom("e169-2cvo.2c", 0x800, 0x800, 0xD2B6324E),
            ],
        ),
        region("proms", 0x20, 0x00, &[extra("frenzy_decoder_6ea1.6e", 0x0, 0x20, 0x4471CA5D)]),
    ],
};

/// Moon War (prototype on Frenzy hardware).
pub static MOONWARP: RomSetDesc = RomSetDesc {
    shortname: "moonwarp",
    parent: None,
    bios: None,
    description: "Moon War (prototype on Frenzy hardware)",
    year: "1981",
    manufacturer: "Stern Electronics",
    driver_id: "berzerk",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.637_405,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("1d.bin", 0x0, 0x1000, 0x75470634),
                rom("3d.bin", 0x1000, 0x1000, 0xA9D046DC),
                rom("5d.bin", 0x2000, 0x1000, 0xBF671737),
                rom("6d.bin", 0x3000, 0x1000, 0xCEF2D697),
                rom("5c.bin", 0xc000, 0x1000, 0xA3D551AB),
            ],
        ),
        region(
            "speech",
            0x1000,
            0x00,
            &[
                rom("moon_war_rv0_1c.1c", 0x0, 0x800, 0x9E9A653F),
                rom("moon_war_rv0_2c.2c", 0x800, 0x800, 0x73FD988D),
            ],
        ),
        region(
            "proms",
            0x20,
            0x00,
            &[extra("n82s123.6e", 0x0, 0x20, 0x4471CA5D), extra("prom.6e", 0x0, 0x20, 0x56BFFBA3)],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&BERZERK, &FRENZY, &MOONWARP];
