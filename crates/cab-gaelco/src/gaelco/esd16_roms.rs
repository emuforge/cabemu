//! ROM sets, from MAME 0.289's `src/mame/misc/esd16.cpp`.

use cab_rom::RomSetDesc;

use super::common::romset;
use super::esd16::DRIVER_ID;

romset! { MULTCHMP, "multchmp", None, "Multi Champ (World, ver. 9.6)", "1999", "ESD", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 2, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["esd7.cu02", 0x40000, 0xe25cbbfe, 0x0, SKIP_1]
        ["esd6.cu03", 0x40000, 0xe7f837f9, 0x1, SKIP_1]
    ];
    "audiocpu", 0x40000, 0x00, [
        ["esd3.su06", 0x20000, 0x7c178bd7, 0x0, NONE]
    ];
    "spr", 0x180000, 0x00, [
        ["esd17.ju06", 0x40000, 0xa69d4399, 0x0, SKIP_1]
        ["esd16.ju05", 0x40000, 0xe670a6da, 0x1, SKIP_1]
        ["esd15.ju04", 0x40000, 0x88b7a97c, 0x80000, SKIP_1]
        ["esd14.ju03", 0x40000, 0xa6122225, 0x80001, SKIP_1]
        ["esd13.ju07", 0x40000, 0x22071594, 0x100000, SKIP_1]
    ];
    "bgs", 0x400000, 0x00, [
        ["esd9.fu28", 0x80000, 0x6652c04a, 0x0, SKIP_3]
        ["esd7.fu26", 0x80000, 0xa783a003, 0x1, SKIP_3]
        ["esd11.fu29", 0x80000, 0x9bafd8ee, 0x2, SKIP_3]
        ["esd5.fu27", 0x80000, 0x299f32c2, 0x3, SKIP_3]
        ["esd10.fu31", 0x80000, 0xd815974b, 0x200000, SKIP_3]
        ["esd8.fu30", 0x80000, 0x22861af2, 0x200001, SKIP_3]
        ["esd12.fu33", 0x80000, 0xc6b86001, 0x200002, SKIP_3]
        ["esd6.fu32", 0x80000, 0xe2689bb2, 0x200003, SKIP_3]
    ];
    "oki", 0x40000, 0x00, [
        ["esd4.su10", 0x20000, 0x6e741fcd, 0x0, NONE]
    ];
} }

romset! { MCHAMPDX, "mchampdx", None, "Multi Champ Deluxe (ver. 0106, 06/01/2000)", "2000", "ESD", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 2, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["ver0106_esd2.cu02", 0x40000, 0xea98b3fd, 0x0, SKIP_1]
        ["ver0106_esd1.cu03", 0x40000, 0xc6e4546b, 0x1, SKIP_1]
    ];
    "audiocpu", 0x40000, 0x00, [
        ["esd3.su06", 0x40000, 0x1b22568c, 0x0, NONE]
    ];
    "spr", 0x600000, 0x00, [
        ["ver0106_ju02.bin", 0x200000, 0xb27a4977, 0x0, NONE]
        ["ver0106_ju01.bin", 0x200000, 0x55841d90, 0x200000, NONE]
        ["ver0106_esd5.ju07", 0x40000, 0x7a3ac887, 0x400000, SKIP_1]
    ];
    "bgs", 0x400000, 0x00, [
        ["rom.fu35", 0x200000, 0xba46f3dc, 0x0, GROUP_2_SKIP_2]
        ["rom.fu34", 0x200000, 0x2895cf09, 0x2, GROUP_2_SKIP_2]
    ];
    "oki", 0x40000, 0x00, [
        ["esd4.su10", 0x40000, 0x2fbe94ab, 0x0, NONE]
    ];
    "eeprom", 0x80, 0x00, [
        ["eeprom", 0x80, 0x646b2f53, 0x0, SWAP_16]
    ];
} }

romset! { HEDPANIC, "hedpanic", None, "Head Panic (ver. 0117, 17/01/2000)", "2000", "ESD", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 2, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["esd2.cu03", 0x40000, 0x7c7be3bb, 0x0, SKIP_1]
        ["esd1.cu02", 0x40000, 0x42405e9d, 0x1, SKIP_1]
    ];
    "audiocpu", 0x40000, 0x00, [
        ["esd3.su06", 0x40000, 0xa88d4424, 0x0, NONE]
    ];
    "spr", 0x600000, 0x00, [
        ["esd7.ju02", 0x200000, 0x055d525f, 0x0, NONE]
        ["esd6.ju01", 0x200000, 0x5858372c, 0x200000, NONE]
        ["esd5.ju07", 0x80000, 0xbd785921, 0x400000, SKIP_1]
    ];
    "bgs", 0x400000, 0x00, [
        ["esd8.fu35", 0x200000, 0x23aceb4f, 0x0, GROUP_2_SKIP_2]
        ["esd9.fu34", 0x200000, 0x76b46cd2, 0x2, GROUP_2_SKIP_2]
    ];
    "oki", 0x40000, 0x00, [
        ["esd4.su10", 0x20000, 0x3c11c590, 0x0, NONE]
    ];
    "eeprom", 0x80, 0x00, [
        ["hedpanic.nv", 0x80, 0xe91f4038, 0x0, NONE]
    ];
} }

