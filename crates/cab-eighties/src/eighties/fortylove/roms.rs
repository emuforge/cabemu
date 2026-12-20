//! ROM sets, from MAME 0.289's `src/mame/taito/40love.cpp` (GPL-2.0+).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Forty-Love (World).
pub static FORTY_LOVE: RomSetDesc = RomSetDesc {
    shortname: "40love",
    parent: None,
    bios: None,
    description: "Forty-Love (World)",
    year: "1984",
    manufacturer: "Taito",
    driver_id: "40love",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x14000,
            0x00,
            &[
                rom("a30-19.ic1", 0x0, 0x2000, 0x7BACA598),
                rom("a30-20.ic2", 0x2000, 0x2000, 0xA7B4F2CC),
                rom("a30-21.ic3", 0x4000, 0x2000, 0x49A372E8),
                rom("a30-22.ic4", 0x6000, 0x2000, 0x0C06D2B3),
                rom("a30-23.ic5", 0x10000, 0x2000, 0x6DCD186E),
                rom("a30-24.ic6", 0x12000, 0x2000, 0x590C20C8),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("a30-08.u08", 0x0, 0x2000, 0x2FC42EE1),
                rom("a30-09.u09", 0x2000, 0x2000, 0x3A75ABCE),
                rom("a30-10.u10", 0x4000, 0x2000, 0x393C4B5B),
                rom("a30-11.u37", 0x6000, 0x2000, 0x11B2C6D2),
                rom("a30-12.u38", 0x8000, 0x2000, 0xF7AFD475),
                rom("a30-13.u39", 0xa000, 0x2000, 0xE806630F),
            ],
        ),
        region("bmcu:mcu", 0x800, 0x00, &[rom("a30-14", 0x0, 0x800, 0xC4690279)]),
        region(
            "gfx1",
            0x8000,
            0x00,
            &[
                rom("a30-25.u22", 0x0, 0x2000, 0x15E594CF),
                rom("a30-26.u23", 0x2000, 0x2000, 0x3A45A205),
                rom("a30-27.u24", 0x4000, 0x2000, 0x57C67F6F),
                rom("a30-28.u25", 0x6000, 0x2000, 0xD581D067),
            ],
        ),
        region(
            "gfx2",
            0x8000,
            0x00,
            &[
                rom("a30-29.u62", 0x0, 0x2000, 0x02DEAF40),
                rom("a30-30.u63", 0x2000, 0x2000, 0x439F3731),
                rom("a30-31.u64", 0x4000, 0x2000, 0x7ED70E81),
                rom("a30-32.u65", 0x6000, 0x2000, 0x0434655B),
            ],
        ),
        region(
            "proms",
            0x1000,
            0x00,
            &[
                rom("a30-15.u03", 0x0, 0x400, 0x55E38CC7),
                rom("a30-16.u01", 0x400, 0x400, 0x13997E20),
                rom("a30-17.u02", 0x800, 0x400, 0x5031F2F3),
                rom("a30-18.u13", 0xc00, 0x400, 0x78697C0F),
            ],
        ),
    ],
};

/// Field Day.
pub static FIELDDAY: RomSetDesc = RomSetDesc {
    shortname: "fieldday",
    parent: None,
    bios: None,
    description: "Field Day",
    year: "1984",
    manufacturer: "Taito",
    driver_id: "40love",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x14000,
            0x00,
            &[
                rom("a17_44.bin", 0x0, 0x2000, 0xD59812E1),
                rom("a17_45.bin", 0x2000, 0x2000, 0x828BFB9A),
                rom("a23_05.bin", 0x4000, 0x2000, 0x2670CAD3),
                rom("a23_06.bin", 0x6000, 0x2000, 0x737CE7DE),
                rom("a23_07.bin", 0x10000, 0x2000, 0xEE2FB306),
                rom("a23_08.bin", 0x12000, 0x2000, 0x1ED2F1AD),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("a17_24.bin", 0x0, 0x2000, 0x6BAC6B7F),
                rom("a17_25.bin", 0x2000, 0x2000, 0x570B90B1),
                rom("a17_26.bin", 0x4000, 0x2000, 0x7A8EA7F4),
                rom("a17_27.bin", 0x6000, 0x2000, 0xE10594D9),
                rom("a17_28.bin", 0x8000, 0x2000, 0x1A4D1DAE),
                rom("a17_29.bin", 0xa000, 0x2000, 0x3C540007),
            ],
        ),
        region("bmcu:mcu", 0x800, 0x00, &[rom("a17_14.bin", 0x0, 0x800, 0xA686894D)]),
        region(
            "gfx1",
            0x8000,
            0x00,
            &[
                rom("a17_36.bin", 0x0, 0x2000, 0xE3DD51F7),
                rom("a17_37.bin", 0x2000, 0x2000, 0x1623F71F),
                rom("a17_38.bin", 0x4000, 0x2000, 0xCA9F74DB),
                rom("a17_39.bin", 0x6000, 0x2000, 0xFB6C667C),
            ],
        ),
        region(
            "gfx2",
            0x8000,
            0x00,
            &[
                rom("a23_09.bin", 0x0, 0x2000, 0x1E430BE5),
                rom("a23_10.bin", 0x2000, 0x2000, 0xEE2E54F0),
                rom("a23_11.bin", 0x4000, 0x2000, 0x6D37F15C),
                rom("a23_12.bin", 0x6000, 0x2000, 0x86DA42D2),
            ],
        ),
        region(
            "proms",
            0x1000,
            0x00,
            &[
                rom("a17-15.10v", 0x0, 0x400, 0x9DF472B7),
                rom("a17-16.8v", 0x400, 0x400, 0x3BF1FF5F),
                rom("a17-17.9v", 0x800, 0x400, 0xC42AE956),
                rom("a17-18.23v", 0xc00, 0x400, 0x3023A1DA),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&FORTY_LOVE, &FIELDDAY];
