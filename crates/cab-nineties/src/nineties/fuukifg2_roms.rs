//! ROM sets, from MAME 0.289's `src/mame/fuuki/fuukifg2.cpp`.

use cab_rom::RomSetDesc;

use super::fuukifg2::DRIVER_ID;
use cab_gaelco::romset;

romset! { GOGOMILE, "gogomile", None, "Susume! Mile Smile / Go Go! Mile Smile (newer)", "1995", "Fuuki", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 1, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["fp2n.rom2", 0x80000, 0xe73583a0, 0x0, SKIP_1]
        ["fp1n.rom1", 0x80000, 0x7b110824, 0x1, SKIP_1]
    ];
    "audiocpu", 0x20000, 0x00, [
        ["fs1.rom24", 0x20000, 0x4e4bd371, 0x0, NONE]
    ];
    "fuukispr", 0x200000, 0x00, [
        ["lh537k2r.rom20", 0x200000, 0x525dbf51, 0x0, SWAP_16]
    ];
    "tiles_l0", 0x200000, 0x00, [
        ["lh5370h6.rom3", 0x200000, 0xe2ca7107, 0x0, SWAP_16]
    ];
    "tiles_l1", 0x800000, 0x00, [
        ["lh5370h7.rom15", 0x200000, 0x34921680, 0x0, GROUP_2_SKIP_2]
        ["lh5370h8.rom11", 0x200000, 0x9961c925, 0x2, GROUP_2_SKIP_2]
        ["lh5370h9.rom16", 0x200000, 0xe0118483, 0x400000, GROUP_2_SKIP_2]
        ["lh5370ha.rom12", 0x200000, 0x5f2a87de, 0x400002, GROUP_2_SKIP_2]
    ];
    "tiles_l2", 0x200000, 0x00, [
        ["lh5370hb.rom19", 0x200000, 0xbd1e896f, 0x0, SWAP_16]
    ];
    "oki", 0x100000, 0x00, [
        ["lh538n1d.rom25", 0x100000, 0x01622a95, 0x0, NONE]
    ];
} }

romset! { PBANCHO, "pbancho", None, "Gyakuten!! Puzzle Bancho (Japan, set 1)", "1996", "Fuuki", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 1, false, false, {
    "maincpu", 0x100000, 0x00, [
        ["no1..rom2", 0x80000, 0xe607eca6, 0x0, SKIP_1]
        ["no2..rom1", 0x80000, 0xee15b423, 0x1, SKIP_1]
    ];
    "audiocpu", 0x20000, 0x00, [
        ["no4.rom23", 0x20000, 0xdfbfdb81, 0x0, NONE]
    ];
    "fuukispr", 0x200000, 0x00, [
        ["58.rom20", 0x200000, 0x4dad0a2e, 0x0, SWAP_16]
    ];
    "tiles_l0", 0x200000, 0x00, [
        ["60.rom3", 0x200000, 0xa50a3c1b, 0x0, SWAP_16]
    ];
    "tiles_l1", 0x400000, 0x00, [
        ["59.rom15", 0x200000, 0xb83dcb70, 0x0, GROUP_2_SKIP_2]
        ["61.rom11", 0x200000, 0x7f1213b9, 0x2, GROUP_2_SKIP_2]
    ];
    "tiles_l2", 0x200000, 0x00, [
        ["60.rom3", 0x200000, 0xa50a3c1b, 0x0, SWAP_16]
    ];
    "oki", 0x40000, 0x00, [
        ["n03.rom25", 0x40000, 0xa7bfb5ea, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&GOGOMILE, &PBANCHO];
