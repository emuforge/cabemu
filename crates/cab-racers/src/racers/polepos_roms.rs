//! ROM sets, from MAME 0.289's `src/mame/namco/polepos.cpp`.

use cab_rom::RomSetDesc;

use super::polepos::DRIVER_ID;
use super::roms::romset;

romset! { POLEPOS, "polepos", None, "Pole Position (World)", "1982", "Namco", DRIVER_ID, [256, 224, 60.606_060_6, Horizontal], 1, 2, false, true, {
    "maincpu", 0x3000, 0x00, [
        ["pp3_9.6h", 0x2000, 0xc0511173, 0x0, NONE]
        ["pp1_10b.5h", 0x1000, 0x7174bcb7, 0x2000, NONE]
    ];
    "sub1", 0x8000, 0x00, [
        ["pp3_1.8m", 0x2000, 0x65c1c2c2, 0x1, SKIP_1]
        ["pp3_2.8l", 0x2000, 0xfafb9049, 0x0, SKIP_1]
    ];
    "sub2", 0x8000, 0x00, [
        ["pp3_5.4m", 0x2000, 0x46e5c99a, 0x1, SKIP_1]
        ["pp3_6.4l", 0x2000, 0xacc1ebc3, 0x0, SKIP_1]
    ];
    "chars", 0x1000, 0x00, [
        ["pp3_28.1f", 0x1000, 0x2e77187e, 0x0, NONE]
    ];
    "tiles", 0x1000, 0x00, [
        ["pp1_29.1e", 0x1000, 0x706e888a, 0x0, NONE]
    ];
    "sprites", 0x4000, 0x00, [
        ["pp3_25.1n", 0x2000, 0xb52c086b, 0x0, NONE]
        ["pp3_26.1m", 0x2000, 0xd24a5707, 0x2000, NONE]
    ];
    "bigsprites", 0x10000, 0x00, [
        ["pp1_17.5n", 0x2000, 0x2e134b46, 0x0, NONE]
        ["pp1_19.4n", 0x2000, 0x43ff83e1, 0x2000, NONE]
        ["pp1_21.3n", 0x2000, 0x5f958eb4, 0x4000, NONE]
        ["pp1_18.5m", 0x2000, 0x6f9997d2, 0x8000, NONE]
        ["pp1_20.4m", 0x2000, 0xec18075b, 0xa000, NONE]
        ["pp1_22.3m", 0x2000, 0x1d2f30b1, 0xc000, NONE]
    ];
    "road", 0x5000, 0x00, [
        ["pp1_30.3a", 0x2000, 0xee6b3315, 0x0, NONE]
        ["pp1_31.2a", 0x2000, 0x6d1e7042, 0x2000, NONE]
        ["pp1_32.1a", 0x1000, 0x4e97f101, 0x4000, NONE]
    ];
    "scalelut", 0x1000, 0x00, [
        ["pp1_27.1l", 0x1000, 0xa61bff15, 0x0, NONE]
    ];
    "proms", 0x1040, 0x00, [
        ["pp1-7.8l", 0x100, 0xf07ff2ad, 0x0, NONE]
        ["pp1-8.9l", 0x100, 0xadbde7d7, 0x100, NONE]
        ["pp1-9.10l", 0x100, 0xddac786a, 0x200, NONE]
        ["pp2-10.2h", 0x100, 0x1e8d0491, 0x300, NONE]
        ["pp1-11.4d", 0x100, 0x0e4fe8a0, 0x400, NONE]
        ["pp1-15.9a", 0x100, 0x2d502464, 0x500, NONE]
        ["pp1-16.10a", 0x100, 0x027aa62c, 0x600, NONE]
        ["pp1-17.11a", 0x100, 0x1f8d0df3, 0x700, NONE]
        ["pp1-12.3c", 0x400, 0x7afc7cfc, 0x800, NONE]
        ["pp3-6.6m", 0x400, 0x63fb6057, 0xc00, NONE]
        ["pp1-13.8e", 0x20, 0x4330a51b, 0x1000, NONE]
        ["pp1-14.9e", 0x20, 0x4330a51b, 0x1020, NONE]
    ];
    "namco", 0x100, 0x00, [
        ["pp1-5.3b", 0x100, 0x8568decc, 0x0, NONE]
    ];
    "engine", 0x4000, 0x00, [
        ["pp1_15.6a", 0x2000, 0xb5ad4d5f, 0x0, NONE]
        ["pp1_16.5a", 0x2000, 0x8fdd2f6f, 0x2000, NONE]
    ];
    "52xx", 0x8000, 0x00, [
        ["pp2_11.2e", 0x2000, 0x5b4cf05e, 0x0, NONE]
        ["pp2_12.2f", 0x2000, 0x32b694c2, 0x2000, NONE]
        ["pp2_13.1e", 0x2000, 0x8842138a, 0x4000, NONE]
    ];
    "user1", 0x100, 0x00, [
        ["pp1-4.9h", 0x100, 0x2401c817, 0x0, NONE]
    ];
} }

