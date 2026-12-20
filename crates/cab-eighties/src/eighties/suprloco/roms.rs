//! ROM sets, from MAME 0.289's `src/mame/sega/suprloco.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, Parts, ScreenSpec, region, rom};

/// Super Locomotive (Rev.A).
pub static SUPRLOCO: RomSetDesc = RomSetDesc {
    shortname: "suprloco",
    parent: None,
    bios: None,
    description: "Super Locomotive (Rev.A)",
    year: "1982",
    manufacturer: "Sega",
    driver_id: "suprloco",
    screen: ScreenSpec {
        width: 240,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0xc000,
            0x00,
            &[
                rom("epr-5226a.37", 0x0, 0x4000, 0x33B02368),
                rom("epr-5227a.15", 0x4000, 0x4000, 0xA5E67F50),
                rom("epr-5228.28", 0x8000, 0x4000, 0xA597828A),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("epr-5222.64", 0x0, 0x2000, 0x0AA57207)]),
        region(
            "chars",
            0xe000,
            0x00,
            &[
                rom("epr-5225.63", 0x0, 0x2000, 0xE571FE81),
                rom("epr-5224.62", 0x2000, 0x2000, 0x6130F93C),
                rom("epr-5223.61", 0x4000, 0x2000, 0x3B03004E),
            ],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("epr-5229.55", 0x0, 0x4000, 0xEE2D3ED3),
                rom("epr-5230.56", 0x4000, 0x2000, 0xF04A4B50),
            ],
        ),
        region(
            "proms",
            0x620,
            0x00,
            &[
                rom("pr-5220.100", 0x0, 0x200, 0x7B0C8CE5),
                rom("pr-5219.89", 0x200, 0x400, 0x1D4B02CB),
                rom("pr-5221.7", 0x600, 0x20, 0x89BA674F),
            ],
        ),
    ],
};

/// Where the parts of [`SUPRLOCO`]'s `proms` chips sit.
pub static SUPRLOCO_PROMS: Parts = Parts {
    size: 0x620,
    fill: 0x00,
    parts: &[
        (0x100, 0x0, 0x80),
        (0x0, 0x80, 0x80),
        (0x180, 0x100, 0x80),
        (0x80, 0x180, 0x80),
        (0x200, 0x200, 0x400),
        (0x600, 0x600, 0x20),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SUPRLOCO];
