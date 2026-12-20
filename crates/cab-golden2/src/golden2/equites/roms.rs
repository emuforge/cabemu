//! Alpha Denshi's 68000 boards' ROM sets, from MAME 0.289's `src/mame/alpha/equites.cpp`, `src/mame/alpha/splendor.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{odd, region, rom};

/// Equites.
pub static EQUITES: RomSetDesc = RomSetDesc {
    shortname: "equites",
    parent: None,
    bios: None,
    description: "Equites",
    year: "1984",
    manufacturer: "Alpha Denshi Co.",
    driver_id: "equites",
    screen: ScreenSpec {
        width: 256,
        height: 208,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                odd("ep1", 0x1, 0x2000, 0x6A4FE5F7),
                odd("ep5", 0x0, 0x2000, 0x00FAA3EB),
                odd("epr-ep2.12d", 0x4001, 0x2000, 0x0C1BC2E7),
                odd("epr-ep6.12b", 0x4000, 0x2000, 0xBBED3DCC),
                odd("epr-ep3.10d", 0x8001, 0x2000, 0x5F2D059A),
                odd("epr-ep7.10b", 0x8000, 0x2000, 0xA8F6B8AA),
                odd("ep4", 0xc001, 0x2000, 0xB636E086),
                odd("ep8", 0xc000, 0x2000, 0xD7EE48B0),
            ],
        ),
        region(
            "sound_board:audiocpu",
            0x10000,
            0x00,
            &[
                rom("ev1.1m", 0x0, 0x2000, 0x43FAAF2E),
                rom("ev2.1l", 0x2000, 0x2000, 0x09E6702D),
                rom("ev3.1k", 0x4000, 0x2000, 0x10FF140B),
                rom("ev4.1h", 0x6000, 0x2000, 0xB7917264),
            ],
        ),
        region(
            "alpha_8201:mcu",
            0x2000,
            0x00,
            &[rom("alpha-8303_44801b42.bin", 0x0, 0x2000, 0x66ADCB37)],
        ),
        region("gfx1", 0x1000, 0x00, &[rom("ep9", 0x0, 0x1000, 0x0325BE11)]),
        region(
            "gfx2",
            0x10000,
            0x00,
            &[
                rom("eb5.7h", 0x0, 0x2000, 0xCBEF7DA5),
                rom("eb6.8h", 0x4000, 0x2000, 0x1E5E5475),
                rom("eb1.7f", 0x8000, 0x2000, 0x9A236583),
                rom("eb2.8f", 0xa000, 0x2000, 0xF0FB6355),
                rom("eb3.10f", 0xc000, 0x2000, 0xDBD0044B),
                rom("eb4.11f", 0xe000, 0x2000, 0xF8F8E600),
            ],
        ),
        region(
            "gfx3",
            0x10000,
            0x00,
            &[
                rom("es5.5h", 0x0, 0x2000, 0xD5B82E6A),
                rom("es6.4h", 0x4000, 0x2000, 0xCB4F5DA9),
                rom("es1.5f", 0x8000, 0x2000, 0xCF81A2CD),
                rom("es2.4f", 0xa000, 0x2000, 0xAE3111D8),
                rom("es3.2f", 0xc000, 0x2000, 0x3D44F815),
                rom("es4.1f", 0xe000, 0x2000, 0x16E6D18A),
            ],
        ),
        region(
            "proms",
            0x700,
            0x00,
            &[
                rom("bprom.3a", 0x0, 0x100, 0x2FCDF217),
                rom("bprom.1a", 0x100, 0x100, 0xD7E6CD1F),
                rom("bprom.2a", 0x200, 0x100, 0xE3D106E8),
                rom("bprom.6b", 0x300, 0x100, 0x6294CDDF),
                rom("bprom.7b", 0x400, 0x100, 0x6294CDDF),
                rom("bprom.9b", 0x500, 0x100, 0x6294CDDF),
                rom("bprom.10b", 0x600, 0x100, 0x6294CDDF),
            ],
        ),
        region("prom", 0x20, 0x00, &[rom("bprom.3h", 0x0, 0x20, 0x33B98466)]),
    ],
};

