//! Exidy 6502 ROM sets, from MAME 0.289's `src/mame/exidy/exidy.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Venture (version 5 set 1).
pub static VENTURE: RomSetDesc = RomSetDesc {
    shortname: "venture",
    parent: None,
    bios: None,
    description: "Venture (version 5 set 1)",
    year: "1981",
    manufacturer: "Exidy",
    driver_id: "exidy",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 59.996811,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("13a-cpu", 0x8000, 0x1000, 0xF4E4D991),
                rom("12a-cpu", 0x9000, 0x1000, 0xC6D8CB04),
                rom("11a-cpu", 0xa000, 0x1000, 0x3BDB01F4),
                rom("10a-cpu", 0xb000, 0x1000, 0x0DA769E9),
                rom("9a-cpu", 0xc000, 0x1000, 0x0AE05855),
                rom("8a-cpu", 0xd000, 0x1000, 0x4AE59676),
                rom("7a-cpu", 0xe000, 0x1000, 0x48D66220),
                rom("6a-cpu", 0xf000, 0x1000, 0x7B78CF49),
            ],
        ),
        region(
            "soundbd:audiocpu",
            0x8000,
            0x00,
            &[
                rom("vea_3a-3.3a", 0x5800, 0x800, 0x4EA1C3D9),
                rom("vea_4a-3.4a", 0x6000, 0x800, 0x5154C39E),
                rom("vea_5a-3.5a", 0x6800, 0x800, 0x1E1E3916),
                rom("vea_6a-3.6a", 0x7000, 0x800, 0x80F3357A),
                rom("vea_7a-3.7a", 0x7800, 0x800, 0x466ADDC7),
            ],
        ),
        region("gfx1", 0x800, 0x00, &[rom("vel_11d-2.11d", 0x0, 0x800, 0xEA6FD981)]),
        region(
            "proms",
            0x140,
            0x00,
            &[
                rom("hrl14h-1.h14", 0x0, 0x20, 0xF76B4FCF),
                rom("vel5c-1.c5", 0x20, 0x100, 0x43B35BB7),
                rom("hrl6d-1.d6", 0x120, 0x20, 0xE26F9053),
            ],
        ),
    ],
};

/// Mouse Trap (version 5).
pub static MTRAP: RomSetDesc = RomSetDesc {
    shortname: "mtrap",
    parent: None,
    bios: None,
    description: "Mouse Trap (version 5)",
    year: "1981",
    manufacturer: "Exidy",
    driver_id: "exidy",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 59.996811,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("mtl-5_11a.11a", 0xa000, 0x1000, 0xBD6C3EB5),
                rom("mtl-5_10a.10a", 0xb000, 0x1000, 0x75B0593E),
                rom("mtl-5_9a.9a", 0xc000, 0x1000, 0x28DD20FF),
                rom("mtl-5_8a.8a", 0xd000, 0x1000, 0xCC09F7A4),
                rom("mtl-5_7a.7a", 0xe000, 0x1000, 0xCAAFBB6D),
                rom("mtl-5_6a.6a", 0xf000, 0x1000, 0xD85E52CA),
            ],
        ),
        region(
            "soundbd:audiocpu",
            0x8000,
            0x00,
            &[
                rom("mta_5a.5a", 0x6800, 0x800, 0xDBE4EC02),
                rom("mta_6a.6a", 0x7000, 0x800, 0xC00F0C05),
                rom("mta_7a.7a", 0x7800, 0x800, 0xF3F16CA7),
            ],
        ),
        region(
            "soundbd:cvsdcpu",
            0x4000,
            0x00,
            &[
                rom("mta_2a.2a", 0x0, 0x1000, 0x13DB8ED3),
                rom("mta_3a.3a", 0x1000, 0x1000, 0x31BDFE5C),
                rom("mta_4a.4a", 0x2000, 0x1000, 0x1502D0E8),
                rom("mta_1a.1a", 0x3000, 0x1000, 0x658482A6),
            ],
        ),
        region("gfx1", 0x800, 0x00, &[rom("mtl_11d.11d", 0x0, 0x800, 0xC6E4D339)]),
        region(
            "proms",
            0x140,
            0x00,
            &[
                rom("hrl14h.h14", 0x0, 0x20, 0xF76B4FCF),
                rom("vel5c-11.c5", 0x20, 0x100, 0x43B35BB7),
                rom("hrl6d.d6", 0x120, 0x20, 0xE26F9053),
            ],
        ),
    ],
};

/// Pepper II (version 8).
pub static PEPPER2: RomSetDesc = RomSetDesc {
    shortname: "pepper2",
    parent: None,
    bios: None,
    description: "Pepper II (version 8)",
    year: "1982",
    manufacturer: "Exidy",
    driver_id: "exidy",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 59.996811,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("p2l-8_12a.12a", 0x9000, 0x1000, 0x33DB4737),
                rom("p2l-8_11a.11a", 0xa000, 0x1000, 0xA1F43B1F),
                rom("p2l-8_10a.10a", 0xb000, 0x1000, 0x4D7D7786),
                rom("p2l-8_9a.9a", 0xc000, 0x1000, 0xB3362298),
                rom("p2l-8_8a.8a", 0xd000, 0x1000, 0x64D106ED),
                rom("p2l-8_7a.7a", 0xe000, 0x1000, 0xB1C6F07C),
                rom("p2l-8_6a.6a", 0xf000, 0x1000, 0x515B1046),
            ],
        ),
        region(
            "soundbd:audiocpu",
            0x8000,
            0x00,
            &[
                rom("p2a-2_5a.5a", 0x6800, 0x800, 0x90E3C781),
                rom("p2a-2_6a.6a", 0x7000, 0x800, 0xDD343E34),
                rom("p2a-2_7a.7a", 0x7800, 0x800, 0xE02B4356),
            ],
        ),
        region("gfx1", 0x800, 0x00, &[rom("p2l-1_11d.11d", 0x0, 0x800, 0xB25160CD)]),
        region(
            "proms",
            0x140,
            0x00,
            &[
                rom("hrl14h-1.h14", 0x0, 0x20, 0xF76B4FCF),
                rom("p2l5c-1.c5", 0x20, 0x100, 0xE1E867AE),
                rom("p2l6d-1.d6", 0x120, 0x20, 0x0DA1BDF9),
            ],
        ),
    ],
};

