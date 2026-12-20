//! Victory ROM sets, from MAME 0.289's `src/mame/exidy/victory.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Victory.
pub static VICTORY: RomSetDesc = RomSetDesc {
    shortname: "victory",
    parent: None,
    bios: None,
    description: "Victory",
    year: "1982",
    manufacturer: "Exidy",
    driver_id: "victory",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 59.996811,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 4,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("vic3.j2", 0x0, 0x1000, 0x4B614440),
                rom("vic3.k2", 0x1000, 0x1000, 0x9F9EB12B),
                rom("vic3.kl2", 0x2000, 0x1000, 0xA0DB4BF9),
                rom("vic3.l2", 0x3000, 0x1000, 0x69855B46),
                rom("vic3.m2", 0x4000, 0x1000, 0x1DDBE9D4),
                rom("vic3.n2", 0x5000, 0x1000, 0xDBB53F1F),
                rom("vic3.p2", 0x6000, 0x1000, 0x9959E1C4),
                rom("vic3.t2", 0x7000, 0x1000, 0x8F1B997A),
                rom("vic3.j1", 0x8000, 0x1000, 0x27E9E87B),
                rom("vic3.k1", 0x9000, 0x1000, 0x418D9B80),
                rom("vic3.kl1", 0xa000, 0x1000, 0x2B7E626F),
                rom("vic3.l1", 0xb000, 0x1000, 0x7BB8E1F5),
            ],
        ),
        region(
            "soundbd:audiocpu",
            0x10000,
            0x00,
            &[
                rom("vic1.7bc", 0xc000, 0x1000, 0xD4927560),
                rom("vic1.7c", 0xd000, 0x1000, 0x059EFAB5),
                rom("vic1.7d", 0xe000, 0x1000, 0x82C4767C),
                rom("vic1.7e", 0xf000, 0x1000, 0xA19BE034),
            ],
        ),
        region(
            "proms",
            0x1e0,
            0x00,
            &[
                rom("hsc17l", 0x0, 0x100, 0xB2C75DEE),
                rom("hsc13e", 0x100, 0x20, 0xA107C4F5),
                rom("hsc16a", 0x120, 0x20, 0x5F06AD26),
                rom("hsc19b", 0x140, 0x20, 0x86165F1E),
                rom("hsc19c", 0x160, 0x20, 0xFD27A57A),
                rom("hsc19d", 0x180, 0x20, 0x09C4DBF6),
                rom("hsc19e", 0x1a0, 0x20, 0xCE1464F4),
                rom("3j", 0x1c0, 0x20, 0x5FB6B158),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&VICTORY];
