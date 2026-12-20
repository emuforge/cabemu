//! ROM sets, from MAME 0.289's `src/mame/sanritsu/bankp.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Bank Panic.
pub static BANKP: RomSetDesc = RomSetDesc {
    shortname: "bankp",
    parent: None,
    bios: None,
    description: "Bank Panic",
    year: "1984",
    manufacturer: "Sanritsu / Sega",
    driver_id: "bankp",
    screen: ScreenSpec {
        width: 224,
        height: 224,
        refresh_hz: 61.034091,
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
                rom("epr-6175.7e", 0x0, 0x4000, 0x044552B8),
                rom("epr-6174.7f", 0x4000, 0x4000, 0xD29B1598),
                rom("epr-6173.7h", 0x8000, 0x4000, 0xB8405D38),
                rom("epr-6176.7d", 0xc000, 0x2000, 0xC98AC200),
            ],
        ),
        region(
            "fgtiles",
            0x4000,
            0x00,
            &[
                rom("epr-6165.5l", 0x0, 0x2000, 0xAEF34A93),
                rom("epr-6166.5k", 0x2000, 0x2000, 0xCA13CB11),
            ],
        ),
        region(
            "bgtiles",
            0xc000,
            0x00,
            &[
                rom("epr-6172.5b", 0x0, 0x2000, 0xC4C4878B),
                rom("epr-6171.5d", 0x2000, 0x2000, 0xA18165A1),
                rom("epr-6170.5e", 0x4000, 0x2000, 0xB58AA8FA),
                rom("epr-6169.5f", 0x6000, 0x2000, 0x1AA37FCE),
                rom("epr-6168.5h", 0x8000, 0x2000, 0x05F3A867),
                rom("epr-6167.5i", 0xa000, 0x2000, 0x3FA337E1),
            ],
        ),
        region(
            "proms",
            0x220,
            0x00,
            &[
                rom("pr-6177.8a", 0x0, 0x20, 0xEB70C5AE),
                rom("pr-6178.6f", 0x20, 0x100, 0x0ACCA001),
                rom("pr-6179.5a", 0x120, 0x100, 0xE53BAFDB),
            ],
        ),
        region("user1", 0x25c, 0x00, &[rom("315-5074.2c.bin", 0x0, 0x25b, 0x2E57BBBA)]),
    ],
};

/// Combat Hawk.
pub static COMBH: RomSetDesc = RomSetDesc {
    shortname: "combh",
    parent: None,
    bios: None,
    description: "Combat Hawk",
    year: "1987",
    manufacturer: "Sanritsu / Sega",
    driver_id: "bankp",
    screen: ScreenSpec {
        width: 224,
        height: 224,
        refresh_hz: 61.034091,
        orientation: Orientation::Rotate270,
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
                rom("epr-10904.7e", 0x0, 0x4000, 0x4B106335),
                rom("epr-10905.7f", 0x4000, 0x4000, 0xA76FC390),
                rom("epr-10906.7h", 0x8000, 0x4000, 0x16D54885),
                rom("epr-10903.7d", 0xc000, 0x2000, 0xB7A59CAB),
            ],
        ),
        region(
            "fgtiles",
            0x4000,
            0x00,
            &[
                rom("epr-10914.5l", 0x0, 0x2000, 0x7D7A2340),
                rom("epr-10913.5k", 0x2000, 0x2000, 0xD5C1A8AE),
            ],
        ),
        region(
            "bgtiles",
            0xc000,
            0x00,
            &[
                rom("epr-10907.5b", 0x0, 0x2000, 0x08E5EEA3),
                rom("epr-10908.5d", 0x2000, 0x2000, 0xD9E413F5),
                rom("epr-10909.5e", 0x4000, 0x2000, 0xFEC7962C),
                rom("epr-10910.5f", 0x6000, 0x2000, 0x33DB0FA7),
                rom("epr-10911.5h", 0x8000, 0x2000, 0x565D9E6D),
                rom("epr-10912.5i", 0xa000, 0x2000, 0xCBE22738),
            ],
        ),
        region(
            "proms",
            0x220,
            0x00,
            &[
                rom("pr-10900.8a", 0x0, 0x20, 0xF95FCD66),
                rom("pr-10901.6f", 0x20, 0x100, 0x6FD981C8),
                rom("pr-10902.5a", 0x120, 0x100, 0x84D6BDED),
            ],
        ),
        region("user1", 0x25c, 0x00, &[rom("315-5074.2c.bin", 0x0, 0x25b, 0x2E57BBBA)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&BANKP, &COMBH];