/// Bull Fighter.
pub static BULLFGTR: RomSetDesc = RomSetDesc {
    shortname: "bullfgtr",
    parent: None,
    bios: None,
    description: "Bull Fighter",
    year: "1984",
    manufacturer: "Alpha Denshi Co.",
    driver_id: "equites",
    screen: ScreenSpec {
        width: 256,
        height: 208,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                odd("hp1vr.bin", 0x1, 0x2000, 0xE5887586),
                odd("hp5vr.bin", 0x0, 0x2000, 0xB49FA09F),
                odd("hp2vr.bin", 0x4001, 0x2000, 0x845BDF28),
                odd("hp6vr.bin", 0x4000, 0x2000, 0x3DFADCF4),
                odd("hp3vr.bin", 0x8001, 0x2000, 0xD3A21F8A),
                odd("hp7vr.bin", 0x8000, 0x2000, 0x665CC015),
            ],
        ),
        region(
            "sound_board:audiocpu",
            0x10000,
            0x00,
            &[
                rom("hv1vr.bin", 0x0, 0x2000, 0x2A8E6FCF),
                rom("hv2vr.bin", 0x2000, 0x2000, 0x026E1533),
                rom("hv3vr.bin", 0x4000, 0x2000, 0x51EE751C),
                rom("hv4vr.bin", 0x6000, 0x2000, 0x62C7A25B),
            ],
        ),
        region(
            "alpha_8201:mcu",
            0x2000,
            0x00,
            &[rom("alpha-8303_44801b42.bin", 0x0, 0x2000, 0x66ADCB37)],
        ),
        region("gfx1", 0x1000, 0x00, &[rom("h.bin", 0x0, 0x1000, 0xC6894C9A)]),
        region(
            "gfx2",
            0x10000,
            0x00,
            &[
                rom("hb5vr.bin", 0x0, 0x2000, 0x6D05E9F2),
                rom("hb6vr.bin", 0x4000, 0x2000, 0x016340AE),
                rom("hb1vr.bin", 0x8000, 0x2000, 0x4352D069),
                rom("hb2vr.bin", 0xa000, 0x2000, 0x24EDFD7D),
                rom("hb3vr.bin", 0xc000, 0x2000, 0x4947114E),
                rom("hb4vr.bin", 0xe000, 0x2000, 0xFA296CB3),
            ],
        ),
        region(
            "gfx3",
            0x10000,
            0x00,
            &[
                rom("hs5vr.bin", 0x0, 0x2000, 0x48394389),
                rom("hs6vr.bin", 0x4000, 0x2000, 0x141409EC),
                rom("hs1vr.bin", 0x8000, 0x2000, 0x7C69B473),
                rom("hs2vr.bin", 0xa000, 0x2000, 0xC3DC713F),
                rom("hs3vr.bin", 0xc000, 0x2000, 0x883F93FD),
                rom("hs4vr.bin", 0xe000, 0x2000, 0x578ACE7B),
            ],
        ),
        region(
            "proms",
            0x700,
            0x00,
            &[
                rom("24s10n.a3", 0x0, 0x100, 0xE8A9D159),
                rom("24s10n.a1", 0x100, 0x100, 0x3956AF86),
                rom("24s10n.a2", 0x200, 0x100, 0xF50F8EC5),
                rom("24s10n.b6", 0x300, 0x100, 0x8835A069),
                rom("24s10n.b7", 0x400, 0x100, 0x8835A069),
                rom("24s10n.b9", 0x500, 0x100, 0x8835A069),
                rom("24s10n.b10", 0x600, 0x100, 0x8835A069),
            ],
        ),
        region("prom", 0x20, 0x00, &[rom("18s030.h3", 0x0, 0x20, 0x33B98466)]),
    ],
};