romset! { POLEPOS2, "polepos2", None, "Pole Position II (Japan)", "1983", "Namco", DRIVER_ID, [256, 224, 60.606_060_6, Horizontal], 1, 2, false, true, {
    "maincpu", 0x3000, 0x00, [
        ["pp4_9.6h", 0x2000, 0xbcf87004, 0x0, NONE]
        ["pp4_10.5h", 0x1000, 0xa9d4c380, 0x2000, NONE]
    ];
    "sub1", 0x8000, 0x00, [
        ["pp4_1.8m", 0x2000, 0x3f6ac294, 0x1, SKIP_1]
        ["pp4_2.8l", 0x2000, 0x51b9a669, 0x0, SKIP_1]
    ];
    "sub2", 0x8000, 0x00, [
        ["pp4_5.4m", 0x2000, 0xc3053cae, 0x1, SKIP_1]
        ["pp4_6.4l", 0x2000, 0x38d04e0f, 0x0, SKIP_1]
        ["pp4_7.3m", 0x1000, 0xad1c8994, 0x4001, SKIP_1]
        ["pp4_8.3l", 0x1000, 0xef25a2ee, 0x4000, SKIP_1]
    ];
    "chars", 0x2000, 0x00, [
        ["pp4_28.1f", 0x2000, 0x280dde7d, 0x0, NONE]
    ];
    "tiles", 0x2000, 0x00, [
        ["pp4_29.1e", 0x2000, 0xec3ec6e6, 0x0, NONE]
    ];
    "sprites", 0x4000, 0x00, [
        ["pp4_25.1n", 0x2000, 0xfd098e65, 0x0, NONE]
        ["pp4_26.1m", 0x2000, 0x35ac62b3, 0x2000, NONE]
    ];
    "bigsprites", 0x10000, 0x00, [
        ["pp1_17.5n", 0x2000, 0x2e134b46, 0x0, NONE]
        ["pp1_19.4n", 0x2000, 0x43ff83e1, 0x2000, NONE]
        ["pp1_21.3n", 0x2000, 0x5f958eb4, 0x4000, NONE]
        ["pp4_23.2n", 0x2000, 0x9e056fcd, 0x6000, NONE]
        ["pp1_18.5m", 0x2000, 0x6f9997d2, 0x8000, NONE]
        ["pp1_20.4m", 0x2000, 0xec18075b, 0xa000, NONE]
        ["pp1_22.3m", 0x2000, 0x1d2f30b1, 0xc000, NONE]
        ["pp4_24.2m", 0x2000, 0x795268cf, 0xe000, NONE]
    ];
    "road", 0x5000, 0x00, [
        ["pp1_30.3a", 0x2000, 0xee6b3315, 0x0, NONE]
        ["pp1_31.2a", 0x2000, 0x6d1e7042, 0x2000, NONE]
        ["pp1_32.1a", 0x1000, 0x4e97f101, 0x4000, NONE]
    ];
    "scalelut", 0x1000, 0x00, [
        ["pp1_27.1l", 0x1000, 0xa61bff15, 0x0, NONE]
    ];
    "proms", 0x1040, 0x00, [
        ["pp4-7.8l", 0x100, 0x16d69c31, 0x0, NONE]
        ["pp4-8.9l", 0x100, 0x07340311, 0x100, NONE]
        ["pp4-9.10l", 0x100, 0x1efc84d7, 0x200, NONE]
        ["pp4-10.2h", 0x100, 0x064d51a0, 0x300, NONE]
        ["pp4-11.4d", 0x100, 0x7880c5af, 0x400, NONE]
        ["pp1-15.9a", 0x100, 0x2d502464, 0x500, NONE]
        ["pp1-16.10a", 0x100, 0x027aa62c, 0x600, NONE]
        ["pp1-17.11a", 0x100, 0x1f8d0df3, 0x700, NONE]
        ["pp4-12.3c", 0x400, 0x8b270902, 0x800, NONE]
        ["pp4-6.6m", 0x400, 0x647212b5, 0xc00, NONE]
        ["pp1-13.8e", 0x20, 0x4330a51b, 0x1000, NONE]
        ["pp1-14.9e", 0x20, 0x4330a51b, 0x1020, NONE]
    ];
    "namco", 0x100, 0x00, [
        ["pp1-5.3b", 0x100, 0x8568decc, 0x0, NONE]
    ];
    "engine", 0x4000, 0x00, [
        ["pp4_15.6a", 0x2000, 0x7d93bc1c, 0x0, NONE]
        ["pp4_16.5a", 0x2000, 0x7d93bc1c, 0x2000, NONE]
    ];
    "52xx", 0x8000, 0x00, [
        ["pp1_11.2e", 0x2000, 0x45b9bfeb, 0x0, NONE]
        ["pp1_13.1e", 0x2000, 0xa4237466, 0x2000, NONE]
        ["pp1_12.2f", 0x2000, 0xa31b4be5, 0x4000, NONE]
        ["pp1_14.1f", 0x2000, 0x944580f9, 0x6000, NONE]
    ];
    "user1", 0x100, 0x00, [
        ["pp1-4.9h", 0x100, 0x2401c817, 0x0, NONE]
    ];
} }

