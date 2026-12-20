//! ROM sets, from MAME 0.289's `src/mame/tecfri/sauro.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Sauro (set 1).
pub static SAURO: RomSetDesc = RomSetDesc {
    shortname: "sauro",
    parent: None,
    bios: None,
    description: "Sauro (set 1)",
    year: "1987",
    manufacturer: "Tecfri",
    driver_id: "sauro",
    screen: ScreenSpec {
        width: 240,
        height: 224,
        refresh_hz: 55.720000,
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
                rom("sauro-2.bin", 0x0, 0x8000, 0x2E356E2D),
                rom("sauro-1.bin", 0x8000, 0x8000, 0x95D03E5E),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("sauro-3.bin", 0x0, 0x8000, 0x0D501E1B)]),
        region(
            "bgtiles",
            0x10000,
            0x00,
            &[
                rom("sauro-6.bin", 0x0, 0x8000, 0x4B77CB0F),
                rom("sauro-7.bin", 0x8000, 0x8000, 0x187DA060),
            ],
        ),
        region(
            "fgtiles",
            0x10000,
            0x00,
            &[
                rom("sauro-4.bin", 0x0, 0x8000, 0x9B617CDA),
                rom("sauro-5.bin", 0x8000, 0x8000, 0xA6E2640D),
            ],
        ),
        region(
            "sprites",
            0x20000,
            0x00,
            &[
                rom("sauro-8.bin", 0x0, 0x8000, 0xE08B5D5E),
                rom("sauro-9.bin", 0x8000, 0x8000, 0x7C707195),
                rom("sauro-10.bin", 0x10000, 0x8000, 0xC93380D1),
                rom("sauro-11.bin", 0x18000, 0x8000, 0xF47982A8),
            ],
        ),
        region(
            "proms",
            0xc00,
            0x00,
            &[
                rom("82s137-3.bin", 0x0, 0x400, 0xD52C4CD0),
                rom("82s137-2.bin", 0x400, 0x400, 0xC3E96D5D),
                rom("82s137-1.bin", 0x800, 0x400, 0xBDFCF00C),
            ],
        ),
        region("speech", 0x10000, 0x00, &[rom("sp0256-al2.bin", 0x1000, 0x800, 0xB504AC15)]),
    ],
};

/// Tricky Doc (set 1).
pub static TRCKYDOC: RomSetDesc = RomSetDesc {
    shortname: "trckydoc",
    parent: None,
    bios: None,
    description: "Tricky Doc (set 1)",
    year: "1987",
    manufacturer: "Tecfri",
    driver_id: "sauro",
    screen: ScreenSpec {
        width: 240,
        height: 224,
        refresh_hz: 55.720000,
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
                rom("trckydoc.d9", 0x0, 0x8000, 0xC6242FC3),
                rom("trckydoc.b9", 0x8000, 0x8000, 0x8645C840),
            ],
        ),
        region(
            "bgtiles",
            0x10000,
            0x00,
            &[
                rom("trckydoc.e6", 0x0, 0x8000, 0xEC326392),
                rom("trckydoc.g6", 0x8000, 0x8000, 0x6A65C088),
            ],
        ),
        region(
            "sprites",
            0x10000,
            0x00,
            &[
                rom("trckydoc.h1", 0x0, 0x4000, 0x8B73CBF3),
                rom("trckydoc.e1", 0x4000, 0x4000, 0x841BE98E),
                rom("trckydoc.c1", 0x8000, 0x4000, 0x1D25574B),
                rom("trckydoc.a1", 0xc000, 0x4000, 0x436C59BA),
            ],
        ),
        region(
            "proms",
            0xc00,
            0x00,
            &[
                rom("tdclr3.prm", 0x0, 0x100, 0x671D0140),
                rom("tdclr2.prm", 0x400, 0x100, 0x874F9050),
                rom("tdclr1.prm", 0x800, 0x100, 0x57F127B0),
            ],
        ),
        region("user1", 0x200, 0x00, &[rom("tdprm.prm", 0x0, 0x200, 0x5261BC11)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SAURO, &TRCKYDOC];
