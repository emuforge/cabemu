//! ROM sets, from MAME 0.289's `src/mame/sanritsu/appoooh.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, Parts, ScreenSpec, region, rom};

/// Appoooh.
pub static APPOOOH: RomSetDesc = RomSetDesc {
    shortname: "appoooh",
    parent: None,
    bios: None,
    description: "Appoooh",
    year: "1984",
    manufacturer: "Sanritsu / Sega",
    driver_id: "appoooh",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x14000,
            0x00,
            &[
                rom("epr-5906.bin", 0x0, 0x2000, 0xFFFAE7FE),
                rom("epr-5907.bin", 0x2000, 0x2000, 0x57696CD6),
                rom("epr-5908.bin", 0x4000, 0x2000, 0x4537CDDC),
                rom("epr-5909.bin", 0x6000, 0x2000, 0xCF82718D),
                rom("epr-5910.bin", 0x8000, 0x2000, 0x312636DA),
                rom("epr-5911.bin", 0xa000, 0x2000, 0x0BC2ACAA),
                rom("epr-5913.bin", 0xc000, 0x2000, 0xF5A0E6A7),
                rom("epr-5912.bin", 0x10000, 0x2000, 0x3C3915AB),
                rom("epr-5914.bin", 0x12000, 0x2000, 0x58792D4A),
            ],
        ),
        region(
            "gfx1",
            0xc000,
            0x00,
            &[
                rom("epr-5895.bin", 0x0, 0x4000, 0x4B0D4294),
                rom("epr-5896.bin", 0x4000, 0x4000, 0x7BC84D75),
                rom("epr-5897.bin", 0x8000, 0x4000, 0x745F3FFA),
            ],
        ),
        region(
            "gfx2",
            0xc000,
            0x00,
            &[
                rom("epr-5898.bin", 0x0, 0x4000, 0xCF01644D),
                rom("epr-5899.bin", 0x4000, 0x4000, 0x885AD636),
                rom("epr-5900.bin", 0x8000, 0x4000, 0xA8ED13F3),
            ],
        ),
        region(
            "proms",
            0x220,
            0x00,
            &[
                rom("pr5921.prm", 0x0, 0x20, 0xF2437229),
                rom("pr5922.prm", 0x20, 0x100, 0x85C542BF),
                rom("pr5923.prm", 0x120, 0x100, 0x16ACBD53),
            ],
        ),
        region(
            "adpcm",
            0x10000,
            0x00,
            &[
                rom("epr-5901.bin", 0x0, 0x2000, 0x170A10A4),
                rom("epr-5902.bin", 0x2000, 0x2000, 0xF6981640),
                rom("epr-5903.bin", 0x4000, 0x2000, 0x0439DF50),
                rom("epr-5904.bin", 0x6000, 0x2000, 0x9988F2AE),
                rom("epr-5905.bin", 0x8000, 0x2000, 0xFB5CD70E),
            ],
        ),
    ],
};

/// Robo Wres 2001.
pub static ROBOWRES: RomSetDesc = RomSetDesc {
    shortname: "robowres",
    parent: None,
    bios: None,
    description: "Robo Wres 2001",
    year: "1986",
    manufacturer: "Sanritsu / Sega",
    driver_id: "appoooh",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x18000,
            0x00,
            &[
                rom("epr-7540.13d", 0x0, 0x8000, 0xA2A54237),
                rom("epr-7541.14d", 0x8000, 0x8000, 0xCBF7D1A8),
                rom("epr-7542.15d", 0x10000, 0x8000, 0x3475FBD4),
            ],
        ),
        region(
            "gfx1",
            0x18000,
            0x00,
            &[
                rom("epr-7544.7h", 0x0, 0x8000, 0x07B846CE),
                rom("epr-7545.6h", 0x8000, 0x8000, 0xE99897BE),
                rom("epr-7546.5h", 0x10000, 0x8000, 0x1559235A),
            ],
        ),
        region(
            "gfx2",
            0x18000,
            0x00,
            &[
                rom("epr-7547.7d", 0x0, 0x8000, 0xB87AD4A4),
                rom("epr-7548.6d", 0x8000, 0x8000, 0x8B9C75B3),
                rom("epr-7549.5d", 0x10000, 0x8000, 0xF640AFBB),
            ],
        ),
        region(
            "proms",
            0x220,
            0x00,
            &[
                rom("pr7571.10a", 0x0, 0x20, 0xE82C6D5C),
                rom("pr7572.7f", 0x20, 0x100, 0x2B083D0C),
                rom("pr7573.7g", 0x120, 0x100, 0x2B083D0C),
            ],
        ),
        region("adpcm", 0x10000, 0x00, &[rom("epr-7543.12b", 0x0, 0x8000, 0x4D108C49)]),
    ],
};

/// Where the parts of [`ROBOWRES`]'s `maincpu` chips sit.
pub static ROBOWRES_MAINCPU: Parts = Parts {
    size: 0x1c000,
    fill: 0x00,
    parts: &[
        (0x0, 0x0, 0x8000),
        (0x8000, 0x8000, 0x6000),
        (0x10000, 0xe000, 0x2000),
        (0x14000, 0x10000, 0x8000),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&APPOOOH, &ROBOWRES];
