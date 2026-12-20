//! The ROM sets of Sun Electronics' TVX boards, from `sunelectronics/route16.cpp` (MAME 0.289,
//! BSD-3-Clause, Zsolt Vasvari).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::shared::roms::{opt, region, rom, screen};

use super::route16::{DRIVER_ID, RATE};

const ROT270: ScreenSpec = screen(256, 240, RATE, Orientation::Rotate270);

static ROUTE16_REGIONS: &[RomRegionDesc] = &[
    region(
        "cpu1",
        0x10000,
        &[
            rom("stvg54.a0", 0x800, 0xb847_1cdc, 0x0),
            rom("stvg55.a1", 0x800, 0x3ec5_2fe5, 0x800),
            rom("stvg56.a2", 0x800, 0xa8e9_2871, 0x1000),
            rom("stvg57.a3", 0x800, 0xa0fc_9fc5, 0x1800),
            rom("stvg58.a4", 0x800, 0xcc95_c02c, 0x2000),
            rom("stvg59.a5", 0x800, 0xa39e_f648, 0x2800),
        ],
    ),
    region(
        "cpu2",
        0x10000,
        &[
            rom("stvg60.b0", 0x800, 0xfef6_05f3, 0x0),
            rom("stvg61.b1", 0x800, 0xd0d6_c189, 0x800),
            rom("stvg62.b2", 0x800, 0xdefc_5797, 0x1000),
            rom("stvg63.b3", 0x800, 0x88d9_4a66, 0x1800),
        ],
    ),
    region("mcu", 0x800, &[opt("mb8841_322m.a6", 0x800, 0, 0x0)]),
    region(
        "proms",
        0x200,
        &[rom("mb7052.59", 0x100, 0x0879_3ef7, 0x0), rom("mb7052.61", 0x100, 0x0879_3ef7, 0x100)],
    ),
];
/// Route 16 (Sun Electronics, set 1).
pub static ROUTE16: RomSetDesc = RomSetDesc {
    shortname: "route16",
    parent: None,
    bios: None,
    description: "Route 16 (Sun Electronics, set 1)",
    year: "1981",
    manufacturer: "Sun Electronics",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: ROUTE16_REGIONS,
};

static ROUTE16A_REGIONS: &[RomRegionDesc] = &[
    region(
        "cpu1",
        0x10000,
        &[
            rom("tvg54.a0", 0x800, 0xaef9_ffc1, 0x0),
            rom("tvg55.a1", 0x800, 0x389b_c077, 0x800),
            rom("tvg56.a2", 0x800, 0x1065_a468, 0x1000),
            rom("tvg57.a3", 0x800, 0x0b19_87f3, 0x1800),
            rom("tvg58.a4", 0x800, 0xf67d_853a, 0x2000),
            rom("tvg59.a5", 0x800, 0xd85c_f758, 0x2800),
        ],
    ),
    region(
        "cpu2",
        0x10000,
        &[
            rom("tvg60.b0", 0x800, 0x0f95_88a7, 0x0),
            rom("tvg61.b1", 0x800, 0x2b32_6cf9, 0x800),
            rom("tvg62.b2", 0x800, 0x529c_ad13, 0x1000),
            rom("tvg63.b3", 0x800, 0x3bd8_b899, 0x1800),
        ],
    ),
    region("mcu", 0x800, &[opt("mb8841_322m.a6", 0x800, 0, 0x0)]),
    region(
        "proms",
        0x200,
        &[rom("mb7052.59", 0x100, 0x0879_3ef7, 0x0), rom("mb7052.61", 0x100, 0x0879_3ef7, 0x100)],
    ),
];
/// Route 16 (Centuri license, set 1).
pub static ROUTE16A: RomSetDesc = RomSetDesc {
    shortname: "route16a",
    parent: Some("route16"),
    bios: None,
    description: "Route 16 (Centuri license, set 1)",
    year: "1981",
    manufacturer: "Sun Electronics / Tehkan (Centuri license)",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: ROUTE16A_REGIONS,
};

static SPEAKRES_REGIONS: &[RomRegionDesc] = &[
    region(
        "cpu1",
        0x10000,
        &[
            rom("speakres.1", 0x800, 0x6026_e4ea, 0x0),
            rom("speakres.2", 0x800, 0x93f0_d4da, 0x800),
            rom("speakres.3", 0x800, 0xa387_4304, 0x1000),
            rom("speakres.4", 0x800, 0xf484_be3a, 0x1800),
            rom("speakres.5", 0x800, 0x61b1_2a67, 0x2000),
            rom("speakres.6", 0x800, 0x220e_0ab2, 0x2800),
        ],
    ),
    region(
        "cpu2",
        0x10000,
        &[rom("speakres.7", 0x800, 0xd417_be13, 0x0), rom("speakres.8", 0x800, 0x5248_5d60, 0x800)],
    ),
    region(
        "proms",
        0x200,
        &[rom("im5623.f10", 0x100, 0x0879_3ef7, 0x0), rom("im5623.f12", 0x100, 0x0879_3ef7, 0x100)],
    ),
];
/// Speak & Rescue.
pub static SPEAKRES: RomSetDesc = RomSetDesc {
    shortname: "speakres",
    parent: None,
    bios: None,
    description: "Speak & Rescue",
    year: "1980",
    manufacturer: "Sun Electronics",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SPEAKRES_REGIONS,
};

static STRATVOX_REGIONS: &[RomRegionDesc] = &[
    region(
        "cpu1",
        0x10000,
        &[
            rom("ls01.bin", 0x800, 0xbf4d_582e, 0x0),
            rom("ls02.bin", 0x800, 0x1673_9dd4, 0x800),
            rom("ls03.bin", 0x800, 0x083c_28de, 0x1000),
            rom("ls04.bin", 0x800, 0xb092_7e3b, 0x1800),
            rom("ls05.bin", 0x800, 0xccd2_5c4e, 0x2000),
            rom("ls06.bin", 0x800, 0x07a9_07a7, 0x2800),
        ],
    ),
    region(
        "cpu2",
        0x10000,
        &[rom("ls07.bin", 0x800, 0x4d33_3985, 0x0), rom("ls08.bin", 0x800, 0x35b7_53fc, 0x800)],
    ),
    region(
        "proms",
        0x200,
        &[rom("im5623.f10", 0x100, 0x0879_3ef7, 0x0), rom("im5623.f12", 0x100, 0x0879_3ef7, 0x100)],
    ),
];
/// Stratovox (set 1).
pub static STRATVOX: RomSetDesc = RomSetDesc {
    shortname: "stratvox",
    parent: Some("speakres"),
    bios: None,
    description: "Stratovox (set 1)",
    year: "1980",
    manufacturer: "Sun Electronics (Taito license)",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: STRATVOX_REGIONS,
};
