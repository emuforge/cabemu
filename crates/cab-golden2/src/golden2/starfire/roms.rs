//! Star Fire ROM sets, from MAME 0.289's `src/mame/exidy/starfire.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Star Fire (set 1).
pub static STARFIRE: RomSetDesc = RomSetDesc {
    shortname: "starfire",
    parent: None,
    bios: None,
    description: "Star Fire (set 1)",
    year: "1979",
    manufacturer: "Exidy",
    driver_id: "starfire",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.824356,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("r1412-11.1a", 0x0, 0x800, 0x9990AF64),
                rom("r1413-11.2a", 0x800, 0x800, 0x6E17BA33),
                rom("r1414-11.1b", 0x1000, 0x800, 0x946175D0),
                rom("r1415-11.2b", 0x1800, 0x800, 0x67BE4275),
                rom("r1416-11.1c", 0x2000, 0x800, 0xC56B4E07),
                rom("r1417-11.2c", 0x2800, 0x800, 0xB4B9D3A7),
                rom("r1418-11.1d", 0x3000, 0x800, 0xFD52FFB5),
                rom("r1419-11.2d", 0x3800, 0x800, 0x51C69FE3),
                rom("r1420-11.1e", 0x4000, 0x800, 0x01994EC8),
                rom("r1421-11.2e", 0x4800, 0x800, 0xEF3D1B71),
                rom("r1422-11.1f", 0x5000, 0x800, 0xAF31DC39),
            ],
        ),
        region(
            "proms",
            0x40,
            0x00,
            &[rom("prom-1.7a", 0x0, 0x20, 0xAE1F4ACD), rom("prom-2.8a", 0x20, 0x20, 0x9B713924)],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&STARFIRE];
