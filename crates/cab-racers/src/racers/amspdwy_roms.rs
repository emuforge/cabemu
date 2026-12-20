//! ROM sets, from MAME 0.289's `src/mame/misc/amspdwy.cpp`.

use cab_rom::RomSetDesc;

use super::amspdwy::DRIVER_ID;
use super::roms::romset;

romset! { AMSPDWY, "amspdwy", None, "American Speedway (set 1)", "1987", "Enerdyne Technologies Inc.", DRIVER_ID, [256, 224, 60.0, Horizontal], 2, 1, false, true, {
    "maincpu", 0x10000, 0x00, [
        ["game5807.u33", 0x8000, 0x88233b59, 0x0, NONE]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["audi9463.u2", 0x8000, 0x61b0467e, 0x0, NONE]
    ];
    "tracks", 0x8000, 0x00, [
        ["trks6092.u34", 0x8000, 0x74a4e7b7, 0x0, NONE]
    ];
    "gfx1", 0x4000, 0x00, [
        ["hilo9b3c.5a", 0x1000, 0xf50f864c, 0x0, NONE]
        ["hihie12a.4a", 0x1000, 0x3d7497f3, 0x1000, NONE]
        ["lolo1d51.1a", 0x1000, 0x58701c1c, 0x2000, NONE]
        ["lohi4644.2a", 0x1000, 0xa1d802b1, 0x3000, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&AMSPDWY];
