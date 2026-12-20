//! The Seibu SPI sets, from MAME's `seibu/seibuspi.cpp` (BSD-3-Clause).
//!
//! The program, sprite and Z80 regions are laid out as the processors see them. In `chars` and
//! `tiles` the chips lie one after another, each 24-bit word's parts apart, and `graphics.rs` puts
//! them together; `sound01` has the cartridge's sample chips one after another, and
//! `sound_rom.rs` maps them.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// The driver of the cartridges.
pub const DRIVER_ID: &str = "seibu_spi";
/// The driver of the single boards.
pub const SINGLE_DRIVER_ID: &str = "seibu_spi_single";

/// 28.63636 MHz / 4 over 448 x 296 dots.
const REFRESH_HZ: f64 = 28_636_363.0 / 4.0 / (448.0 * 296.0);

const fn screen(orientation: Orientation) -> ScreenSpec {
    ScreenSpec { width: 320, height: 240, refresh_hz: REFRESH_HZ, orientation }
}

const fn rom(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

/// A byte in every fourth.
const fn byte4(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::SKIP_3 }
}

/// A word in every other.
const fn word4(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::GROUP_2_SKIP_2 }
}

const fn region(
    name: &'static str,
    total_size: usize,
    fill_byte: u8,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte, entries }
}

static RDFT: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x200000,
        0x0,
        &[
            byte4("raiden-fi_prg0_121196.u0211", 0x0, 0x80000, 0xadcb5dbc),
            byte4("raiden-fi_prg1_121196.u0212", 0x1, 0x80000, 0x60c5b92e),
            byte4("raiden-fi_prg2_121196.u0210", 0x2, 0x80000, 0x44b86db5),
            byte4("raiden-fi_prg3_121196.u029", 0x3, 0x80000, 0xe70727ce),
        ],
    ),
    region(
        "chars",
        0x30000,
        0xff,
        &[
            rom("seibu_5.u0423", 0x0, 0x10000, 0x8f8d4e14),
            rom("seibu_6.u0424", 0x10000, 0x10000, 0x6ac64968),
            rom("seibu_7.u048", 0x20000, 0x10000, 0x4d87e1ea),
        ],
    ),
    region(
        "tiles",
        0x600000,
        0xff,
        &[
            rom("gun_dogs_bg1-d.u0415", 0x0, 0x200000, 0x6a68054c),
            rom("gun_dogs_bg1-p.u0410", 0x200000, 0x100000, 0x3400794a),
            rom("gun_dogs_bg2-d.u0424", 0x300000, 0x200000, 0x61cd2991),
            rom("gun_dogs_bg2-p.u049", 0x500000, 0x100000, 0x502d5799),
        ],
    ),
    region(
        "sprites",
        0xc00000,
        0x0,
        &[
            rom("gun_dogs_obj-1.u0322", 0x0, 0x400000, 0x59d86c99),
            rom("gun_dogs_obj-2.u0324", 0x400000, 0x400000, 0x1ceb0b6f),
            rom("gun_dogs_obj-3.u0323", 0x800000, 0x400000, 0x36e93234),
        ],
    ),
    region(
        "sound01",
        0x280000,
        0x0,
        &[
            rom("gun_dogs_pcm.u0217", 0x0, 0x200000, 0x31253ad7),
            rom("seibu_8.u0216", 0x200000, 0x80000, 0xf88cb6e4),
        ],
    ),
    region(
        "soundflash1",
        0x100000,
        0x0,
        &[rom("flash0_blank_region80.u1053", 0x0, 0x100000, 0xe2adaff5)],
    ),
];

