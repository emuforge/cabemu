//! Century's CVS ROM sets, from MAME 0.289's `src/mame/misc/cvs.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Hunchback (set 1).
pub static HUNCHBAK: RomSetDesc = RomSetDesc {
    shortname: "hunchbak",
    parent: None,
    bios: None,
    description: "Hunchback (set 1)",
    year: "1983",
    manufacturer: "Century Electronics",
    driver_id: "cvs",
    screen: ScreenSpec {
        width: 240,
        height: 248,
        refresh_hz: 50.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x8000,
            0x00,
            &[
                rom("hb-gp1.bin", 0x0, 0x1000, 0xAF801D54),
                rom("hb-gp2.bin", 0x1000, 0x1000, 0xB448CC8E),
                rom("hb-gp3.bin", 0x2000, 0x1000, 0x57C6EA7B),
                rom("hb-gp4.bin", 0x3000, 0x1000, 0x7F91287B),
                rom("hb-gp5.bin", 0x4000, 0x1000, 0x1DD5755C),
            ],
        ),
        region("audiocpu", 0x8000, 0x00, &[rom("6c.sdp1", 0x0, 0x1000, 0xF9BA2854)]),
        region("speechdata", 0x1000, 0x00, &[rom("8a.sp1", 0x0, 0x800, 0xED1CD201)]),
        region(
            "tiles",
            0x1800,
            0x00,
            &[
                rom("11a.cp1", 0x0, 0x800, 0xF256B047),
                rom("10a.cp2", 0x800, 0x800, 0xB870C64F),
                rom("9a.cp3", 0x1000, 0x800, 0x9A7DAB88),
            ],
        ),
        region("speechcpu", 0x8000, 0x00, &[rom("5b.bin", 0x0, 0x800, 0xF055A624)]),
        region(
            "proms",
            0x820,
            0x00,
            &[
                rom("82s185.10h", 0x0, 0x800, 0xC205BCA6),
                rom("82s123.10k", 0x800, 0x20, 0xB5221CEC),
            ],
        ),
    ],
};

/// Logger (Rev.3).
pub static LOGGER: RomSetDesc = RomSetDesc {
    shortname: "logger",
    parent: None,
    bios: None,
    description: "Logger (Rev.3)",
    year: "1982",
    manufacturer: "Century Electronics",
    driver_id: "cvs",
    screen: ScreenSpec {
        width: 240,
        height: 248,
        refresh_hz: 50.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x8000,
            0x00,
            &[
                rom("1clog3.gp1", 0x0, 0x1000, 0x0022B9ED),
                rom("2clog3.gp2", 0x1000, 0x1000, 0x23C5C8DC),
                rom("3clog3.gp3", 0x2000, 0x1000, 0xF9288F74),
                rom("4clog3.gp4", 0x3000, 0x1000, 0xE52EF7BF),
                rom("5clog3.gp5", 0x4000, 0x1000, 0x4EE04359),
            ],
        ),
        region("audiocpu", 0x8000, 0x00, &[rom("6clog3.sdp1", 0x0, 0x1000, 0x5AF8DA17)]),
        region("speechdata", 0x1000, 0x00, &[rom("8clog3.sp1", 0x0, 0x800, 0x74F67815)]),
        region(
            "tiles",
            0x1800,
            0x00,
            &[
                rom("11clog3.cp1", 0x0, 0x800, 0xE4EDE80E),
                rom("10clog3.cp2", 0x800, 0x800, 0xD3DE8E5B),
                rom("9clog3.cp3", 0x1000, 0x800, 0x9B8D1031),
            ],
        ),
        region("speechcpu", 0x8000, 0x00, &[rom("5b.bin", 0x0, 0x800, 0xF055A624)]),
        region(
            "proms",
            0x820,
            0x00,
            &[
                rom("82s185.10h", 0x0, 0x800, 0xC205BCA6),
                rom("82s123.10k", 0x800, 0x20, 0xB5221CEC),
            ],
        ),
    ],
};

