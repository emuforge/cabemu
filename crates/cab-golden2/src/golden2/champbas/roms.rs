//! Alpha Denshi's Z80 boards' ROM sets, from MAME 0.289's `src/mame/alpha/champbas.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Champion Base Ball.
pub static CHAMPBAS: RomSetDesc = RomSetDesc {
    shortname: "champbas",
    parent: None,
    bios: None,
    description: "Champion Base Ball",
    year: "1983",
    manufacturer: "Alpha Denshi Co. (Sega license)",
    driver_id: "champbas",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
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
                rom("champbb.1", 0x0, 0x2000, 0x218DE21E),
                rom("champbb.2", 0x2000, 0x2000, 0x5DDD872E),
                rom("champbb.3", 0x4000, 0x2000, 0xF39A7046),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("champbb.6", 0x0, 0x2000, 0x26AB3E16),
                rom("champbb.7", 0x2000, 0x2000, 0x7C01715F),
                rom("champbb.8", 0x4000, 0x2000, 0x3C911786),
            ],
        ),
        region("gfx1", 0x2000, 0x00, &[rom("champbb.4", 0x0, 0x2000, 0x1930FB52)]),
        region("gfx2", 0x2000, 0x00, &[rom("champbb.5", 0x0, 0x2000, 0xA4CEF5A1)]),
        region(
            "proms",
            0x120,
            0x00,
            &[
                rom("champbb.pr2", 0x0, 0x20, 0x2585FFB0),
                rom("champbb.pr1", 0x20, 0x100, 0x872DD450),
            ],
        ),
    ],
};

/// Champion Base Ball Part-2 (set 1).
pub static CHAMPBB2: RomSetDesc = RomSetDesc {
    shortname: "champbb2",
    parent: None,
    bios: None,
    description: "Champion Base Ball Part-2 (set 1)",
    year: "1983",
    manufacturer: "Alpha Denshi Co. (Sega license)",
    driver_id: "champbas",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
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
                rom("epr5932", 0x0, 0x2000, 0x528E3C78),
                rom("epr5929", 0x2000, 0x2000, 0x17B6057E),
                rom("epr5930", 0x4000, 0x2000, 0xB6570A90),
                rom("epr5931", 0x7800, 0x800, 0x0592434D),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("epr5933", 0x0, 0x2000, 0x26AB3E16),
                rom("epr5934", 0x2000, 0x2000, 0x7C01715F),
                rom("epr5935", 0x4000, 0x2000, 0x3C911786),
            ],
        ),
        region(
            "alpha_8201:mcu",
            0x2000,
            0x00,
            &[rom("alpha-8302_44801b35.bin", 0x0, 0x2000, 0xEDABAC6C)],
        ),
        region("gfx1", 0x2000, 0x00, &[rom("epr5936", 0x0, 0x2000, 0xC4A4DF75)]),
        region("gfx2", 0x2000, 0x00, &[rom("epr5937", 0x0, 0x2000, 0x5C80EC42)]),
        region(
            "proms",
            0x120,
            0x00,
            &[rom("pr5957", 0x0, 0x20, 0xF5CE825E), rom("pr5956", 0x20, 0x100, 0x872DD450)],
        ),
    ],
};

/// Talbot.
pub static TALBOT: RomSetDesc = RomSetDesc {
    shortname: "talbot",
    parent: None,
    bios: None,
    description: "Talbot",
    year: "1982",
    manufacturer: "Alpha Denshi Co. (Volt Electronics license)",
    driver_id: "champbas",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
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
                rom("11.10g", 0x0, 0x1000, 0x0368607D),
                rom("12.11g", 0x1000, 0x1000, 0x400E633B),
                rom("13.10h", 0x2000, 0x1000, 0xBE575D9E),
                rom("14.11h", 0x3000, 0x1000, 0x56464614),
                rom("15.10i", 0x4000, 0x1000, 0x0225B7EF),
                rom("16.11i", 0x5000, 0x1000, 0x1612ADF5),
            ],
        ),
        region(
            "alpha_8201:mcu",
            0x2000,
            0x00,
            &[rom("alpha-8201_44801a75_2f25.bin", 0x0, 0x2000, 0xB77931AC)],
        ),
        region("gfx1", 0x1000, 0x00, &[rom("7.6a", 0x0, 0x1000, 0xBDE14194)]),
        region("gfx2", 0x1000, 0x00, &[rom("8.6b", 0x0, 0x1000, 0xDDCD227A)]),
        region(
            "proms",
            0x120,
            0x00,
            &[rom("mb7051.7h", 0x0, 0x20, 0x7A153C60), rom("mb7052.5e", 0x20, 0x100, 0xA3189986)],
        ),
    ],
};