static RDFTUA: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x200000,
        0x0,
        &[
            byte4("seibu_1.u0211", 0x0, 0x80000, 0xddbadc30),
            byte4("raiden-f_prg2.u0212", 0x1, 0x80000, 0x58ccb10c),
            word4("raiden-f_prg34.u0219", 0x2, 0x100000, 0x63f01d17),
        ],
    ),
    region(
        "chars",
        0x30000,
        0xff,
        &[
            rom("raiden-f_fix.u0425", 0x0, 0x20000, 0x2be2936b),
            rom("seibu_7.u048", 0x20000, 0x10000, 0x4d87e1ea),
        ],
    ),
    region(
        "tiles",
        0x600000,
        0xff,
        &[
            rom("gun_dogs_bg1-d.u0415", 0x0, 0x200000, 0x6a68054c),
            rom("gun_dogs_bg1-p.u0410", 0x200000, 0x100000, 0x3400794a),
            rom("gun_dogs_bg2-d.u0424", 0x300000, 0x200000, 0x61cd2991),
            rom("gun_dogs_bg2-p.u049", 0x500000, 0x100000, 0x502d5799),
        ],
    ),
    region(
        "sprites",
        0xc00000,
        0x0,
        &[
            rom("gun_dogs_obj-1.u0322", 0x0, 0x400000, 0x59d86c99),
            rom("gun_dogs_obj-2.u0324", 0x400000, 0x400000, 0x1ceb0b6f),
            rom("gun_dogs_obj-3.u0323", 0x800000, 0x400000, 0x36e93234),
        ],
    ),
    region("sound01", 0x280000, 0x0, &[rom("raiden-f_pcm2.u0217", 0x0, 0x200000, 0x3f8d4a48)]),
    region(
        "soundflash1",
        0x100000,
        0x0,
        &[rom("flash0_blank_region10.u1053", 0x0, 0x100000, 0x4319d998)],
    ),
];

static RDFT2: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x200000,
        0x0,
        &[
            byte4("prg0.tun", 0x0, 0x80000, 0x3cb3fdca),
            byte4("prg1.bin", 0x1, 0x80000, 0xcab55d88),
            byte4("prg2.bin", 0x2, 0x80000, 0x83758b0e),
            byte4("prg3.bin", 0x3, 0x80000, 0x084fb5e4),
        ],
    ),
    region(
        "chars",
        0x30000,
        0xff,
        &[
            rom("fix1.u0518", 0x0, 0x10000, 0x69b7899b),
            rom("fix0.u0524", 0x10000, 0x10000, 0x6fdf4cf6),
            rom("fixp.u0514", 0x20000, 0x10000, 0x99a5fece),
        ],
    ),
    region(
        "tiles",
        0xc00000,
        0xff,
        &[
            rom("bg-1d.u0535", 0x0, 0x400000, 0x6143f576),
            rom("bg-1p.u0537", 0x400000, 0x200000, 0x55e64ef7),
            rom("bg-2d.u0536", 0x600000, 0x400000, 0xc607a444),
            rom("bg-2p.u0538", 0xa00000, 0x200000, 0xf0830248),
        ],
    ),
    region(
        "sprites",
        0x1200000,
        0x0,
        &[
            rom("obj3.u0434", 0x0, 0x400000, 0xe08f42dc),
            rom("obj3b.u0433", 0x400000, 0x200000, 0x1b6a523c),
            rom("obj2.u0431", 0x600000, 0x400000, 0x7aeadd8e),
            rom("obj2b.u0432", 0xa00000, 0x200000, 0x5d790a5d),
            rom("obj1.u0429", 0xc00000, 0x400000, 0xc2c50f02),
            rom("obj1b.u0430", 0x1000000, 0x200000, 0x5259321f),
        ],
    ),
    region(
        "sound01",
        0x280000,
        0x0,
        &[
            rom("pcm.u0217", 0x0, 0x200000, 0x2edc30b5),
            rom("sound1.u0222", 0x200000, 0x80000, 0xb7bd3703),
        ],
    ),
    region(
        "soundflash1",
        0x100000,
        0x0,
        &[rom("flash0_blank_region80.u1053", 0x0, 0x100000, 0xe2adaff5)],
    ),
];

