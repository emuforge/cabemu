//! ROM sets, from MAME 0.289's `src/mame/misc/shangkid.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Shanghai Kid.
pub static SHANGKID: RomSetDesc = RomSetDesc {
    shortname: "shangkid",
    parent: None,
    bios: None,
    description: "Shanghai Kid",
    year: "1985",
    manufacturer: "Taiyo System (Data East license)",
    driver_id: "shangkid",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x12000,
            0x00,
            &[
                rom("cr00ic02.bin", 0x0, 0x4000, 0x2E420377),
                rom("cr01ic03.bin", 0x4000, 0x4000, 0x161CD358),
                rom("cr02ic04.bin", 0x8000, 0x2000, 0x85B6E455),
                rom("cr03ic05.bin", 0x10000, 0x2000, 0x3B383863),
            ],
        ),
        region(
            "bbx",
            0x10000,
            0x00,
            &[
                rom("bbx.bin", 0x0, 0x2000, 0x560C0ABD),
                rom("cr04ic31.bin", 0x2000, 0x2000, 0xCB207885),
                rom("cr05ic32.bin", 0x4000, 0x4000, 0xCF3B8D55),
                rom("cr06ic33.bin", 0x8000, 0x2000, 0x0F3BDBD8),
            ],
        ),
        region(
            "audiocpu",
            0x1e000,
            0x00,
            &[
                rom("cr11ic51.bin", 0x0, 0x4000, 0x2E2D6AFE),
                rom("cr12ic43.bin", 0x4000, 0x4000, 0xDD29A0C8),
                rom("cr13ic44.bin", 0x8000, 0x4000, 0x879D0DE0),
                rom("cr07ic47.bin", 0x10000, 0x4000, 0x20540F7C),
                rom("cr08ic48.bin", 0x14000, 0x2000, 0x392F24DB),
                rom("cr09ic49.bin", 0x18000, 0x4000, 0xD50C96A8),
                rom("cr10ic50.bin", 0x1c000, 0x2000, 0x873A5F2D),
            ],
        ),
        region(
            "tiles",
            0x4000,
            0x00,
            &[
                rom("cr20ic21.bin", 0x0, 0x2000, 0xEB3CBB11),
                rom("cr21ic22.bin", 0x2000, 0x2000, 0x7C6E75F4),
            ],
        ),
        region(
            "sprites",
            0x18000,
            0x00,
            &[
                rom("cr14i114.bin", 0x0, 0x4000, 0xEE1F348F),
                rom("cr15i113.bin", 0x4000, 0x4000, 0xA46398BD),
                rom("cr16i112.bin", 0x8000, 0x4000, 0xCBED446C),
                rom("cr17i111.bin", 0xc000, 0x4000, 0xB0A44330),
                rom("cr18ic99.bin", 0x10000, 0x4000, 0xFF7EFD7C),
                rom("cr19i100.bin", 0x14000, 0x4000, 0xF948F829),
            ],
        ),
        region(
            "proms",
            0xa80,
            0x00,
            &[
                rom("cr31ic36.bin", 0x0, 0x100, 0x9439590B),
                rom("cr30ic35.bin", 0x100, 0x100, 0x324E295E),
                rom("cr28ic27.bin", 0x200, 0x100, 0x375CBA96),
                rom("cr29ic28.bin", 0x300, 0x100, 0x7CA273C1),
                rom("cr32ic69.bin", 0x400, 0x200, 0x410D6F86),
                rom("cr33-108.bin", 0x600, 0x200, 0xD33C02AE),
                rom("cr26ic12.bin", 0x800, 0x100, 0x85B5E958),
                rom("cr27ic15.bin", 0x900, 0x100, 0xF7A19FE2),
                rom("cr25ic8.bin", 0xa00, 0x20, 0xC85E09AD),
                rom("cr22ic8.bin", 0xa20, 0x20, 0x1A7E0B06),
                rom("cr23ic22.bin", 0xa40, 0x20, 0xEFB5F265),
                rom("cr24ic42.bin", 0xa60, 0x20, 0x823878AA),
            ],
        ),
    ],
};

/// Chinese Hero.
pub static CHINHERO: RomSetDesc = RomSetDesc {
    shortname: "chinhero",
    parent: None,
    bios: None,
    description: "Chinese Hero",
    year: "1984",
    manufacturer: "Taiyo System",
    driver_id: "shangkid",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("ic2.1", 0x0, 0x2000, 0x8974BAC4),
                rom("ic3.2", 0x2000, 0x2000, 0x9B7A02FE),
                rom("ic4.3", 0x4000, 0x2000, 0xE86D4195),
                rom("ic5.4", 0x6000, 0x2000, 0x2B629D2C),
                rom("ic6.5", 0x8000, 0x2000, 0x35BF4A4F),
            ],
        ),
        region(
            "bbx",
            0x10000,
            0x00,
            &[rom("ic31.6", 0x0, 0x2000, 0x7C56927B), rom("ic32.7", 0x2000, 0x2000, 0xD67B8045)],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("ic47.8", 0x0, 0x2000, 0x3C396062),
                rom("ic48.9", 0x2000, 0x2000, 0xB14F2BAB),
                rom("ic49.10", 0x4000, 0x2000, 0x8C0E43D1),
            ],
        ),
        region(
            "tiles",
            0x4000,
            0x00,
            &[rom("ic21.11", 0x0, 0x2000, 0x3A37FB45), rom("ic22.12", 0x2000, 0x2000, 0xBC21C002)],
        ),
        region(
            "sprites",
            0x6000,
            0x00,
            &[
                rom("ic114.18", 0x0, 0x2000, 0xFC4183A8),
                rom("ic113.17", 0x2000, 0x2000, 0xD713D7FE),
                rom("ic99.13", 0x4000, 0x2000, 0xA8E2A3F4),
            ],
        ),
        region(
            "sprites_2",
            0x6000,
            0x00,
            &[
                rom("ic112.16", 0x0, 0x2000, 0xDD5170CA),
                rom("ic111.15", 0x2000, 0x2000, 0x20F6052E),
                rom("ic110.14", 0x4000, 0x2000, 0x9BC2D568),
            ],
        ),
        region(
            "proms",
            0xa80,
            0x00,
            &[
                rom("v_ic36_r", 0x0, 0x100, 0x16AE1692),
                rom("v_ic35_g", 0x100, 0x100, 0xB3D0A074),
                rom("v_ic27_b", 0x200, 0x100, 0x353A2D11),
                rom("v_ic28_m", 0x300, 0x100, 0x7CA273C1),
                rom("v_ic69", 0x400, 0x200, 0x410D6F86),
                rom("v_ic108", 0x600, 0x200, 0xD33C02AE),
                rom("v_ic12", 0x800, 0x100, 0x0DE07E89),
                rom("v_ic15_p", 0x900, 0x100, 0x7E0A0581),
                rom("v_ic8", 0xa00, 0x20, 0x4C62974D),
                rom("ic8", 0xa20, 0x20, 0x84BCD9AF),
                rom("ic22", 0xa40, 0x20, 0x84BCD9AF),
                rom("ic42", 0xa60, 0x20, 0x2CCFE10A),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SHANGKID, &CHINHERO];