romset! { POLEPOS2A, "polepos2a", Some("polepos2"), "Pole Position II (Atari)", "1983", "Namco (Atari license)", DRIVER_ID, [256, 224, 60.606_060_6, Horizontal], 1, 2, false, true, {
    "maincpu", 0x3000, 0x00, [
        ["136014-180.7h", 0x2000, 0xf85212c4, 0x0, NONE]
        ["136014-183.7f", 0x1000, 0xa9d4c380, 0x2000, NONE]
    ];
    "sub1", 0x8000, 0x00, [
        ["136014-176.3l", 0x2000, 0x8aeaec98, 0x1, SKIP_1]
        ["136014-177.4l", 0x2000, 0x7051df35, 0x0, SKIP_1]
    ];
    "sub2", 0x8000, 0x00, [
        ["136014-178.3e", 0x2000, 0xeac35cfa, 0x1, SKIP_1]
        ["136014-179.4e", 0x2000, 0x613e917d, 0x0, SKIP_1]
        ["136014-184.3d", 0x2000, 0xd893c4ed, 0x4001, SKIP_1]
        ["136014-185.4d", 0x2000, 0x899de75e, 0x4000, SKIP_1]
    ];
    "chars", 0x2000, 0x00, [
        ["136014-172.7n", 0x2000, 0xfbe5e72f, 0x0, NONE]
    ];
    "tiles", 0x2000, 0x00, [
        ["136014-173.6n", 0x2000, 0xec3ec6e6, 0x0, NONE]
    ];
    "sprites", 0x4000, 0x00, [
        ["136014-170.13n", 0x2000, 0x455d79a0, 0x0, NONE]
        ["136014-171.12n", 0x2000, 0x78372b81, 0x2000, NONE]
    ];
    "bigsprites", 0x10000, 0x00, [
        ["136014-119.13j", 0x2000, 0x2e134b46, 0x0, NONE]
        ["136014-166.13k", 0x2000, 0x2b0517bd, 0x2000, NONE]
        ["136014-168.13l", 0x2000, 0x4d7916d9, 0x4000, NONE]
        ["136014-175.13m", 0x2000, 0xbd6df480, 0x6000, NONE]
        ["136014-120.12j", 0x2000, 0x6f9997d2, 0x8000, NONE]
        ["136014-167.12k", 0x2000, 0x411e21b5, 0xa000, NONE]
        ["136014-169.12l", 0x2000, 0x662ff24b, 0xc000, NONE]
        ["136014-174.12m", 0x2000, 0xf0c571dc, 0xe000, NONE]
    ];
    "road", 0x5000, 0x00, [
        ["136014-127.2l", 0x2000, 0xee6b3315, 0x0, NONE]
        ["136014-128.2m", 0x2000, 0x6d1e7042, 0x2000, NONE]
        ["136014-134.2n", 0x1000, 0x4e97f101, 0x4000, NONE]
    ];
    "scalelut", 0x1000, 0x00, [
        ["136014-231.11n", 0x1000, 0xa61bff15, 0x0, NONE]
    ];
    "proms", 0x1040, 0x00, [
        ["136014-186.11e", 0x100, 0x16d69c31, 0x0, NONE]
        ["136014-187.11d", 0x100, 0x07340311, 0x100, NONE]
        ["136014-188.11c", 0x100, 0x1efc84d7, 0x200, NONE]
        ["136014-189.8m", 0x100, 0x064d51a0, 0x300, NONE]
        ["136014-190.5k", 0x100, 0x7880c5af, 0x400, NONE]
        ["136014-142.2d", 0x100, 0x2d502464, 0x500, NONE]
        ["136014-143.2c", 0x100, 0x027aa62c, 0x600, NONE]
        ["136014-144.2b", 0x100, 0x1f8d0df3, 0x700, NONE]
        ["136014-191.4l", 0x400, 0x8b270902, 0x800, NONE]
        ["136014-192.12h", 0x400, 0xcaddb0b0, 0xc00, NONE]
        ["136014-135.6e", 0x20, 0x4330a51b, 0x1000, NONE]
        ["136014-136.6d", 0x20, 0x4330a51b, 0x1020, NONE]
    ];
    "namco", 0x100, 0x00, [
        ["136014-118.11d", 0x100, 0x8568decc, 0x0, NONE]
    ];
    "engine", 0x4000, 0x00, [
        ["136014-181.12f", 0x2000, 0x7d93bc1c, 0x0, NONE]
        ["136014-182.12e", 0x2000, 0x7d93bc1c, 0x2000, NONE]
    ];
    "52xx", 0x6000, 0x00, [
        ["136014-106.9c", 0x2000, 0x5b4cf05e, 0x0, NONE]
    ];
    "user1", 0x100, 0x00, [
        ["136014-117.7l", 0x100, 0x2401c817, 0x0, NONE]
    ];
    "cpu_pals", 0x300, 0x00, [
        ["137316-001.2n", 0x34, 0xdd37bd15, 0x0, NONE]
        ["137316-001.5c", 0x34, 0xdd37bd15, 0x100, NONE]
        ["137279-001.7c", 0xeb, 0x4ddc51ba, 0x200, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&POLEPOS, &POLEPOS2, &POLEPOS2A];
