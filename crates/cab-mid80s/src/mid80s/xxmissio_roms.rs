//! The ROM set of UPL's XX Mission, from `upl/xxmissio.cpp` (MAME 0.289, BSD-3-Clause, Uki).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::shared::roms::{half, region, rom, screen};

use super::xxmissio::{DRIVER_ID, RATE};

const ROT90: ScreenSpec = screen(512, 192, RATE, Orientation::Rotate90);

static XXMISSIO_REGIONS: &[RomRegionDesc] = &[
    region("maincpu", 0x10000, &[rom("xx1.4l", 0x8000, 0x86e0_7709, 0x0)]),
    region("sub", 0x10000, &[rom("xx2.4b", 0x4000, 0x13fa_7049, 0x0)]),
    region(
        "bankedroms",
        0x18000,
        &[
            rom("xx3.6a", 0x8000, 0x16fd_acab, 0x0),
            rom("xx4.6b", 0x8000, 0x274b_d4d2, 0x8000),
            rom("xx5.6d", 0x8000, 0xc5f3_5535, 0x10000),
        ],
    ),
    region(
        "chars_sprites",
        0x20000,
        &[
            half("xx6.8j", 0x8000, 0xdc95_4d01, 0x1),
            half("xx8.8f", 0x8000, 0xa958_7cc6, 0x0),
            half("xx7.8h", 0x8000, 0xabe9_cd68, 0x10001),
            half("xx9.8e", 0x8000, 0x854e_0e5f, 0x10000),
        ],
    ),
    region(
        "tiles",
        0x10000,
        &[half("xx10.4c", 0x8000, 0xd27d_7834, 0x0), half("xx11.4b", 0x8000, 0xd9dd_827c, 0x1)],
    ),
];
/// XX Mission.
pub static XXMISSIO: RomSetDesc = RomSetDesc {
    shortname: "xxmissio",
    parent: None,
    bios: None,
    description: "XX Mission",
    year: "1986",
    manufacturer: "UPL",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: XXMISSIO_REGIONS,
};