static RFJET: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x200000,
        0x0,
        &[
            byte4("prg0.u0211", 0x0, 0x80000, 0xe5a3b304),
            byte4("prg1.u0212", 0x1, 0x80000, 0x395e6da7),
            byte4("prg2.u0221", 0x2, 0x80000, 0x82f7a57e),
            byte4("prg3.u0220", 0x3, 0x80000, 0xcbdf100d),
        ],
    ),
    region(
        "chars",
        0x30000,
        0xff,
        &[
            rom("fix1.u0518", 0x0, 0x10000, 0xbded85e7),
            rom("fix0.u0524", 0x10000, 0x10000, 0x8bc080be),
            rom("fixp.u0514", 0x20000, 0x10000, 0x015d0748),
        ],
    ),
    region(
        "tiles",
        0x900000,
        0xff,
        &[
            rom("bg-1d.u0543", 0x0, 0x400000, 0xedfd96da),
            rom("bg-1p.u0544", 0x400000, 0x200000, 0xa4cc4631),
            rom("bg-2d.u0545", 0x600000, 0x200000, 0x731fbb59),
            rom("bg-2p.u0546", 0x800000, 0x100000, 0x03652c25),
        ],
    ),
    region(
        "sprites",
        0x1800000,
        0x0,
        &[
            rom("obj-1.u0442", 0x0, 0x800000, 0x58a59896),
            rom("obj-2.u0443", 0x800000, 0x800000, 0xa121d1e3),
            rom("obj-3.u0444", 0x1000000, 0x800000, 0xbc2c0c63),
        ],
    ),
    region(
        "sound01",
        0x280000,
        0x0,
        &[
            rom("pcm-d.u0227", 0x0, 0x200000, 0x8ee3ff45),
            rom("sound1.u0222", 0x200000, 0x80000, 0xd4fc3da1),
        ],
    ),
    region(
        "soundflash1",
        0x100000,
        0x0,
        &[rom("flash0_blank_region80.u1053", 0x0, 0x100000, 0xe2adaff5)],
    ),
];

static VIPRP1: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x200000,
        0x0,
        &[
            byte4("seibu1.211", 0x0, 0x80000, 0xe5caf4ff),
            byte4("seibu2.212", 0x1, 0x80000, 0x688a998e),
            byte4("seibu3.210", 0x2, 0x80000, 0x990fa76a),
            byte4("seibu4.29", 0x3, 0x80000, 0x13e3e343),
        ],
    ),
    region(
        "chars",
        0x30000,
        0xff,
        &[
            rom("seibu5.u0413", 0x0, 0x20000, 0x5ece677c),
            rom("seibu6.u048", 0x20000, 0x10000, 0x44844ef8),
        ],
    ),
    region(
        "tiles",
        0x600000,
        0xff,
        &[
            rom("v_bg-11.415", 0x0, 0x200000, 0x6fc96736),
            rom("v_bg-12.415", 0x200000, 0x100000, 0xd3c7281c),
            rom("v_bg-21.410", 0x300000, 0x100000, 0xd65b4318),
            rom("v_bg-22.416", 0x400000, 0x80000, 0x24a0a23a),
        ],
    ),
    region(
        "sprites",
        0xc00000,
        0x0,
        &[
            rom("v_obj-1.322", 0x0, 0x400000, 0x3be5b631),
            rom("v_obj-2.324", 0x400000, 0x400000, 0x924153b4),
            rom("v_obj-3.323", 0x800000, 0x400000, 0xe9fb9062),
        ],
    ),
    region("sound01", 0x280000, 0x0, &[rom("v_pcm.215", 0x0, 0x100000, 0xe3111b60)]),
    region(
        "soundflash1",
        0x100000,
        0x0,
        &[rom("flash0_blank_regionbe.u1053", 0x0, 0x100000, 0xa4c181d0)],
    ),
];

