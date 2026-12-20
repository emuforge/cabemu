//! ROM sets, from MAME 0.289's `src/mame/edevices/stlforce.cpp`.

use cab_rom::RomSetDesc;

use super::stlforce::DRIVER_ID;
use cab_gaelco::romset;

romset! { STLFORCE, "stlforce", None, "Steel Force", "1994", "Electronic Devices Italy / Ecogames S.L. Spain", DRIVER_ID, [366, 240, 58.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0xff, [
        ["stlforce.105", 0x20000, 0x3ec804ca, 0x0, SKIP_1]
        ["stlforce.104", 0x20000, 0x69b5f429, 0x1, SKIP_1]
    ];
    "tiles", 0x200000, 0x00, [
        ["stlforce.u27", 0x80000, 0xc42ef365, 0x0, SKIP_1]
        ["stlforce.u28", 0x80000, 0x6a4b7c98, 0x1, SKIP_1]
        ["stlforce.u29", 0x80000, 0x30488f44, 0x100000, SKIP_1]
        ["stlforce.u30", 0x80000, 0xcf19d43a, 0x100001, SKIP_1]
    ];
    "sprites", 0x100000, 0x00, [
        ["stlforce.u36", 0x40000, 0x037dfa9f, 0x0, NONE]
        ["stlforce.u31", 0x40000, 0x305a8eb5, 0x40000, NONE]
        ["stlforce.u32", 0x40000, 0x760e8601, 0x80000, NONE]
        ["stlforce.u33", 0x40000, 0x19415cf3, 0xc0000, NONE]
    ];
    "oki", 0x80000, 0x00, [
        ["stlforce.u1", 0x80000, 0x0a55edf1, 0x0, NONE]
    ];
    "eeprom", 0x80, 0x00, [
        ["eeprom-stlforce.bin", 0x80, 0x3fb83951, 0x0, NONE]
    ];
} }

romset! { TWINBRAT, "twinbrat", None, "Twin Brats (set 1)", "1995", "Elettronica Video-Games", DRIVER_ID, [328, 240, 58.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0xff, [
        ["12.u105", 0x20000, 0x552529b1, 0x0, SKIP_1]
        ["13.u104", 0x20000, 0x9805ba90, 0x1, SKIP_1]
    ];
    "tiles", 0x200000, 0x00, [
        ["6.bin", 0x80000, 0xaf10ddfd, 0x1, SKIP_1]
        ["7.bin", 0x80000, 0x3696345a, 0x0, SKIP_1]
        ["4.bin", 0x80000, 0x1ae8a751, 0x100001, SKIP_1]
        ["5.bin", 0x80000, 0xcf235eeb, 0x100000, SKIP_1]
    ];
    "sprites", 0x100000, 0x00, [
        ["11.bin", 0x40000, 0x00eecb03, 0x0, NONE]
        ["10.bin", 0x40000, 0x7556bee9, 0x40000, NONE]
        ["9.bin", 0x40000, 0x13194d89, 0x80000, NONE]
        ["8.bin", 0x40000, 0x79f14528, 0xc0000, NONE]
    ];
    "oki", 0x80000, 0x00, [
        ["1.bin", 0x80000, 0x76296578, 0x0, NONE]
    ];
    "eeprom", 0x80, 0x00, [
        ["eeprom-twinbrat.bin", 0x80, 0x9366263d, 0x0, NONE]
    ];
} }

romset! { TWINBRATA, "twinbrata", Some("twinbrat"), "Twin Brats (set 2)", "1995", "Elettronica Video-Games", DRIVER_ID, [328, 240, 58.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0xff, [
        ["2.u105", 0x20000, 0x33a9bb82, 0x0, SKIP_1]
        ["3.u104", 0x20000, 0xb1186a67, 0x1, SKIP_1]
    ];
    "tiles", 0x200000, 0x00, [
        ["6.bin", 0x80000, 0xaf10ddfd, 0x1, SKIP_1]
        ["7.bin", 0x80000, 0x3696345a, 0x0, SKIP_1]
        ["4.bin", 0x80000, 0x1ae8a751, 0x100001, SKIP_1]
        ["5.bin", 0x80000, 0xcf235eeb, 0x100000, SKIP_1]
    ];
    "tiles2", 0x100000, 0x00, [
        ["4.bin", 0x80000, 0x1ae8a751, 0x0, SKIP_1]
        ["5.bin", 0x80000, 0xcf235eeb, 0x1, SKIP_1]
    ];
    "sprites", 0x100000, 0x00, [
        ["11.bin", 0x40000, 0x00eecb03, 0x0, NONE]
        ["10.bin", 0x40000, 0x7556bee9, 0x40000, NONE]
        ["9.bin", 0x40000, 0x13194d89, 0x80000, NONE]
        ["8.bin", 0x40000, 0x79f14528, 0xc0000, NONE]
    ];
    "oki", 0x80000, 0x00, [
        ["1.bin", 0x80000, 0x76296578, 0x0, NONE]
    ];
    "eeprom", 0x80, 0x00, [
        ["eeprom-twinbrat.bin", 0x80, 0x9366263d, 0x0, NONE]
    ];
} }

romset! { TWINBRATB, "twinbratb", Some("twinbrat"), "Twin Brats (set 3)", "1995", "Elettronica Video-Games", DRIVER_ID, [328, 240, 58.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x100000, 0xff, [
        ["2.bin", 0x20000, 0x5e75f568, 0x0, SKIP_1]
        ["3.bin", 0x20000, 0x0e3fa9b0, 0x1, SKIP_1]
    ];
    "tiles", 0x200000, 0x00, [
        ["6.bin", 0x80000, 0xaf10ddfd, 0x1, SKIP_1]
        ["7.bin", 0x80000, 0x3696345a, 0x0, SKIP_1]
        ["4.bin", 0x80000, 0x1ae8a751, 0x100001, SKIP_1]
        ["5.bin", 0x80000, 0xcf235eeb, 0x100000, SKIP_1]
    ];
    "tiles2", 0x100000, 0x00, [
        ["4.bin", 0x80000, 0x1ae8a751, 0x0, SKIP_1]
        ["5.bin", 0x80000, 0xcf235eeb, 0x1, SKIP_1]
    ];
    "sprites", 0x100000, 0x00, [
        ["11.bin", 0x40000, 0x00eecb03, 0x0, NONE]
        ["10.bin", 0x40000, 0x7556bee9, 0x40000, NONE]
        ["9.bin", 0x40000, 0x13194d89, 0x80000, NONE]
        ["8.bin", 0x40000, 0x79f14528, 0xc0000, NONE]
    ];
    "oki", 0x80000, 0x00, [
        ["1.bin", 0x80000, 0x76296578, 0x0, NONE]
    ];
    "eeprom", 0x80, 0x00, [
        ["eeprom-twinbrat.bin", 0x80, 0x9366263d, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&STLFORCE, &TWINBRAT, &TWINBRATA, &TWINBRATB];