/// Hard Hat.
pub static HARDHAT: RomSetDesc = RomSetDesc {
    shortname: "hardhat",
    parent: None,
    bios: None,
    description: "Hard Hat",
    year: "1982",
    manufacturer: "Exidy",
    driver_id: "exidy",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 59.996811,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("hhl-2.11a", 0xa000, 0x1000, 0x7623DEEA),
                rom("hhl-2.10a", 0xb000, 0x1000, 0xE6BF2FB1),
                rom("hhl-2.9a", 0xc000, 0x1000, 0xACC2BCE5),
                rom("hhl-2.8a", 0xd000, 0x1000, 0x23C7A2F8),
                rom("hhl-2.7a", 0xe000, 0x1000, 0x6F7CE1C2),
                rom("hhl-2.6a", 0xf000, 0x1000, 0x2A20CF10),
            ],
        ),
        region(
            "soundbd:audiocpu",
            0x8000,
            0x00,
            &[
                rom("hha-1.5a", 0x6800, 0x800, 0x16A5A183),
                rom("hha-1.6a", 0x7000, 0x800, 0xBDE64021),
                rom("hha-1.7a", 0x7800, 0x800, 0x505EE5D3),
            ],
        ),
        region("gfx1", 0x800, 0x00, &[rom("hhl-1.11d", 0x0, 0x800, 0xDBCDF353)]),
    ],
};

/// Targ.
pub static TARG: RomSetDesc = RomSetDesc {
    shortname: "targ",
    parent: None,
    bios: None,
    description: "Targ",
    year: "1980",
    manufacturer: "Exidy",
    driver_id: "exidy",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 59.996811,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("hrl_10a1.10a", 0x1800, 0x800, 0x969744E1),
                rom("hrl_9a1.9a", 0x2000, 0x800, 0xA177A72D),
                rom("hrl_8a1.8a", 0x2800, 0x800, 0x6E6928A5),
                rom("hrl_7a4.7a", 0x3000, 0x800, 0xE2F37F93),
                rom("hrl_6a3.6a", 0x3800, 0x800, 0xA60A1BFC),
            ],
        ),
        region("gfx1", 0x400, 0x00, &[rom("hrl_11d-1.11d", 0x0, 0x400, 0x9F03513E)]),
        region(
            "proms",
            0x140,
            0x00,
            &[
                rom("hrl_5c-1.5c", 0x0, 0x100, 0xA24290D0),
                rom("stl_6d-1.6d", 0x100, 0x20, 0xE26F9053),
                rom("hrl_14h-1.14h", 0x120, 0x20, 0xF76B4FCF),
            ],
        ),
        region("targ", 0x20, 0x00, &[rom("hra2b-1", 0x0, 0x20, 0x38E8024B)]),
    ],
};

/// Spectar (revision 3).
pub static SPECTAR: RomSetDesc = RomSetDesc {
    shortname: "spectar",
    parent: None,
    bios: None,
    description: "Spectar (revision 3)",
    year: "1980",
    manufacturer: "Exidy",
    driver_id: "exidy",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 59.996811,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("spl11a-3.11a", 0x1000, 0x800, 0x08880AFF),
                rom("spl10a-2.10a", 0x1800, 0x800, 0xFCA667C1),
                rom("spl9a-3.9a", 0x2000, 0x800, 0x9D4CE8BA),
                rom("spl8a-2.8a", 0x2800, 0x800, 0xCFACBADF),
                rom("spl7a-2.7a", 0x3000, 0x800, 0x4C4741FF),
                rom("spl6a-2.6a", 0x3800, 0x800, 0x0CB46B25),
            ],
        ),
        // The first half is empty and the board does not read it.
        region("gfx1", 0x800, 0x00, &[rom("hrl11d-2.11d", 0x0, 0x800, 0xC55B645D)]),
        region(
            "proms",
            0x140,
            0x00,
            &[
                rom("spl5c-2.5c", 0x0, 0x100, 0x9CA2E061),
                rom("hrl6d-1.6d", 0x100, 0x20, 0xE26F9053),
                rom("hrl14h-1.14h", 0x120, 0x20, 0xF76B4FCF),
            ],
        ),
    ],
};

/// Side Trak.
pub static SIDETRAC: RomSetDesc = RomSetDesc {
    shortname: "sidetrac",
    parent: None,
    bios: None,
    description: "Side Trak",
    year: "1979",
    manufacturer: "Exidy",
    driver_id: "exidy",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 59.996811,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("stl8a-1", 0x2800, 0x800, 0xE41750FF),
                rom("stl7a-2", 0x3000, 0x800, 0x57FB28DC),
                rom("stl6a-2", 0x3800, 0x800, 0x4226D469),
                rom("stl9c-1", 0x4800, 0x400, 0x08710A84),
            ],
        ),
        region("gfx1", 0x200, 0x00, &[rom("stl11d", 0x0, 0x200, 0x3BD1ACC1)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&VENTURE, &MTRAP, &PEPPER2, &HARDHAT, &TARG, &SPECTAR, &SIDETRAC];