romset! { HEDPANICO, "hedpanico", Some("hedpanic"), "Head Panic (ver. 0615, 15/06/1999)", "1999", "ESD", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 2, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["esd2.rom", 0x40000, 0x70b08424, 0x0, SKIP_1]
        ["esd1.rom", 0x40000, 0x4e0682c5, 0x1, SKIP_1]
    ];
    "audiocpu", 0x40000, 0x00, [
        ["esd3.su06", 0x40000, 0xa88d4424, 0x0, NONE]
    ];
    "spr", 0x600000, 0x00, [
        ["sm1.ju01", 0x200000, 0x8083813f, 0x0, NONE]
        ["sm2.ju02", 0x200000, 0x7a9610e4, 0x200000, NONE]
        ["esd5.rom", 0x80000, 0x82c5727f, 0x400000, SKIP_1]
    ];
    "bgs", 0x400000, 0x00, [
        ["sm3.fu35", 0x200000, 0x94dd4cfc, 0x0, GROUP_2_SKIP_2]
        ["sm4.fu34", 0x200000, 0x6da0fb9e, 0x2, GROUP_2_SKIP_2]
    ];
    "oki", 0x40000, 0x00, [
        ["esd4.rom", 0x20000, 0xd7ca6806, 0x0, NONE]
    ];
    "eeprom", 0x80, 0x00, [
        ["hedpanic.nv", 0x80, 0xe91f4038, 0x0, NONE]
    ];
} }

romset! { DELUXE5, "deluxe5", None, "Deluxe 5 (ver. 0107, 07/01/2000, set 1)", "2000", "ESD", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 2, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["esd2.cu02", 0x40000, 0xd077dc13, 0x0, SKIP_1]
        ["esd1.cu03", 0x40000, 0x15d6644f, 0x1, SKIP_1]
    ];
    "audiocpu", 0x40000, 0x00, [
        ["esd3.su06", 0x40000, 0x31de379a, 0x0, NONE]
    ];
    "spr", 0x180000, 0x00, [
        ["am27c020.ju06", 0x40000, 0x8b853bce, 0x0, SKIP_1]
        ["am27c020.ju05", 0x40000, 0xbbe81779, 0x1, SKIP_1]
        ["am27c020.ju04", 0x40000, 0x40fa2c2f, 0x80000, SKIP_1]
        ["am27c020.ju03", 0x40000, 0xaa130fd3, 0x80001, SKIP_1]
        ["am27c020.ju07", 0x40000, 0xd414c3af, 0x100000, SKIP_1]
    ];
    "bgs", 0x400000, 0x00, [
        ["fu35", 0x200000, 0xae10242a, 0x0, GROUP_2_SKIP_2]
        ["fu34", 0x200000, 0x248b8c05, 0x2, GROUP_2_SKIP_2]
    ];
    "oki", 0x40000, 0x00, [
        ["esd4.su10", 0x20000, 0x23f2b7d9, 0x0, NONE]
    ];
    "eeprom", 0x80, 0x00, [
        ["eeprom", 0x80, 0x4539a8a0, 0x0, SWAP_16]
    ];
} }

romset! { TANGTANG, "tangtang", None, "Tang Tang (ver. 0526, 26/05/2000, set 1)", "2000", "ESD", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 2, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["esd2.cu02", 0x40000, 0xb6dd6e3d, 0x0, SKIP_1]
        ["esd1.cu03", 0x40000, 0xb6c0f2f4, 0x1, SKIP_1]
    ];
    "audiocpu", 0x40000, 0x00, [
        ["esd3.su06", 0x40000, 0xd48ecc5c, 0x0, NONE]
    ];
    "spr", 0x180000, 0x00, [
        ["xju07.bin", 0x40000, 0x556acac3, 0x0, SKIP_1]
        ["xju06.bin", 0x40000, 0x01f59ff7, 0x1, SKIP_1]
        ["xju05.bin", 0x40000, 0x679302cf, 0x80000, SKIP_1]
        ["xju04.bin", 0x40000, 0xf999b9d7, 0x80001, SKIP_1]
        ["xju08.bin", 0x40000, 0xecc2d8c7, 0x100000, SKIP_1]
    ];
    "bgs", 0x400000, 0x00, [
        ["fu35.bin", 0x200000, 0x84f3f833, 0x0, GROUP_2_SKIP_2]
        ["fu34.bin", 0x200000, 0xbf91f543, 0x2, GROUP_2_SKIP_2]
    ];
    "oki", 0x40000, 0x00, [
        ["esd4.su10", 0x20000, 0xf2dfb02d, 0x0, NONE]
    ];
    "eeprom", 0x80, 0x00, [
        ["eeprom", 0x80, 0x00514989, 0x0, SWAP_16]
    ];
} }