/// Splendor Blast (set 1).
pub static SPLNDRBT: RomSetDesc = RomSetDesc {
    shortname: "splndrbt",
    parent: None,
    bios: None,
    description: "Splendor Blast (set 1)",
    year: "1985",
    manufacturer: "Alpha Denshi Co.",
    driver_id: "equites",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 60.0,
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
                odd("1.16a", 0x1, 0x4000, 0x4BF4B047),
                odd("2.16c", 0x0, 0x4000, 0x27ACB656),
                odd("3.15a", 0x8001, 0x4000, 0x5B182189),
                odd("4.15c", 0x8000, 0x4000, 0xCDE99613),
            ],
        ),
        region(
            "sound_board:audiocpu",
            0x10000,
            0x00,
            &[
                rom("1_v.1m", 0x0, 0x2000, 0x1B3A6E42),
                rom("2_v.1l", 0x2000, 0x2000, 0x2A618C72),
                rom("3_v.1k", 0x4000, 0x2000, 0xBBEE5346),
                rom("4_v.1h", 0x6000, 0x2000, 0x10F45AF4),
            ],
        ),
        region(
            "alpha_8201:mcu",
            0x2000,
            0x00,
            &[rom("alpha-8303_44801b42.bin", 0x0, 0x2000, 0x66ADCB37)],
        ),
        region("gfx1", 0x2000, 0x00, &[rom("10.8c", 0x0, 0x2000, 0x501887D4)]),
        region(
            "gfx2",
            0x8000,
            0x00,
            &[rom("8.14m", 0x0, 0x4000, 0xC2C86621), rom("9.12m", 0x4000, 0x4000, 0x4F7DA6FF)],
        ),
        region(
            "gfx3",
            0x10000,
            0x00,
            &[
                rom("6.18n", 0x0, 0x4000, 0xAA72237F),
                rom("5.18m", 0x8000, 0x4000, 0x5F618B39),
                rom("7.17m", 0xc000, 0x4000, 0xABDD8483),
            ],
        ),
        region(
            "proms",
            0x500,
            0x00,
            &[
                rom("r.3a", 0x0, 0x100, 0xCA1F08CE),
                rom("g.1a", 0x100, 0x100, 0x66F89177),
                rom("b.2a", 0x200, 0x100, 0xD14318BC),
                rom("2.8k", 0x300, 0x100, 0xE1770AD3),
                rom("s5.15p", 0x400, 0x100, 0x7F6CF709),
            ],
        ),
        region("prom", 0x20, 0x00, &[rom("3h.bpr", 0x0, 0x20, 0x33B98466)]),
        region(
            "scale1",
            0x2100,
            0x00,
            &[rom("0.8h", 0x0, 0x2000, 0x12681FB5), rom("1.9j", 0x2000, 0x100, 0xF5B9B777)],
        ),
        region(
            "scale2",
            0x200,
            0x00,
            &[rom("4.7m", 0x0, 0x100, 0x12CBCD2C), rom("s3.8l", 0x100, 0x100, 0x1314B0B5)],
        ),
    ],
};

/// Splendor Blast II.
pub static SPLNDRBT2: RomSetDesc = RomSetDesc {
    shortname: "splndrbt2",
    parent: None,
    bios: None,
    description: "Splendor Blast II",
    year: "1985",
    manufacturer: "Alpha Denshi Co.",
    driver_id: "equites",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 60.0,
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
                odd("1.a16", 0x1, 0x4000, 0x0FD3121D),
                odd("2.c16", 0x0, 0x4000, 0x227D8A1B),
                odd("3.a15", 0x8001, 0x4000, 0x936F7CC9),
                odd("4.c15", 0x8000, 0x4000, 0x3FF7C7B5),
            ],
        ),
        region(
            "sound_board:audiocpu",
            0x10000,
            0x00,
            &[
                rom("s1.m1", 0x0, 0x2000, 0x045EAC1B),
                rom("s2.l1", 0x2000, 0x2000, 0x65A3D094),
                rom("s3.k1", 0x4000, 0x2000, 0x980D38BE),
                rom("s4.h1", 0x6000, 0x2000, 0x10F45AF4),
                rom("s5.f1", 0x8000, 0x2000, 0x0D76CAC0),
                rom("s6.e1", 0xa000, 0x2000, 0xBC65D469),
            ],
        ),
        region(
            "alpha_8201:mcu",
            0x2000,
            0x00,
            &[rom("alpha-8303_44801b42.bin", 0x0, 0x2000, 0x66ADCB37)],
        ),
        region("gfx1", 0x2000, 0x00, &[rom("5.b8", 0x0, 0x2000, 0x77A5DC55)]),
        region(
            "gfx2",
            0x8000,
            0x00,
            &[rom("8.m13", 0x0, 0x4000, 0xC2C86621), rom("9.m12", 0x4000, 0x4000, 0x4F7DA6FF)],
        ),
        region(
            "gfx3",
            0x10000,
            0x00,
            &[
                rom("8.n18", 0x0, 0x4000, 0x15B8277B),
                rom("5.m18", 0x8000, 0x4000, 0x5F618B39),
                rom("7.m17", 0xc000, 0x4000, 0xABDD8483),
            ],
        ),
        region(
            "proms",
            0x500,
            0x00,
            &[
                rom("r.3a", 0x0, 0x100, 0xCA1F08CE),
                rom("g.1a", 0x100, 0x100, 0x66F89177),
                rom("b.2a", 0x200, 0x100, 0xD14318BC),
                rom("2.8k", 0x300, 0x100, 0xE1770AD3),
                rom("s5.15p", 0x400, 0x100, 0x7F6CF709),
            ],
        ),
        region("prom", 0x20, 0x00, &[rom("3h.bpr", 0x0, 0x20, 0x33B98466)]),
        region(
            "scale1",
            0x2100,
            0x00,
            &[rom("0.h7", 0x0, 0x2000, 0x12681FB5), rom("1.9j", 0x2000, 0x100, 0xF5B9B777)],
        ),
        region(
            "scale2",
            0x200,
            0x00,
            &[rom("4.7m", 0x0, 0x100, 0x12CBCD2C), rom("s3.8l", 0x100, 0x100, 0x1314B0B5)],
        ),
    ],
};

