//! ROM sets, from MAME 0.289's `src/mame/taito/undrfire.cpp`, `src/mame/taito/superchs.cpp`, `src/mame/taito/groundfx.cpp`.

use cab_rom::RomSetDesc;

use super::roms::romset;
use super::taito020::DRIVER_ID;

romset! { SUPERCHS, "superchs", None, "Super Chase - Criminal Termination (World)", "1992", "Taito", DRIVER_ID, [320, 240, 60.0, Horizontal], 1, 2, false, true, {
    "maincpu", 0x100000, 0x00, [
        ["d46-35+.ic27", 0x40000, 0x1575c9a7, 0x0, SKIP_3]
        ["d46-34+.ic25", 0x40000, 0xc72a4d2b, 0x1, SKIP_3]
        ["d46-33+.ic23", 0x40000, 0x3094bcd0, 0x2, SKIP_3]
        ["d46-32+.ic21", 0x40000, 0x4fbeb335, 0x3, SKIP_3]
    ];
    "taito_en:audiocpu", 0x140000, 0x00, [
        ["d46-37.ic8", 0x20000, 0x60b51b91, 0x100000, SKIP_1]
        ["d46-36.ic7", 0x20000, 0x8f7aa276, 0x100001, SKIP_1]
    ];
    "sub", 0x40000, 0x00, [
        ["d46-24.ic127", 0x20000, 0xa006baa1, 0x0, SKIP_1]
        ["d46-23.ic112", 0x20000, 0x9a69dbd0, 0x1, SKIP_1]
    ];
    "tc0480scp", 0x200000, 0x00, [
        ["d46-05.ic87", 0x100000, 0x150d0e4c, 0x0, GROUP_2_SKIP_2]
        ["d46-06.ic88", 0x100000, 0x321308be, 0x2, GROUP_2_SKIP_2]
    ];
    "sprites", 0x800000, 0x00, [
        ["d46-01.ic64", 0x200000, 0x5c2ae92d, 0x600000, SWAP_16]
        ["d46-02.ic65", 0x200000, 0xa83ca82e, 0x400000, SWAP_16]
        ["d46-03.ic66", 0x200000, 0xe0e9cbfd, 0x200000, SWAP_16]
        ["d46-04.ic67", 0x200000, 0x832769a9, 0x0, SWAP_16]
    ];
    "spritemap", 0x80000, 0x00, [
        ["d46-07.ic34", 0x80000, 0xc3b8b093, 0x0, NONE]
    ];
    "taito_en:ensoniq", 0x1000000, 0x00, [
        ["d46-10.ic2", 0x200000, 0x306256be, 0xc00000, SKIP_1]
        ["d46-12.ic4", 0x200000, 0xa24a53a8, 0x0, SKIP_1]
        ["d46-12.ic4", 0x200000, 0xa24a53a8, 0x400000, SKIP_1]
        ["d46-11.ic5", 0x200000, 0xd4ea0f56, 0x800000, SKIP_1]
    ];
    "eeprom", 0x80, 0x00, [
        ["eeprom-superchs.bin", 0x80, 0x230f0753, 0x0, NONE]
    ];
} }