/// Exciting Soccer.
pub static EXCTSCCR: RomSetDesc = RomSetDesc {
    shortname: "exctsccr",
    parent: None,
    bios: None,
    description: "Exciting Soccer",
    year: "1983",
    manufacturer: "Alpha Denshi Co.",
    driver_id: "champbas",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.54,
        orientation: Orientation::Rotate270,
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
                rom("1_g10.bin", 0x0, 0x2000, 0xAA68DF66),
                rom("2_h10.bin", 0x2000, 0x2000, 0x2D8F8326),
                rom("3_j10.bin", 0x4000, 0x2000, 0xDCE4A04D),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("0_h6.bin", 0x0, 0x2000, 0x3BABBD6B),
                rom("9_f6.bin", 0x2000, 0x2000, 0x639998F5),
                rom("8_d6.bin", 0x4000, 0x2000, 0x88651EE1),
                rom("7_c6.bin", 0x6000, 0x2000, 0x6D51521E),
                rom("1_a6.bin", 0x8000, 0x1000, 0x20F2207E),
            ],
        ),
        region(
            "alpha_8201:mcu",
            0x2000,
            0x00,
            &[rom("alpha-8302_44801b35.bin", 0x0, 0x2000, 0xEDABAC6C)],
        ),
        region(
            "gfx1",
            0x4000,
            0x00,
            &[
                rom("4_a5.bin", 0x0, 0x2000, 0xC342229B),
                rom("6_c5.bin", 0x2000, 0x2000, 0xEDA40E32),
            ],
        ),
        region("gfx2", 0x4000, 0x00, &[rom("5_b5.bin", 0x0, 0x2000, 0x35F4F8C9)]),
        region(
            "gfx3",
            0x2000,
            0x00,
            &[rom("2.5k", 0x0, 0x1000, 0x7F9CACE2), rom("3.5l", 0x1000, 0x1000, 0xDB2D9E0D)],
        ),
        region(
            "proms",
            0x220,
            0x00,
            &[
                rom("prom1.e1", 0x0, 0x20, 0xD9B10BF0),
                rom("prom3.k5", 0x20, 0x100, 0xB5DB1C2C),
                rom("prom2.8r", 0x120, 0x100, 0x8A9C0EDF),
            ],
        ),
    ],
};

/// Exciting Soccer II.
pub static EXCTSCC2: RomSetDesc = RomSetDesc {
    shortname: "exctscc2",
    parent: None,
    bios: None,
    description: "Exciting Soccer II",
    year: "1984",
    manufacturer: "Alpha Denshi Co.",
    driver_id: "champbas",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.54,
        orientation: Orientation::Rotate270,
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
                rom("eprom_1_vr_b_alpha_denshi.3j", 0x0, 0x2000, 0xC6115362),
                rom("eprom_2_vr_alpha_denshi.3k", 0x2000, 0x2000, 0xDE36BA00),
                rom("eprom_3_vr_v_alpha_denshi.3l", 0x4000, 0x2000, 0x1DDFDF65),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("eprom_0_vr_alpha_denshi.7d", 0x0, 0x2000, 0x2C675A43),
                rom("eprom_9_vr_alpha_denshi.7e", 0x2000, 0x2000, 0xE571873D),
                rom("eprom_8_vr_alpha_denshi.7f", 0x4000, 0x2000, 0x88651EE1),
                rom("eprom_7_vr_alpha_denshi.7h", 0x6000, 0x2000, 0x6D51521E),
                rom("eprom_1_vr_alpha_denshi.7k", 0x8000, 0x1000, 0x20F2207E),
            ],
        ),
        region(
            "alpha_8201:mcu",
            0x2000,
            0x00,
            &[rom("alpha-8303_44801b42.1d", 0x0, 0x2000, 0x66ADCB37)],
        ),
        region(
            "gfx1",
            0x4000,
            0x00,
            &[
                rom("eprom_4_vr_alpha_denshi.5a", 0x0, 0x2000, 0x4FF1783D),
                rom("eprom_6_vr_alpha_denshi.5c", 0x2000, 0x2000, 0x1FB84EE6),
            ],
        ),
        region("gfx2", 0x4000, 0x00, &[rom("eprom_5_vr_alpha_denshi.5b", 0x0, 0x2000, 0x5605B60B)]),
        region(
            "gfx3",
            0x2000,
            0x00,
            &[
                rom("eprom_7_vr_alpha_denshi.5k", 0x0, 0x1000, 0x1D37EDFA),
                rom("eprom_8_vr_alpha_denshi.5l", 0x1000, 0x1000, 0xB97F396C),
            ],
        ),
        region(
            "proms",
            0x220,
            0x00,
            &[
                rom("tbp18s030.5j", 0x0, 0x20, 0x899D153D),
                rom("tbp24s10.61d", 0x20, 0x100, 0x75613784),
                rom("tbp24s10.60h", 0x120, 0x100, 0x1A52D6EB),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&CHAMPBAS, &CHAMPBB2, &TALBOT, &EXCTSCCR, &EXCTSCC2];
