//! ROM sets, from MAME 0.289's `src/mame/rare/btoads.cpp`.

use cab_rom::RomSetDesc;

use super::btoads::DRIVER_ID;
use cab_gaelco::romset;

romset! { BTOADS, "btoads", None, "Battletoads", "1994", "Rare / Electronic Arts", DRIVER_ID, [512, 224, 60.7977, Horizontal], 3, 2, false, false, {
    "maincpu", 0x800000, 0x00, [
        ["btc0-p0.u120", 0x400000, 0x0dfd1e35, 0x0, GROUP_2_SKIP_2]
        ["btc0-p1.u121", 0x400000, 0xdf7487e1, 0x2, GROUP_2_SKIP_2]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["bt.u102", 0x8000, 0xa90b911a, 0x0, NONE]
    ];
    "bsmt", 0x1000000, 0x00, [
        ["btc0-s.u109", 0x200000, 0xd9612ddb, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&BTOADS];