static SENKYU: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x200000,
        0x0,
        &[
            byte4("fb_1.211", 0x100000, 0x40000, 0x20a3e5db),
            byte4("fb_2.212", 0x100001, 0x40000, 0x38e90619),
            byte4("fb_3.210", 0x100002, 0x40000, 0x226f0429),
            byte4("fb_4.29", 0x100003, 0x40000, 0xb46d66b7),
        ],
    ),
    region(
        "chars",
        0x30000,
        0xff,
        &[rom("fb_6.413", 0x0, 0x20000, 0xb57115c9), rom("fb_5.48", 0x20000, 0x10000, 0x440a9ae3)],
    ),
    region(
        "tiles",
        0x300000,
        0xff,
        &[
            rom("fb_bg-1d.415", 0x0, 0x200000, 0xeae7a1fc),
            rom("fb_bg-1p.410", 0x200000, 0x100000, 0xb46e774e),
        ],
    ),
    region(
        "sprites",
        0xc00000,
        0x0,
        &[
            rom("fb_obj-1.322", 0x0, 0x400000, 0x29f86f68),
            rom("fb_obj-2.324", 0x400000, 0x400000, 0xc9e3130b),
            rom("fb_obj-3.323", 0x800000, 0x400000, 0xf6c3bc49),
        ],
    ),
    region(
        "sound01",
        0x280000,
        0x0,
        &[
            rom("fb_pcm-1.215", 0x0, 0x100000, 0x1d83891c),
            rom("fb_7.216", 0x200000, 0x80000, 0x874d7b59),
        ],
    ),
    region(
        "soundflash1",
        0x100000,
        0x0,
        &[rom("flash0_blank_region01.u1053", 0x0, 0x100000, 0x7ae7ab76)],
    ),
];

static BATLBALL: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x200000,
        0x0,
        &[
            byte4("1.211", 0x100000, 0x40000, 0xd4e48f89),
            byte4("2.212", 0x100001, 0x40000, 0x3077720b),
            byte4("3.210", 0x100002, 0x40000, 0x520d31e1),
            byte4("4.029", 0x100003, 0x40000, 0x22419b78),
        ],
    ),
    region(
        "chars",
        0x30000,
        0xff,
        &[rom("fb_6.413", 0x0, 0x20000, 0xb57115c9), rom("fb_5.48", 0x20000, 0x10000, 0x440a9ae3)],
    ),
    region(
        "tiles",
        0x300000,
        0xff,
        &[
            rom("fb_bg-1d.415", 0x0, 0x200000, 0xeae7a1fc),
            rom("fb_bg-1p.410", 0x200000, 0x100000, 0xb46e774e),
        ],
    ),
    region(
        "sprites",
        0xc00000,
        0x0,
        &[
            rom("fb_obj-1.322", 0x0, 0x400000, 0x29f86f68),
            rom("fb_obj-2.324", 0x400000, 0x400000, 0xc9e3130b),
            rom("fb_obj-3.323", 0x800000, 0x400000, 0xf6c3bc49),
        ],
    ),
    region(
        "sound01",
        0x280000,
        0x0,
        &[
            rom("fb_pcm-1.215", 0x0, 0x100000, 0x1d83891c),
            rom("fb_7.216", 0x200000, 0x80000, 0x874d7b59),
        ],
    ),
    region(
        "soundflash1",
        0x100000,
        0x0,
        &[rom("flash0_blank_region80.u1053", 0x0, 0x100000, 0xe2adaff5)],
    ),
];

static RDFTS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x200000,
        0x0,
        &[
            byte4("seibu_1.u0259", 0x0, 0x80000, 0xe278dddd),
            byte4("raiden-f_prg2.u0258", 0x1, 0x80000, 0x58ccb10c),
            word4("raiden-f_prg34.u0262", 0x2, 0x100000, 0x63f01d17),
        ],
    ),
    region("audiocpu", 0x40000, 0x0, &[rom("seibu_zprg.u1139", 0x0, 0x20000, 0xc1fda3e8)]),
    region(
        "chars",
        0x30000,
        0xff,
        &[
            rom("raiden-f_fix.u0535", 0x0, 0x20000, 0x2be2936b),
            rom("seibu_fix2.u0528", 0x20000, 0x10000, 0x4d87e1ea),
        ],
    ),
    region(
        "tiles",
        0x600000,
        0xff,
        &[
            rom("gun_dogs_bg1-d.u0526", 0x0, 0x200000, 0x6a68054c),
            rom("gun_dogs_bg1-p.u0531", 0x200000, 0x100000, 0x3400794a),
            rom("gun_dogs_bg2-d.u0534", 0x300000, 0x200000, 0x61cd2991),
            rom("gun_dogs_bg2-p.u0530", 0x500000, 0x100000, 0x502d5799),
        ],
    ),
    region(
        "sprites",
        0xc00000,
        0x0,
        &[
            rom("gun_dogs_obj-1.u0322", 0x0, 0x400000, 0x59d86c99),
            rom("gun_dogs_obj-2.u0324", 0x400000, 0x400000, 0x1ceb0b6f),
            rom("gun_dogs_obj-3.u0323", 0x800000, 0x400000, 0x36e93234),
        ],
    ),
    region("ymf", 0x200000, 0x0, &[rom("raiden-f_pcm2.u0975", 0x0, 0x200000, 0x3f8d4a48)]),
];

