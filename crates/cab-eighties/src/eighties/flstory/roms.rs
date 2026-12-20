//! ROM sets, from MAME 0.289's `src/mame/taito/flstory.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// The FairyLand Story.
pub static FLSTORY: RomSetDesc = RomSetDesc {
    shortname: "flstory",
    parent: None,
    bios: None,
    description: "The FairyLand Story",
    year: "1985",
    manufacturer: "Taito",
    driver_id: "flstory",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.871277,
        orientation: Orientation::Rotate180,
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
                rom("cpu-a45.15", 0x0, 0x4000, 0xF03FC969),
                rom("cpu-a45.16", 0x4000, 0x4000, 0x311AA82E),
                rom("cpu-a45.17", 0x8000, 0x4000, 0xA2B5D17D),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[rom("snd.22", 0x0, 0x2000, 0xD58B201D), rom("snd.23", 0x2000, 0x2000, 0x25E7FD9D)],
        ),
        region("bmcu:mcu", 0x800, 0x00, &[rom("a45-20.mcu", 0x0, 0x800, 0x7D2CDD9B)]),
        region(
            "tiles",
            0x20000,
            0x00,
            &[
                rom("vid-a45.18", 0x0, 0x4000, 0x6F08F69E),
                rom("vid-a45.06", 0x4000, 0x4000, 0xDC856A75),
                rom("vid-a45.08", 0x8000, 0x4000, 0xD0B028CA),
                rom("vid-a45.20", 0xc000, 0x4000, 0x1B0EDF34),
                rom("vid-a45.19", 0x10000, 0x4000, 0x2B572DC9),
                rom("vid-a45.07", 0x14000, 0x4000, 0xAA4B0762),
                rom("vid-a45.09", 0x18000, 0x4000, 0x8336BE58),
                rom("vid-a45.21", 0x1c000, 0x4000, 0xFC382BD1),
            ],
        ),
    ],
};

/// Onna Sanshirou - Typhoon Gal (rev 1).
pub static ONNA34RO: RomSetDesc = RomSetDesc {
    shortname: "onna34ro",
    parent: None,
    bios: None,
    description: "Onna Sanshirou - Typhoon Gal (rev 1)",
    year: "1985",
    manufacturer: "Taito",
    driver_id: "flstory",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.871277,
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
                rom("a52-01-1.40c", 0x0, 0x4000, 0xFFDDCB02),
                rom("a52-02-1.41c", 0x4000, 0x4000, 0xDA97150D),
                rom("a52-03-1.42c", 0x8000, 0x4000, 0xB9749A53),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("a52-12.08s", 0x0, 0x2000, 0x28F48096),
                rom("a52-13.09s", 0x2000, 0x2000, 0x4D3B16F3),
                rom("a52-14.10s", 0x4000, 0x2000, 0x90A6F4E8),
                rom("a52-15.37s", 0x6000, 0x2000, 0x5AFC21D0),
                rom("a52-16.38s", 0x8000, 0x2000, 0xCCF42AEE),
            ],
        ),
        region("bmcu:mcu", 0x800, 0x00, &[rom("a52_17.54c", 0x0, 0x800, 0x0AB2612E)]),
        region(
            "tiles",
            0x20000,
            0x00,
            &[
                rom("a52-04.11v", 0x0, 0x4000, 0x5B126294),
                rom("a52-06.10v", 0x4000, 0x4000, 0x78114721),
                rom("a52-08.09v", 0x8000, 0x4000, 0x4A293745),
                rom("a52-10.08v", 0xc000, 0x4000, 0x8BE7B4DB),
                rom("a52-05.35v", 0x10000, 0x4000, 0xA1A99588),
                rom("a52-07.34v", 0x14000, 0x4000, 0x0BF420F2),
                rom("a52-09.33v", 0x18000, 0x4000, 0x39C543B5),
                rom("a52-11.32v", 0x1c000, 0x4000, 0xD1DDA6B3),
            ],
        ),
    ],
};

