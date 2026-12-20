//! Missile Command ROM sets, from MAME 0.289's `src/mame/atari/missile.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Missile Command (rev 3, A035467-02/04 PCBs).
pub static MISSILE: RomSetDesc = RomSetDesc {
    shortname: "missile",
    parent: None,
    bios: None,
    description: "Missile Command (rev 3, A035467-02/04 PCBs)",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "missile",
    screen: ScreenSpec {
        width: 256,
        height: 231,
        refresh_hz: 61.035156,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x8000,
            0x00,
            &[
                rom("035820-02.h1", 0x5000, 0x800, 0x7A62CE6A),
                rom("035821-02.jk1", 0x5800, 0x800, 0xDF3BD57F),
                rom("035822-03e.kl1", 0x6000, 0x800, 0x1A2F599A),
                rom("035823-02.lm1", 0x6800, 0x800, 0x82E552BB),
                rom("035824-02.np1", 0x7000, 0x800, 0x606E42E0),
                rom("035825-02.r1", 0x7800, 0x800, 0xF752EAEB),
            ],
        ),
        region("proms", 0x20, 0x00, &[rom("035826-01.l6", 0x0, 0x20, 0x86A22140)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&MISSILE];