static RDFT2US: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x200000,
        0x0,
        &[
            byte4("prg0.u0259", 0x0, 0x80000, 0xff3eeec1),
            byte4("prg1.u0258", 0x1, 0x80000, 0xe2cf77d6),
            byte4("prg2.u0265", 0x2, 0x80000, 0xcae87e1f),
            byte4("prg3.u0264", 0x3, 0x80000, 0x83f4fb5f),
        ],
    ),
    region("audiocpu", 0x40000, 0x0, &[rom("zprg.u091", 0x0, 0x20000, 0xcc543c4f)]),
    region(
        "chars",
        0x30000,
        0xff,
        &[
            rom("fix1.u0518", 0x0, 0x10000, 0x69b7899b),
            rom("fix0.u0524", 0x10000, 0x10000, 0x6fdf4cf6),
            rom("fixp.u0514", 0x20000, 0x10000, 0x99a5fece),
        ],
    ),
    region(
        "tiles",
        0xc00000,
        0xff,
        &[
            rom("bg-1d.u0535", 0x0, 0x400000, 0x6143f576),
            rom("bg-1p.u0537", 0x400000, 0x200000, 0x55e64ef7),
            rom("bg-2d.u0536", 0x600000, 0x400000, 0xc607a444),
            rom("bg-2p.u0538", 0xa00000, 0x200000, 0xf0830248),
        ],
    ),
    region(
        "sprites",
        0x1200000,
        0x0,
        &[
            rom("obj3.u075", 0x0, 0x400000, 0xe08f42dc),
            rom("obj3b.u078", 0x400000, 0x200000, 0x1b6a523c),
            rom("obj2.u074", 0x600000, 0x400000, 0x7aeadd8e),
            rom("obj2b.u077", 0xa00000, 0x200000, 0x5d790a5d),
            rom("obj1.u073", 0xc00000, 0x400000, 0xc2c50f02),
            rom("obj1b.u076", 0x1000000, 0x200000, 0x5259321f),
        ],
    ),
    region(
        "ymf",
        0x280000,
        0x0,
        &[
            rom("pcm.u0103", 0x0, 0x200000, 0x2edc30b5),
            rom("sound1.u0107", 0x200000, 0x80000, 0x20384b0e),
        ],
    ),
];

static RFJETS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x200000,
        0x0,
        &[
            byte4("rfj-06.u0259", 0x0, 0x80000, 0xc835aa7a),
            byte4("rfj-07.u0258", 0x1, 0x80000, 0x3b6ca1ca),
            byte4("rfj-08.u0265", 0x2, 0x80000, 0x1f5dd06c),
            byte4("rfj-09.u0264", 0x3, 0x80000, 0xcc71c402),
        ],
    ),
    region("audiocpu", 0x40000, 0x0, &[rom("rfj-05.u091", 0x0, 0x40000, 0xa55e8799)]),
    region(
        "chars",
        0x30000,
        0xff,
        &[
            rom("rfj-02.u0518", 0x0, 0x10000, 0xbded85e7),
            rom("rfj-01.u0524", 0x10000, 0x10000, 0x8bc080be),
            rom("rfj-03.u0514", 0x20000, 0x10000, 0x015d0748),
        ],
    ),
    region(
        "tiles",
        0x900000,
        0xff,
        &[
            rom("bg-1d.u0535", 0x0, 0x400000, 0xedfd96da),
            rom("bg-1p.u0537", 0x400000, 0x200000, 0xa4cc4631),
            rom("bg-2d.u0536", 0x600000, 0x200000, 0x731fbb59),
            rom("bg-2p.u0545", 0x800000, 0x100000, 0x03652c25),
        ],
    ),
    region(
        "sprites",
        0x1800000,
        0x0,
        &[
            rom("obj-1.u073", 0x0, 0x800000, 0x58a59896),
            rom("obj-2.u074", 0x800000, 0x800000, 0xa121d1e3),
            rom("obj-3.u075", 0x1000000, 0x800000, 0xbc2c0c63),
        ],
    ),
    region(
        "ymf",
        0x280000,
        0x0,
        &[
            rom("pcm-d.u0103", 0x0, 0x200000, 0x8ee3ff45),
            rom("rfj-04.u0107", 0x200000, 0x80000, 0xc050da03),
        ],
    ),
    region("eeprom", 0x80, 0x0, &[rom("st93c46.bin", 0x0, 0x80, 0x8fe8063b)]),
];

