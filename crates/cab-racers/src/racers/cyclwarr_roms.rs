//! ROM sets, from MAME 0.289's `src/mame/tatsumi/cyclwarr.cpp`.

use cab_rom::RomSetDesc;

use super::cyclwarr::DRIVER_ID;
use super::roms::romset;

romset! { CYCLWARR, "cyclwarr", None, "Cycle Warriors (rev C)", "1991", "Tatsumi", DRIVER_ID, [320, 240, 57.444854, Horizontal], 4, 3, false, false, {
    "master_rom", 0x200000, 0x00, [
        ["cw16c.ic77", 0x20000, 0x4d88892b, 0x0, SKIP_1]
        ["cw18c.ic98", 0x20000, 0x4ff56209, 0x1, SKIP_1]
        ["cw17b.ic78", 0x20000, 0xda998afc, 0x100000, SKIP_1]
        ["cw19b.ic99", 0x20000, 0xc15a8413, 0x100001, SKIP_1]
    ];
    "slave_rom", 0x100000, 0x00, [
        ["cw20b.ic100", 0x20000, 0x4d75292a, 0x0, SKIP_1]
        ["cw22b.ic102", 0x20000, 0x0aec0ba4, 0x1, SKIP_1]
        ["cw21.ic101", 0x20000, 0xed90d956, 0x80000, SKIP_1]
        ["cw23.ic103", 0x20000, 0x009cdc78, 0x80001, SKIP_1]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["cw26a.ic91", 0x10000, 0xf7a70e3a, 0x0, NONE]
    ];
    "sprites:sprites_l", 0x100000, 0x00, [
        ["cw00a.ic26", 0x20000, 0x058a77f1, 0x0, SKIP_3]
        ["cw08a.ic45", 0x20000, 0xf53993e7, 0x1, SKIP_3]
        ["cw02a.ic28", 0x20000, 0x4dadf3cb, 0x2, SKIP_3]
        ["cw10a.ic47", 0x20000, 0x3b7cd251, 0x3, SKIP_3]
        ["cw01a.ic27", 0x20000, 0x7c639948, 0x80000, SKIP_3]
        ["cw09a.ic46", 0x20000, 0x4ba24af5, 0x80001, SKIP_3]
        ["cw03a.ic29", 0x20000, 0x3ca6f98e, 0x80002, SKIP_3]
        ["cw11a.ic48", 0x20000, 0x5d760392, 0x80003, SKIP_3]
    ];
    "sprites:sprites_h", 0x100000, 0x00, [
        ["cw04a.ic30", 0x20000, 0xf05f594d, 0x0, SKIP_3]
        ["cw12a.ic49", 0x20000, 0x4ac07e8b, 0x1, SKIP_3]
        ["cw06a.ic32", 0x20000, 0xf628edc9, 0x2, SKIP_3]
        ["cw14a.ic51", 0x20000, 0xa9131f5f, 0x3, SKIP_3]
        ["cw05a.ic31", 0x20000, 0xc8f5faa9, 0x80000, SKIP_3]
        ["cw13a.ic50", 0x20000, 0x8091d381, 0x80001, SKIP_3]
        ["cw07a.ic33", 0x20000, 0x314579b5, 0x80002, SKIP_3]
        ["cw15a.ic52", 0x20000, 0x7ed4b721, 0x80003, SKIP_3]
    ];
    "cw_tileclut", 0x20000, 0x00, [
        ["cw27.ic128", 0x20000, 0x2db48a9e, 0x0, NONE]
    ];
    "tilerom", 0x60000, 0x00, [
        ["cw30.ic73", 0x20000, 0x331d0711, 0x0, NONE]
        ["cw29.ic72", 0x20000, 0x64dd519c, 0x20000, NONE]
        ["cw28.ic71", 0x20000, 0x3fc568ed, 0x40000, NONE]
    ];
    "oki", 0x40000, 0x00, [
        ["cw24a.ic39", 0x20000, 0x22600cba, 0x0, NONE]
        ["cw25a.ic40", 0x20000, 0x372c6bc8, 0x20000, NONE]
    ];
} }

romset! { BIGFIGHT, "bigfight", None, "Big Fight - Big Trouble In The Atlantic Ocean", "1992", "Tatsumi", DRIVER_ID, [320, 240, 57.444854, Horizontal], 4, 3, false, false, {
    "master_rom", 0x200000, 0x00, [
        ["rom16.ic77", 0x40000, 0xe7304ec8, 0x0, SKIP_1]
        ["rom17.ic98", 0x40000, 0x4cf090f6, 0x1, SKIP_1]
    ];
    "slave_rom", 0x100000, 0x00, [
        ["rom18.ic100", 0x40000, 0x49df6207, 0x0, SKIP_1]
        ["rom19.ic102", 0x40000, 0xc12aa9e9, 0x1, SKIP_1]
    ];
    "audiocpu", 0x10000, 0x00, [
        ["rom20.ic91", 0x10000, 0xb3add091, 0x0, NONE]
    ];
    "sprites:sprites_l", 0x200000, 0x00, [
        ["rom0.ic26", 0x80000, 0xa4a3c8d6, 0x0, SKIP_3]
        ["rom8.ic45", 0x80000, 0x220956ed, 0x1, SKIP_3]
        ["rom2.ic28", 0x80000, 0xc4f6d243, 0x2, SKIP_3]
        ["rom10.ic47", 0x80000, 0x0212d472, 0x3, SKIP_3]
    ];
    "sprites:sprites_h", 0x200000, 0x00, [
        ["rom4.ic30", 0x80000, 0x999ff7e9, 0x0, SKIP_3]
        ["rom12.ic49", 0x80000, 0xcb4c1f0b, 0x1, SKIP_3]
        ["rom6.ic32", 0x80000, 0xf70e2d47, 0x2, SKIP_3]
        ["rom14.ic51", 0x80000, 0x77430bc9, 0x3, SKIP_3]
    ];
    "cw_tileclut", 0x20000, 0x00, [
        ["rom21.ic128", 0x20000, 0xda027dcf, 0x0, NONE]
    ];
    "tilerom", 0x60000, 0x00, [
        ["rom24.ic73", 0x20000, 0xc564185d, 0x0, NONE]
        ["rom23.ic72", 0x20000, 0xf8bb340b, 0x20000, NONE]
        ["rom22.ic71", 0x20000, 0xfb505074, 0x40000, NONE]
    ];
    "oki", 0x40000, 0x00, [
        ["rom15.ic39", 0x40000, 0x58d136e8, 0x0, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&CYCLWARR, &BIGFIGHT];