romset! { CBOMBERS, "cbombers", None, "Chase Bombers (World)", "1994", "Taito", DRIVER_ID, [320, 232, 60.0, Horizontal], 1, 2, false, true, {
    "maincpu", 0x200000, 0x00, [
        ["d83_39.ic17", 0x80000, 0xb9f48284, 0x0, SKIP_3]
        ["d83_41.ic4", 0x80000, 0xa2f4c8be, 0x1, SKIP_3]
        ["d83_40.ic3", 0x80000, 0xb05f59ea, 0x2, SKIP_3]
        ["d83_38.ic16", 0x80000, 0x0a10616c, 0x3, SKIP_3]
    ];
    "taito_en:audiocpu", 0x140000, 0x00, [
        ["d83_26.ic37", 0x20000, 0x4f49b484, 0x100000, SKIP_1]
        ["d83_27.ic38", 0x20000, 0x2aa1a237, 0x100001, SKIP_1]
    ];
    "sub", 0x40000, 0x00, [
        ["d83_28.ic26", 0x20000, 0x06328ef7, 0x1, SKIP_1]
        ["d83_29.ic27", 0x20000, 0x771b4080, 0x0, SKIP_1]
    ];
    "tc0480scp", 0x400000, 0x00, [
        ["d83_04.ic8", 0x200000, 0x79f36cce, 0x0, GROUP_2_SKIP_2]
        ["d83_05.ic7", 0x200000, 0x7787e495, 0x2, GROUP_2_SKIP_2]
    ];
    "sprites", 0xf00000, 0x00, [
        ["d83_06.ic28", 0x200000, 0x4b71944e, 0x0, SWAP_16]
        ["d83_07.ic30", 0x200000, 0x29861b61, 0x300000, SWAP_16]
        ["d83_08.ic32", 0x200000, 0xa0e81e01, 0x600000, SWAP_16]
        ["d83_09.ic45", 0x200000, 0x7e4dec50, 0x900000, SWAP_16]
        ["d83_10.ic43", 0x200000, 0x36c440a0, 0xc00000, SWAP_16]
        ["d83_11.ic41", 0x100000, 0xa790e490, 0x200000, SWAP_16]
        ["d83_12.ic29", 0x100000, 0x2f237b0d, 0x500000, SWAP_16]
        ["d83_13.ic31", 0x100000, 0xc2cceeb6, 0x800000, SWAP_16]
        ["d83_14.ic44", 0x100000, 0x8b6f4f12, 0xb00000, SWAP_16]
        ["d83_15.ic42", 0x100000, 0x1b71175e, 0xe00000, SWAP_16]
    ];
    "tc0620scc", 0x200000, 0x00, [
        ["d83_16.ic19", 0x100000, 0xd364cf1e, 0x1, SKIP_1]
        ["d83_17.ic5", 0x100000, 0x0ffe737c, 0x0, SKIP_1]
    ];
    "tc0620scc:hi_gfx", 0x100000, 0x00, [
        ["d83_18.ic6", 0x100000, 0x87979155, 0x0, NONE]
    ];
    "spritemap", 0x80000, 0x00, [
        ["d83_31.ic10", 0x40000, 0x85c37961, 0x1, SKIP_1]
        ["d83_32.ic11", 0x40000, 0xb0db2559, 0x0, SKIP_1]
    ];
    "spritemaphi", 0x40000, 0x00, [
        ["d83_30.ic9", 0x40000, 0xeb86dc67, 0x0, NONE]
    ];
    "taito_en:ensoniq", 0x1000000, 0x00, [
        ["d83_01.ic40", 0x200000, 0x912799f4, 0xc00000, SKIP_1]
        ["d83_02.ic39", 0x200000, 0x2abca020, 0x0, SKIP_1]
        ["d83_02.ic39", 0x200000, 0x2abca020, 0x400000, SKIP_1]
        ["d83_03.ic18", 0x200000, 0x1b2d9ec3, 0x800000, SKIP_1]
    ];
    "eeprom", 0x80, 0x00, [
        ["eeprom-cbombers.bin", 0x80, 0x9f7368f4, 0x0, NONE]
    ];
} }