static RDFT22KC: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x200000,
        0x0,
        &[
            word4("prg0-1.267", 0x0, 0x100000, 0x0d7d6eb8),
            word4("prg2-3.266", 0x2, 0x100000, 0xead53e69),
        ],
    ),
    region(
        "chars",
        0x30000,
        0xff,
        &[
            rom("fix1.518", 0x0, 0x10000, 0x7036d70a),
            rom("fix0.524", 0x10000, 0x10000, 0xed11d043),
            rom("fix2.514", 0x20000, 0x10000, 0x29b465da),
        ],
    ),
    region(
        "tiles",
        0xc00000,
        0xff,
        &[
            rom("bg-1d.535", 0x0, 0x400000, 0x6143f576),
            rom("bg-1p.544", 0x400000, 0x200000, 0x55e64ef7),
            rom("bg-2d.536", 0x600000, 0x400000, 0xc607a444),
            rom("bg-2p.545", 0xa00000, 0x200000, 0xf0830248),
        ],
    ),
    region(
        "sprites",
        0x1200000,
        0x0,
        &[
            rom("obj3.075", 0x0, 0x400000, 0xe08f42dc),
            rom("obj6.078", 0x400000, 0x200000, 0x1b6a523c),
            rom("obj2.074", 0x600000, 0x400000, 0x7aeadd8e),
            rom("obj5.077", 0xa00000, 0x200000, 0x5d790a5d),
            rom("obj1.073", 0xc00000, 0x400000, 0xc2c50f02),
            rom("obj4.076", 0x1000000, 0x200000, 0x5259321f),
        ],
    ),
    region("oki1", 0x80000, 0x0, &[rom("pcm0.1022", 0x0, 0x80000, 0xfd599b35)]),
    region("oki2", 0x80000, 0x0, &[rom("pcm1.1023", 0x0, 0x80000, 0x8b716356)]),
];

static RFJET2KC: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x200000,
        0x0,
        &[
            word4("prg01.u267", 0x0, 0x100000, 0x36019fa8),
            word4("prg23.u266", 0x2, 0x100000, 0x65695dde),
        ],
    ),
    region(
        "chars",
        0x30000,
        0xff,
        &[
            rom("rfj-02.518", 0x0, 0x10000, 0xdd3eabd3),
            rom("rfj-01.524", 0x10000, 0x10000, 0xe9d53007),
            rom("rfj-03.514", 0x20000, 0x10000, 0x0daa8aac),
        ],
    ),
    region(
        "tiles",
        0xc00000,
        0xff,
        &[
            rom("bg-1d.u0535", 0x0, 0x400000, 0xedfd96da),
            rom("bg-1p.u0537", 0x400000, 0x200000, 0xa4cc4631),
            rom("bg-2d.u0536", 0x600000, 0x200000, 0x731fbb59),
            rom("bg-2p.u0547", 0x800000, 0x100000, 0x03652c25),
        ],
    ),
    region(
        "sprites",
        0x1800000,
        0x0,
        &[
            rom("obj-1.u073", 0x0, 0x800000, 0x58a59896),
            rom("obj-2.u074", 0x800000, 0x800000, 0xa121d1e3),
            rom("obj-3.u0749", 0x1000000, 0x800000, 0xbc2c0c63),
        ],
    ),
    region("oki1", 0x80000, 0x0, &[rom("rfj-05.u1022", 0x0, 0x80000, 0xfd599b35)]),
    region("oki2", 0x80000, 0x0, &[rom("rfj-04.u1023", 0x0, 0x80000, 0x1d10cd08)]),
];

