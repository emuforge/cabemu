//! ROM sets, from MAME 0.289's `src/mame/namco/tceptor.cpp` (BSD-3-Clause).

use cab_rom::{RomEntry, RomFlags, RomSetDesc};

use crate::eighties::common::roms::{Orientation, Parts, ScreenSpec, region, rom};

/// Thunder Ceptor.
pub static TCEPTOR: RomSetDesc = RomSetDesc {
    shortname: "tceptor",
    parent: None,
    bios: None,
    description: "Thunder Ceptor",
    year: "1986",
    manufacturer: "Namco",
    driver_id: "tceptor",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.606060,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 4,
    uses_pointer: false,
    uses_analog: true,
    regions: &[
        region("maincpu", 0x10000, 0x00, &[rom("tc1-1.10f", 0x8000, 0x8000, 0x4C6B063E)]),
        region("audiocpu1", 0x10000, 0x00, &[rom("tc1-21.1m", 0x8000, 0x8000, 0x2D0B2FA8)]),
        region("audiocpu2", 0x10000, 0x00, &[rom("tc1-22.3m", 0x8000, 0x8000, 0x9F5A3E98)]),
        region(
            "sub",
            0x110000,
            0x00,
            &[
                RomEntry { flags: RomFlags::SKIP_1, ..rom("tc1-4.8c", 0x0, 0x8000, 0xAE98B673) },
                RomEntry { flags: RomFlags::SKIP_1, ..rom("tc1-3.10c", 0x1, 0x8000, 0x779A4B25) },
            ],
        ),
        region("mcu", 0x1000, 0x00, &[rom("cus60-60a1.mcu", 0x0, 0x1000, 0x076EA82A)]),
        region("mcusub", 0x4000, 0x00, &[rom("tc1-2.3a", 0x0, 0x4000, 0xB6DEF610)]),
        region("txtiles", 0x2000, 0x00, &[rom("tc1-18.6b", 0x0, 0x2000, 0x662B5650)]),
        region(
            "bgtiles",
            0x10000,
            0x00,
            &[
                rom("tc1-20.10e", 0x0, 0x8000, 0x3E5054B7),
                rom("tc1-19.10d", 0x8000, 0x4000, 0x7406E6E7),
            ],
        ),
        region(
            "spr16tiles",
            0x10000,
            0x00,
            &[
                rom("tc1-16.8t", 0x0, 0x8000, 0x7C72BE33),
                rom("tc1-15.10t", 0x8000, 0x8000, 0x51268075),
            ],
        ),
        region(
            "spr32tiles",
            0x50000,
            0x00,
            &[
                rom("tc1-8.8m", 0x0, 0x10000, 0x192A1F1F),
                rom("tc1-10.8p", 0x10000, 0x8000, 0x7876BCEF),
                rom("tc1-12.8r", 0x18000, 0x8000, 0xE8F55842),
                rom("tc1-14.8s", 0x20000, 0x8000, 0x723ACF62),
                rom("tc1-7.10m", 0x28000, 0x10000, 0x828C80D5),
                rom("tc1-9.10p", 0x38000, 0x8000, 0x145CF59B),
                rom("tc1-11.10r", 0x40000, 0x8000, 0xAD7C6C7E),
                rom("tc1-13.10s", 0x48000, 0x8000, 0xE67CEF29),
            ],
        ),
        region(
            "proms",
            0x3500,
            0x00,
            &[
                rom("tc1-3.1k", 0x0, 0x400, 0xFD2FCB57),
                rom("tc1-1.1h", 0x400, 0x400, 0x0241CF67),
                rom("tc1-2.1j", 0x800, 0x400, 0xEA9EB3DA),
                rom("tc1-5.6a", 0xc00, 0x400, 0xAFA8EDA8),
                rom("tc1-6.7s", 0x1000, 0x400, 0x72707677),
                rom("tc1-4.2e", 0x1400, 0x100, 0xA4E73D53),
                rom("tc1-17.7k", 0x1500, 0x2000, 0x90DB1BF6),
            ],
        ),
    ],
};

/// Where the parts of [`TCEPTOR`]'s `spr32tiles` chips sit.
pub static TCEPTOR_SPR32TILES: Parts = Parts {
    size: 0x80000,
    fill: 0x00,
    parts: &[
        (0x0, 0x0, 0x10000),
        (0x10000, 0x10000, 0x8000),
        (0x18000, 0x10000, 0x8000),
        (0x20000, 0x18000, 0x8000),
        (0x28000, 0x18000, 0x8000),
        (0x30000, 0x20000, 0x8000),
        (0x38000, 0x20000, 0x8000),
        (0x40000, 0x28000, 0x10000),
        (0x50000, 0x38000, 0x8000),
        (0x58000, 0x38000, 0x8000),
        (0x60000, 0x40000, 0x8000),
        (0x68000, 0x40000, 0x8000),
        (0x70000, 0x48000, 0x8000),
        (0x78000, 0x48000, 0x8000),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&TCEPTOR];
