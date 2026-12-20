//! ROM sets, from MAME 0.289's `src/mame/taito/kikikai.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, Parts, ScreenSpec, region, rom};

/// KiKi KaiKai.
pub static KIKIKAI: RomSetDesc = RomSetDesc {
    shortname: "kikikai",
    parent: None,
    bios: None,
    description: "KiKi KaiKai",
    year: "1986",
    manufacturer: "Taito",
    driver_id: "kikikai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.185606,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x20000,
            0x00,
            &[
                rom("a85-17.h16", 0x0, 0x10000, 0xC141D5AB),
                rom("a85-16.h18", 0x10000, 0x10000, 0x4094D750),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("a85-11.f6", 0x0, 0x8000, 0xCC3539DB)]),
        region("mcu", 0x1000, 0x00, &[rom("a85-01_jph1020p.h8", 0x0, 0x1000, 0x01771197)]),
        region(
            "gfx1",
            0x40000,
            0x00,
            &[
                rom("a85-15.a1", 0x0, 0x10000, 0xAEBC8C32),
                rom("a85-14.a3", 0x10000, 0x10000, 0xA9DF0453),
                rom("a85-13.a4", 0x20000, 0x10000, 0x3EEAF878),
                rom("a85-12.a6", 0x30000, 0x10000, 0x91E58067),
            ],
        ),
        region(
            "proms",
            0x300,
            0x00,
            &[
                rom("a85-08.g15", 0x0, 0x100, 0xD15F61A8),
                rom("a85-10.g12", 0x100, 0x100, 0x8FC3FA86),
                rom("a85-09.g14", 0x200, 0x100, 0xB931C94D),
            ],
        ),
    ],
};

/// Kick and Run (World).
pub static KICKNRUN: RomSetDesc = RomSetDesc {
    shortname: "kicknrun",
    parent: None,
    bios: None,
    description: "Kick and Run (World)",
    year: "1986",
    manufacturer: "Taito",
    driver_id: "kikikai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.185606,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x20000,
            0x00,
            &[
                rom("a87-08.h16", 0x0, 0x10000, 0x715E1B04),
                rom("a87-07.h18", 0x10000, 0x10000, 0x6CB6EBFE),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("a87-06.f6", 0x0, 0x8000, 0x1625B587)]),
        region("mcu", 0x1000, 0x00, &[rom("a87-01_jph1021p.h8", 0x0, 0x1000, 0x9451E880)]),
        region("sub", 0x10000, 0x00, &[rom("a87-09-1", 0x0, 0x4000, 0x6A2AD32F)]),
        region(
            "gfx1",
            0x30000,
            0x00,
            &[
                rom("a87-05.a1", 0x0, 0x10000, 0x4EEE3A8A),
                rom("a87-04.a3", 0x10000, 0x8000, 0x8B438D20),
                rom("a87-03.a4", 0x18000, 0x10000, 0xF42E8A88),
                rom("a87-02.a6", 0x28000, 0x8000, 0x64F1A85F),
            ],
        ),
        region(
            "proms",
            0x300,
            0x00,
            &[
                rom("a87-10.g15", 0x0, 0x100, 0xBE6EB1F0),
                rom("a87-12.g12", 0x100, 0x100, 0x3E953444),
                rom("a87-11.g14", 0x200, 0x100, 0x14F6C28D),
            ],
        ),
    ],
};

/// Where the parts of [`KIKIKAI`]'s `maincpu` chips sit.
pub static KIKIKAI_MAINCPU: Parts = Parts {
    size: 0x28000,
    fill: 0x00,
    parts: &[(0x0, 0x0, 0x8000), (0x18000, 0x8000, 0x8000), (0x8000, 0x10000, 0x10000)],
};

/// Where the parts of [`KICKNRUN`]'s `maincpu` chips sit.
pub static KICKNRUN_MAINCPU: Parts = Parts {
    size: 0x28000,
    fill: 0x00,
    parts: &[(0x0, 0x0, 0x8000), (0x18000, 0x8000, 0x8000), (0x8000, 0x10000, 0x10000)],
};

/// Where the parts of [`KICKNRUN`]'s `gfx1` chips sit.
pub static KICKNRUN_GFX1: Parts = Parts {
    size: 0x40000,
    fill: 0x00,
    parts: &[
        (0x8000, 0x0, 0x8000),
        (0x0, 0x8000, 0x8000),
        (0x10000, 0x10000, 0x8000),
        (0x18000, 0x10000, 0x8000),
        (0x28000, 0x18000, 0x8000),
        (0x20000, 0x20000, 0x8000),
        (0x30000, 0x28000, 0x8000),
        (0x38000, 0x28000, 0x8000),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&KIKIKAI, &KICKNRUN];