/// High Voltage.
pub static HVOLTAGE: RomSetDesc = RomSetDesc {
    shortname: "hvoltage",
    parent: None,
    bios: None,
    description: "High Voltage",
    year: "1985",
    manufacturer: "Alpha Denshi Co.",
    driver_id: "equites",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 60.0,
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
                odd("1.16a", 0x1, 0x4000, 0x82606E3B),
                odd("2.16c", 0x0, 0x4000, 0x1D74FEF2),
                odd("3.15a", 0x8001, 0x4000, 0x677ABE14),
                odd("4.15c", 0x8000, 0x4000, 0x8AAB5A20),
            ],
        ),
        region(
            "sound_board:audiocpu",
            0x10000,
            0x00,
            &[
                rom("5_v.1l", 0x0, 0x4000, 0xED9BB6EA),
                rom("6_v.1h", 0x4000, 0x4000, 0xE9542211),
                rom("7_v.1e", 0x8000, 0x4000, 0x44D38554),
            ],
        ),
        region(
            "alpha_8201:mcu",
            0x2000,
            0x00,
            &[rom("alpha-8505_44801c57.bin", 0x0, 0x2000, 0x1F5A1405)],
        ),
        region("gfx1", 0x2000, 0x00, &[rom("5.8c", 0x0, 0x2000, 0x656D53CD)]),
        region(
            "gfx2",
            0x8000,
            0x00,
            &[rom("9.14m", 0x0, 0x4000, 0x506A0989), rom("10.12m", 0x4000, 0x4000, 0x98F87D4F)],
        ),
        region(
            "gfx3",
            0x10000,
            0x00,
            &[
                rom("8.18n", 0x0, 0x4000, 0x725ACAE5),
                rom("6.18m", 0x8000, 0x4000, 0x9BAF2C68),
                rom("7.17m", 0xc000, 0x4000, 0x12D25FB1),
            ],
        ),
        region(
            "proms",
            0x500,
            0x00,
            &[
                rom("r.3a", 0x0, 0x100, 0x98ECCBF6),
                rom("g.1a", 0x100, 0x100, 0xFAB2ED23),
                rom("b.2a", 0x200, 0x100, 0x7274961B),
                rom("2.8k", 0x300, 0x100, 0x685F4E44),
                rom("s5.15p", 0x400, 0x100, 0xB09BCC73),
            ],
        ),
        region("prom", 0x20, 0x00, &[rom("3h.bpr", 0x0, 0x20, 0x33B98466)]),
        region(
            "scale1",
            0x2100,
            0x00,
            &[rom("0.8h", 0x0, 0x2000, 0x12681FB5), rom("1.9j", 0x2000, 0x100, 0xF5B9B777)],
        ),
        region(
            "scale2",
            0x200,
            0x00,
            &[rom("4.7m", 0x0, 0x100, 0x12CBCD2C), rom("3.8l", 0x100, 0x100, 0x1314B0B5)],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&EQUITES, &BULLFGTR, &SPLNDRBT, &SPLNDRBT2, &HVOLTAGE];