romset! { SWATPOLC, "swatpolc", None, "SWAT Police", "2001", "ESD", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["esd.cu02", 0x40000, 0x29e0c126, 0x0, SKIP_1]
        ["esd.cu03", 0x40000, 0x1070208b, 0x1, SKIP_1]
    ];
    "audiocpu", 0x40000, 0x00, [
        ["esd3.su06", 0x40000, 0x80e97dbe, 0x0, NONE]
    ];
    "spr", 0x300000, 0x00, [
        ["esd4.ju06", 0x80000, 0xbde1b130, 0x0, SKIP_1]
        ["esd3.ju05", 0x80000, 0xe8d9c092, 0x1, SKIP_1]
        ["esd2.ju04", 0x80000, 0x9c1752f2, 0x100000, SKIP_1]
        ["esd1.ju03", 0x80000, 0x17fcc5e7, 0x100001, SKIP_1]
        ["esd5.ju07", 0x80000, 0xd2c27f03, 0x200000, SKIP_1]
    ];
    "bgs", 0x400000, 0x00, [
        ["fu35", 0x200000, 0xc55897c5, 0x0, GROUP_2_SKIP_2]
        ["fu34", 0x200000, 0x7117a6a2, 0x2, GROUP_2_SKIP_2]
    ];
    "oki", 0x40000, 0x00, [
        ["at27c020.su10", 0x40000, 0xc43efec2, 0x0, NONE]
    ];
} }

romset! { JUMPPOP, "jumppop", None, "Jumping Pop (set 1)", "2001", "ESD", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 2, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["68k_prg.bin", 0x80000, 0x123536b9, 0x0, SWAP_16]
    ];
    "audiocpu", 0x80000, 0x00, [
        ["z80_prg.bin", 0x40000, 0xa88d4424, 0x0, NONE]
    ];
    "spr", 0x200000, 0x00, [
        ["sp0.bin", 0x100000, 0x7c5d0633, 0x0, NONE]
        ["sp1.bin", 0x100000, 0x7eae782e, 0x100000, NONE]
    ];
    "bgs", 0x200000, 0x00, [
        ["bg1.bin", 0x100000, 0x5b37f943, 0x0, GROUP_2_SKIP_2]
        ["bg0.bin", 0x100000, 0x35a1363d, 0x2, GROUP_2_SKIP_2]
    ];
    "oki", 0x80000, 0x00, [
        ["samples.bin", 0x40000, 0x066f30a7, 0x0, NONE]
    ];
} }

romset! { FANTSTRY, "fantstry", None, "Fantasy Story (set 1)", "2002", "Z Soft", DRIVER_ID, [320, 240, 60.0, Horizontal], 2, 3, false, false, {
    "maincpu", 0x80000, 0x00, [
        ["system_rom", 0x80000, 0x3d7f19ce, 0x0, SWAP_16]
    ];
    "okisfx", 0x40000, 0x00, [
        ["voice_rom", 0x40000, 0x3353e8df, 0x0, NONE]
    ];
    "okimusic", 0x200000, 0x00, [
        ["sound_rom", 0x200000, 0x46e3c7fd, 0x0, NONE]
    ];
    "bgs", 0x400000, 0x00, [
        ["graphics_rom_4", 0x200000, 0x82d5104a, 0x0, GROUP_2_SKIP_2]
        ["graphics_rom_5", 0x200000, 0x9178c370, 0x2, GROUP_2_SKIP_2]
    ];
    "spr", 0x300000, 0x00, [
        ["graphics_rom_3", 0x100000, 0x1bd2b5fc, 0x0, SWAP_16]
        ["graphics_rom_2", 0x100000, 0x2020add8, 0x100000, SWAP_16]
        ["graphics_rom_1", 0x80000, 0xc8caa752, 0x200000, SKIP_1]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &MULTCHMP, &MCHAMPDX, &HEDPANIC, &HEDPANICO, &DELUXE5, &TANGTANG, &SWATPOLC, &JUMPPOP,
    &FANTSTRY,
];
