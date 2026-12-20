//! ROM sets, from MAME 0.289's `src/mame/konami/tmnt2.cpp`.

use cab_rom::RomSetDesc;

use super::prmrsocr::DRIVER_ID;
use cab_gaelco::romset;

romset! { PRMRSOCR, "prmrsocr", None, "Premier Soccer (ver EAB)", "1993", "Konami", DRIVER_ID, [288, 224, 59.1856, Horizontal], 2, 3, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["101eab08.1h", 0x40000, 0x47208de6, 0x0, SKIP_1]
        ["101eab07.4h", 0x40000, 0x5f408eca, 0x1, SKIP_1]
    ];
    "audiocpu", 0x20000, 0x00, [
        ["101c05.5e", 0x20000, 0x02c3679f, 0x0, NONE]
    ];
    "k052109", 0x80000, 0x00, [
        ["101a12.12l", 0x40000, 0x33530d7f, 0x0, SKIP_1]
        ["101a11.12k", 0x40000, 0x7f773271, 0x1, SKIP_1]
    ];
    "k053245", 0x400000, 0x00, [
        ["101a09.3l", 0x200000, 0xb6a1b424, 0x0, SKIP_1]
        ["101a10.8l", 0x200000, 0xbbd58adc, 0x1, SKIP_1]
    ];
    "zoom", 0x80000, 0x00, [
        ["101a03.18f", 0x80000, 0x59a1a91c, 0x0, NONE]
    ];
    "zoomtmap", 0x40000, 0x00, [
        ["101a01.18d", 0x20000, 0x716f910f, 0x0, NONE]
        ["101a02.16d", 0x20000, 0x222869c7, 0x20000, NONE]
    ];
    "k054539", 0x200000, 0x00, [
        ["101a06.1d", 0x200000, 0x4f48e043, 0x0, NONE]
    ];
    "eeprom", 0x80, 0x00, [
        ["prmrsocr_eab.nv", 0x80, 0xdaf60801, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&PRMRSOCR];