/// Dazzler.
pub static DAZZLER: RomSetDesc = RomSetDesc {
    shortname: "dazzler",
    parent: None,
    bios: None,
    description: "Dazzler",
    year: "1982",
    manufacturer: "Century Electronics",
    driver_id: "cvs",
    screen: ScreenSpec {
        width: 240,
        height: 248,
        refresh_hz: 50.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x8000,
            0x00,
            &[
                rom("dz-gp1.bin", 0x0, 0x1000, 0x2C5D75DE),
                rom("dz-gp2.bin", 0x1000, 0x1000, 0xD0DB80D6),
                rom("dz-gp3.bin", 0x2000, 0x1000, 0xD5F07796),
                rom("dz-gp4.bin", 0x3000, 0x1000, 0x84E41A46),
                rom("dz-gp5.bin", 0x4000, 0x1000, 0x2AE59C41),
            ],
        ),
        region("audiocpu", 0x8000, 0x00, &[rom("dz-sdp1.bin", 0x0, 0x1000, 0x89847352)]),
        region("speechdata", 0x1000, 0x00, &[rom("dz-sp1.bin", 0x0, 0x800, 0x25DA1FC1)]),
        region(
            "tiles",
            0x1800,
            0x00,
            &[
                rom("dz-cp1.bin", 0x0, 0x800, 0x0A8A9034),
                rom("dz-cp2.bin", 0x800, 0x800, 0x3868DD82),
                rom("dz-cp3.bin", 0x1000, 0x800, 0x755D9ED2),
            ],
        ),
        region("speechcpu", 0x8000, 0x00, &[rom("5b.bin", 0x0, 0x800, 0xF055A624)]),
        region(
            "proms",
            0x820,
            0x00,
            &[
                rom("82s185.10h", 0x0, 0x800, 0xC205BCA6),
                rom("82s123.10k", 0x800, 0x20, 0xB5221CEC),
            ],
        ),
    ],
};

/// Gold Bug.
pub static GOLDBUG: RomSetDesc = RomSetDesc {
    shortname: "goldbug",
    parent: None,
    bios: None,
    description: "Gold Bug",
    year: "1982",
    manufacturer: "Century Electronics",
    driver_id: "cvs",
    screen: ScreenSpec {
        width: 240,
        height: 248,
        refresh_hz: 50.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x8000,
            0x00,
            &[
                rom("gb-gp1.bin", 0x0, 0x1000, 0x8DEB7761),
                rom("gb-gp2.bin", 0x1000, 0x1000, 0x135036C1),
                rom("gb-gp3.bin", 0x2000, 0x1000, 0xD48B1090),
                rom("gb-gp4.bin", 0x3000, 0x1000, 0xC8053205),
                rom("gb-gp5.bin", 0x4000, 0x1000, 0xECA17472),
            ],
        ),
        region("audiocpu", 0x8000, 0x00, &[rom("gb-sdp1.bin", 0x0, 0x1000, 0xC8A4B39D)]),
        region("speechdata", 0x1000, 0x00, &[rom("gb-sp1.bin", 0x0, 0x800, 0x5D0205C3)]),
        region(
            "tiles",
            0x1800,
            0x00,
            &[
                rom("gb-cp1.bin", 0x0, 0x800, 0x80E1AD5A),
                rom("gb-cp2.bin", 0x800, 0x800, 0x0A288B29),
                rom("gb-cp3.bin", 0x1000, 0x800, 0xE5BCF8CF),
            ],
        ),
        region("speechcpu", 0x8000, 0x00, &[rom("5b.bin", 0x0, 0x800, 0xF055A624)]),
        region(
            "proms",
            0x820,
            0x00,
            &[
                rom("82s185.10h", 0x0, 0x800, 0xC205BCA6),
                rom("82s123.10k", 0x800, 0x20, 0xB5221CEC),
            ],
        ),
    ],
};

/// Superbike.
pub static SUPERBIK: RomSetDesc = RomSetDesc {
    shortname: "superbik",
    parent: None,
    bios: None,
    description: "Superbike",
    year: "1983",
    manufacturer: "Century Electronics",
    driver_id: "cvs",
    screen: ScreenSpec {
        width: 240,
        height: 248,
        refresh_hz: 50.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x8000,
            0x00,
            &[
                rom("sb-gp1.bin", 0x0, 0x1000, 0xF0209700),
                rom("sb-gp2.bin", 0x1000, 0x1000, 0x1956D687),
                rom("sb-gp3.bin", 0x2000, 0x1000, 0xCEB27B75),
                rom("sb-gp4.bin", 0x3000, 0x1000, 0x430B70B3),
                rom("sb-gp5.bin", 0x4000, 0x1000, 0x013615A3),
            ],
        ),
        region("audiocpu", 0x8000, 0x00, &[rom("sb-sdp1.bin", 0x0, 0x800, 0xE977C090)]),
        region("speechdata", 0x1000, 0x00, &[rom("sb-sp1.bin", 0x0, 0x800, 0x0AEB9CCD)]),
        region(
            "tiles",
            0x1800,
            0x00,
            &[
                rom("sb-cp1.bin", 0x0, 0x800, 0x03BA7760),
                rom("sb-cp2.bin", 0x800, 0x800, 0x04DE69F2),
                rom("sb-cp3.bin", 0x1000, 0x800, 0xBB7D0B9A),
            ],
        ),
        region("speechcpu", 0x8000, 0x00, &[rom("5b.bin", 0x0, 0x800, 0xF055A624)]),
        region(
            "proms",
            0x820,
            0x00,
            &[
                rom("82s185.10h", 0x0, 0x800, 0xC205BCA6),
                rom("82s123.10k", 0x800, 0x20, 0xB5221CEC),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&HUNCHBAK, &LOGGER, &DAZZLER, &GOLDBUG, &SUPERBIK];