/// Rumba Lumber (rev 1).
pub static RUMBA: RomSetDesc = RomSetDesc {
    shortname: "rumba",
    parent: None,
    bios: None,
    description: "Rumba Lumber (rev 1)",
    year: "1984",
    manufacturer: "Taito",
    driver_id: "flstory",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.871277,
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
                rom("a23_01-1.bin", 0x0, 0x4000, 0x4BEA6E18),
                rom("a23_02-1.bin", 0x4000, 0x4000, 0x08F98C6F),
                rom("a23_03-1.bin", 0x8000, 0x4000, 0xAB595427),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("a23_08-1.bin", 0x0, 0x2000, 0xA18EAE00),
                rom("a23_09.bin", 0x2000, 0x2000, 0xD0A101D3),
                rom("a23_10.bin", 0x4000, 0x2000, 0xF9447BD4),
            ],
        ),
        region("bmcu:mcu", 0x800, 0x00, &[rom("a23_11.bin", 0x0, 0x800, 0xFDDC99CE)]),
        region(
            "tiles",
            0x8000,
            0x00,
            &[
                rom("a23_07.bin", 0x2000, 0x2000, 0xC98FBEA6),
                rom("a23_06.bin", 0x0, 0x2000, 0xBF1E3A7F),
                rom("a23_05.bin", 0x6000, 0x2000, 0xB40DB231),
                rom("a23_04.bin", 0x4000, 0x2000, 0x1D4F001F),
            ],
        ),
    ],
};

/// Victorious Nine.
pub static VICTNINE: RomSetDesc = RomSetDesc {
    shortname: "victnine",
    parent: None,
    bios: None,
    description: "Victorious Nine",
    year: "1984",
    manufacturer: "Taito",
    driver_id: "flstory",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.871277,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("a16-19.1", 0x0, 0x2000, 0xDEB7C439),
                rom("a16-20.2", 0x2000, 0x2000, 0x60CDB6AE),
                rom("a16-21.3", 0x4000, 0x2000, 0x121BEA03),
                rom("a16-22.4", 0x6000, 0x2000, 0xB20E3027),
                rom("a16-23.5", 0x8000, 0x2000, 0x95FE9CB7),
                rom("a16-24.6", 0xa000, 0x2000, 0x32B5C155),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("a16-12.8", 0x0, 0x2000, 0x4B9BFF43),
                rom("a16-13.9", 0x2000, 0x2000, 0x355121B9),
                rom("a16-14.10", 0x4000, 0x2000, 0x0F33EF4D),
                rom("a16-15.37", 0x6000, 0x2000, 0xF91D63DC),
                rom("a16-16.38", 0x8000, 0x2000, 0x9395351B),
                rom("a16-17.39", 0xa000, 0x2000, 0x872270B3),
            ],
        ),
        region("bmcu:mcu", 0x800, 0x00, &[rom("a16-18.54", 0x0, 0x800, 0x5198EF59)]),
        region(
            "tiles",
            0x10000,
            0x00,
            &[
                rom("a16-06-1.7", 0x0, 0x2000, 0xB708134D),
                rom("a16-07-2.8", 0x2000, 0x2000, 0xCDAF7F83),
                rom("a16-10.90", 0x4000, 0x2000, 0xE8E42454),
                rom("a16-11-1.91", 0x6000, 0x2000, 0x1F766661),
                rom("a16-04.5", 0x8000, 0x2000, 0xB2FAE99F),
                rom("a16-05-1.6", 0xa000, 0x2000, 0x85DFBB6E),
                rom("a16-08.88", 0xc000, 0x2000, 0x1DDB6466),
                rom("a16-09-1.89", 0xe000, 0x2000, 0x23D4C43C),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&FLSTORY, &ONNA34RO, &RUMBA, &VICTNINE];