romset! { GROUNDFX, "groundfx", None, "Ground Effects / Super Ground Effects (Japan)", "1992", "Taito", DRIVER_ID, [320, 232, 60.0, Horizontal], 1, 1, false, true, {
    "maincpu", 0x200000, 0x00, [
        ["d51-24.79", 0x80000, 0x5caaa031, 0x0, SKIP_3]
        ["d51-23.61", 0x80000, 0x462e3c9b, 0x1, SKIP_3]
        ["d51-22.77", 0x80000, 0xb6b04d88, 0x2, SKIP_3]
        ["d51-21.59", 0x80000, 0x21ecde2b, 0x3, SKIP_3]
    ];
    "taito_en:audiocpu", 0x180000, 0x00, [
        ["d51-29.54", 0x40000, 0x4b64f41d, 0x100000, SKIP_1]
        ["d51-30.56", 0x40000, 0x45f339fe, 0x100001, SKIP_1]
    ];
    "tc0480scp", 0x400000, 0x00, [
        ["d51-08.35", 0x200000, 0x835b7a0f, 0x0, GROUP_2_SKIP_2]
        ["d51-09.34", 0x200000, 0x6dabd83d, 0x2, GROUP_2_SKIP_2]
    ];
    "sprites", 0xa00000, 0x00, [
        ["d51-03.47", 0x200000, 0x629a5c99, 0x0, SWAP_16]
        ["d51-04.48", 0x200000, 0xf49b14b7, 0x200000, SWAP_16]
        ["d51-05.49", 0x200000, 0x3a2e2cbf, 0x400000, SWAP_16]
        ["d51-06.50", 0x200000, 0xd33ce2a0, 0x600000, SWAP_16]
        ["d51-07.51", 0x200000, 0x24b2f97d, 0x800000, SWAP_16]
    ];
    "tc0620scc", 0x200000, 0x00, [
        ["d51-10.95", 0x100000, 0xd5910604, 0x1, SKIP_1]
        ["d51-11.96", 0x100000, 0xfee5f5c6, 0x0, SKIP_1]
    ];
    "tc0620scc:hi_gfx", 0x100000, 0x00, [
        ["d51-12.97", 0x100000, 0xd630287b, 0x0, NONE]
    ];
    "spritemap", 0x80000, 0x00, [
        ["d51-13.7", 0x80000, 0x36921b8b, 0x0, NONE]
    ];
    "taito_en:ensoniq", 0x1000000, 0x00, [
        ["d51-01.73", 0x200000, 0x92f09155, 0x0, SKIP_1]
        ["d51-02.74", 0x200000, 0x20a9428f, 0xc00000, SKIP_1]
    ];
    "eeprom", 0x80, 0x00, [
        ["93c46.164", 0x80, 0x6f58851d, 0x0, NONE]
    ];
} }

romset! { UNDRFIRE, "undrfire", None, "Under Fire (World)", "1993", "Taito", DRIVER_ID, [320, 232, 60.0, Horizontal], 2, 2, true, true, {
    "maincpu", 0x200000, 0x00, [
        ["d67-19", 0x80000, 0x1d88fa5a, 0x0, SKIP_3]
        ["d67-18", 0x80000, 0xf41ae7fd, 0x1, SKIP_3]
        ["d67-17", 0x80000, 0x34e030b7, 0x2, SKIP_3]
        ["d67-23", 0x80000, 0x28e84e0a, 0x3, SKIP_3]
    ];
    "taito_en:audiocpu", 0x140000, 0x00, [
        ["d67-20", 0x20000, 0x974ebf69, 0x100000, SKIP_1]
        ["d67-21", 0x20000, 0x8fc6046f, 0x100001, SKIP_1]
    ];
    "tc0480scp", 0x400000, 0x00, [
        ["d67-08", 0x200000, 0x56730d44, 0x0, GROUP_2_SKIP_2]
        ["d67-09", 0x200000, 0x3c19f9e3, 0x2, GROUP_2_SKIP_2]
    ];
    "sprites", 0xa00000, 0x00, [
        ["d67-03", 0x200000, 0x3b6e99a9, 0x0, SWAP_16]
        ["d67-04", 0x200000, 0x8f2934c9, 0x200000, SWAP_16]
        ["d67-05", 0x200000, 0xe2e7dcf3, 0x400000, SWAP_16]
        ["d67-06", 0x200000, 0xa2a63488, 0x600000, SWAP_16]
        ["d67-07", 0x200000, 0x189c0ee5, 0x800000, SWAP_16]
    ];
    "tc0620scc", 0x200000, 0x00, [
        ["d67-10", 0x100000, 0xd79e6ce9, 0x1, SKIP_1]
        ["d67-11", 0x100000, 0x7a401bb3, 0x0, SKIP_1]
    ];
    "tc0620scc:hi_gfx", 0x100000, 0x00, [
        ["d67-12", 0x100000, 0x67b16fec, 0x0, NONE]
    ];
    "spritemap", 0x80000, 0x00, [
        ["d67-13", 0x80000, 0x42e7690d, 0x0, NONE]
    ];
    "taito_en:ensoniq", 0x1000000, 0x00, [
        ["d67-01", 0x200000, 0xa2f18122, 0x0, SKIP_1]
        ["d67-02", 0x200000, 0xfceb715e, 0xc00000, SKIP_1]
    ];
    "eeprom", 0x80, 0x00, [
        ["eeprom-undrfire.bin", 0x80, 0x9f7368f4, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SUPERCHS, &CBOMBERS, &GROUNDFX, &UNDRFIRE];