/// Every set here.
pub static ROM_SETS: &[RomSetDesc] = &[
    RomSetDesc {
        shortname: "rdft",
        parent: None,
        bios: None,
        description: "Raiden Fighters (Germany)",
        year: "1996",
        manufacturer: "Seibu Kaihatsu (Tuning license)",
        driver_id: DRIVER_ID,
        screen: screen(Orientation::Rotate270),
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: RDFT,
    },
    RomSetDesc {
        shortname: "rdftua",
        parent: Some("rdft"),
        bios: None,
        description: "Raiden Fighters (US, newer)",
        year: "1996",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: screen(Orientation::Rotate270),
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: RDFTUA,
    },
    RomSetDesc {
        shortname: "rdft2",
        parent: None,
        bios: None,
        description: "Raiden Fighters 2 - Operation Hell Dive (Germany)",
        year: "1997",
        manufacturer: "Seibu Kaihatsu (Tuning license)",
        driver_id: DRIVER_ID,
        screen: screen(Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: RDFT2,
    },
    RomSetDesc {
        shortname: "rfjet",
        parent: None,
        bios: None,
        description: "Raiden Fighters Jet (Germany)",
        year: "1998",
        manufacturer: "Seibu Kaihatsu (Tuning license)",
        driver_id: DRIVER_ID,
        screen: screen(Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: RFJET,
    },
    RomSetDesc {
        shortname: "viprp1",
        parent: None,
        bios: None,
        description: "Viper Phase 1 (New Version, World)",
        year: "1995",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: screen(Orientation::Rotate270),
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: VIPRP1,
    },
    RomSetDesc {
        shortname: "senkyu",
        parent: None,
        bios: None,
        description: "Senkyu (Japan, newer)",
        year: "1995",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: screen(Orientation::Horizontal),
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: SENKYU,
    },
    RomSetDesc {
        shortname: "batlball",
        parent: Some("senkyu"),
        bios: None,
        description: "Battle Balls (Germany, newer)",
        year: "1995",
        manufacturer: "Seibu Kaihatsu (Tuning license)",
        driver_id: DRIVER_ID,
        screen: screen(Orientation::Horizontal),
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: BATLBALL,
    },
    RomSetDesc {
        shortname: "rdfts",
        parent: Some("rdft"),
        bios: None,
        description: "Raiden Fighters (Taiwan, single board)",
        year: "1996",
        manufacturer: "Seibu Kaihatsu (Explorer System Corp. license)",
        driver_id: SINGLE_DRIVER_ID,
        screen: screen(Orientation::Rotate270),
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: RDFTS,
    },
    RomSetDesc {
        shortname: "rdft2us",
        parent: Some("rdft2"),
        bios: None,
        description: "Raiden Fighters 2 - Operation Hell Dive (US, single board)",
        year: "1997",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: SINGLE_DRIVER_ID,
        screen: screen(Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: RDFT2US,
    },
    RomSetDesc {
        shortname: "rfjets",
        parent: Some("rfjet"),
        bios: None,
        description: "Raiden Fighters Jet (US, single board)",
        year: "1999",
        manufacturer: "Seibu Kaihatsu",
        driver_id: SINGLE_DRIVER_ID,
        screen: screen(Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: RFJETS,
    },
    RomSetDesc {
        shortname: "rdft22kc",
        parent: Some("rdft2"),
        bios: None,
        description: "Raiden Fighters 2 - Operation Hell Dive 2000 (China, SYS386I)",
        year: "2000",
        manufacturer: "Seibu Kaihatsu",
        driver_id: SINGLE_DRIVER_ID,
        screen: screen(Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: RDFT22KC,
    },
    RomSetDesc {
        shortname: "rfjet2kc",
        parent: Some("rfjet"),
        bios: None,
        description: "Raiden Fighters Jet 2000 (China, SYS386I)",
        year: "2000",
        manufacturer: "Seibu Kaihatsu",
        driver_id: SINGLE_DRIVER_ID,
        screen: screen(Orientation::Rotate270),
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: RFJET2KC,
    },
];
