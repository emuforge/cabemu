//! ROM sets, from MAME 0.289's `src/mame/tatsumi/tx1.cpp`.

use cab_rom::RomSetDesc;

use super::roms::romset;
use super::tx1::DRIVER_ID;

romset! { BUGGYBOY, "buggyboy", None, "Buggy Boy/Speed Buggy (cockpit, rev. D)", "1985", "Tatsumi", DRIVER_ID, [768, 240, 54.065_743_9, Horizontal], 1, 2, false, true, {
    "main_cpu", 0x100000, 0x00, [
        ["bug1a.230", 0x8000, 0x92797c25, 0x20000, SKIP_1]
        ["bug4a.173", 0x8000, 0x40ce3930, 0x20001, SKIP_1]
        ["bug2d.231", 0x4000, 0xf67bd593, 0xf0000, SKIP_1]
        ["bug5d.174", 0x4000, 0xd0dd6ffc, 0xf0001, SKIP_1]
        ["bug3b.232", 0x4000, 0x43cce3f0, 0xf8000, SKIP_1]
        ["bug6b.175", 0x4000, 0x8f000dfa, 0xf8001, SKIP_1]
    ];
    "math_cpu", 0x100000, 0x00, [
        ["bug8a.061", 0x2000, 0x512291cd, 0x4000, SKIP_1]
        ["bug7a.060", 0x2000, 0xd24dfdef, 0x4001, SKIP_1]
    ];
    "soundbrd:audio_cpu", 0x10000, 0x00, [
        ["bug35.11", 0x4000, 0x7aa16e9e, 0x0, NONE]
    ];
    "char_tiles", 0x8000, 0x00, [
        ["bug34a", 0x4000, 0x8c64eb3c, 0x0, NONE]
        ["bug33a.168", 0x4000, 0xb500d683, 0x4000, NONE]
    ];
    "obj_tiles", 0x40000, 0x00, [
        ["bug26.275", 0x4000, 0xfc6fce64, 0x0, NONE]
        ["bug27.245", 0x4000, 0x54b9a9dd, 0x4000, NONE]
        ["bug19.274", 0x4000, 0x3392c2ef, 0x8000, NONE]
        ["bug20.244", 0x4000, 0x9ee4c236, 0xc000, NONE]
        ["bug28.243", 0x4000, 0xfeef6c27, 0x10000, NONE]
        ["bug29.212", 0x4000, 0xf570e00b, 0x14000, NONE]
        ["bug21.242", 0x4000, 0x088fef40, 0x18000, NONE]
        ["bug22.211", 0x4000, 0x5ec02630, 0x1c000, NONE]
        ["bug30.186", 0x4000, 0x5c2ecabf, 0x20000, NONE]
        ["bug30.186", 0x4000, 0x5c2ecabf, 0x34000, NONE]
        ["bug32.158", 0x4000, 0x125461f2, 0x24000, NONE]
        ["bug32.158", 0x4000, 0x125461f2, 0x30000, NONE]
        ["bug23.185", 0x4000, 0xcafb4d4a, 0x28000, NONE]
        ["bug23.185", 0x4000, 0xcafb4d4a, 0x3c000, NONE]
        ["bug25.157", 0x4000, 0x80c4e045, 0x2c000, NONE]
        ["bug25.157", 0x4000, 0x80c4e045, 0x38000, NONE]
    ];
    "road", 0x8000, 0x00, [
        ["bug12.58", 0x2000, 0xbd34d55c, 0x0, NONE]
        ["bug11.57", 0x2000, 0xa44d43eb, 0x2000, NONE]
        ["bb3.137", 0x200, 0xad76f3fb, 0x4000, NONE]
        ["bb4.138", 0x200, 0xe4ca4ea0, 0x4200, NONE]
        ["bb5.139", 0x200, 0xe2577a9a, 0x4400, NONE]
        ["bb6.94", 0x200, 0xad43e02a, 0x4600, NONE]
    ];
    "au_data", 0x10000, 0x00, [
        ["bug9.170", 0x4000, 0x7d84135b, 0x0, SKIP_1]
        ["bug10.171", 0x4000, 0xb518dd6f, 0x1, SKIP_1]
        ["bb1.245", 0x200, 0x0ddbd36d, 0x8000, SKIP_1]
        ["bb2.220", 0x200, 0x71d47de1, 0x8001, SKIP_1]
    ];
    "obj_map", 0x10000, 0x00, [
        ["bug16.210", 0x4000, 0x8b64409e, 0x0, NONE]
        ["bug14.209", 0x4000, 0x4e765282, 0x4000, NONE]
        ["bug17.182", 0x4000, 0xa5d84df6, 0x8000, NONE]
        ["bug15.181", 0x4000, 0xd519de10, 0xc000, NONE]
    ];
    "obj_luts", 0x6000, 0x00, [
        ["bug13.124", 0x2000, 0x53604d7a, 0x0, NONE]
        ["bug18.156", 0x4000, 0xe58321a6, 0x2000, NONE]
    ];
    "proms", 0x10000, 0x00, [
        ["bb10.191", 0x100, 0xf2368398, 0x0, NONE]
        ["bb11.192", 0x100, 0xbf77f624, 0x100, NONE]
        ["bb12.193", 0x100, 0x10a2e8d1, 0x200, NONE]
        ["bb13.194", 0x100, 0x40d10dfa, 0x300, NONE]
        ["bb10.104", 0x100, 0xf2368398, 0x0, NONE]
        ["bb11.105", 0x100, 0xbf77f624, 0x100, NONE]
        ["bb12.106", 0x100, 0x10a2e8d1, 0x200, NONE]
        ["bb13.107", 0x100, 0x40d10dfa, 0x300, NONE]
        ["bb10.49", 0x100, 0xf2368398, 0x0, NONE]
        ["bb11.50", 0x100, 0xbf77f624, 0x100, NONE]
        ["bb12.51", 0x100, 0x10a2e8d1, 0x200, NONE]
        ["bb13.52", 0x100, 0x40d10dfa, 0x300, NONE]
        ["bb14.199", 0x100, 0x0b821e0b, 0x400, NONE]
        ["bb14.197", 0x100, 0x0b821e0b, 0x400, NONE]
        ["bb14.137", 0x100, 0x0b821e0b, 0x400, NONE]
        ["bb9.271", 0x800, 0x6fc807d1, 0x500, NONE]
        ["bb9.238", 0x800, 0x6fc807d1, 0xd00, NONE]
        ["bb7.16", 0x100, 0xb57b609f, 0x1500, NONE]
        ["bb7.18", 0x100, 0xb57b609f, 0x1500, NONE]
        ["bb7.20", 0x100, 0xb57b609f, 0x1500, NONE]
        ["bb8.152", 0x100, 0x2330ff4f, 0x1600, NONE]
    ];
} }

romset! { BUGGYBOYJR, "buggyboyjr", Some("buggyboy"), "Buggy Boy Junior/Speed Buggy (upright)", "1986", "Tatsumi", DRIVER_ID, [256, 240, 54.065_743_9, Horizontal], 1, 2, false, true, {
    "main_cpu", 0x100000, 0x00, [
        ["bug1a.214", 0x8000, 0x92797c25, 0x20000, SKIP_1]
        ["bug4a.175", 0x8000, 0x40ce3930, 0x20001, SKIP_1]
        ["bug2s.213", 0x8000, 0xabcc8ad2, 0xf0000, SKIP_1]
        ["bug5s.174", 0x8000, 0x5e352d8d, 0xf0001, SKIP_1]
    ];
    "math_cpu", 0x100000, 0x00, [
        ["bug8s.26", 0x2000, 0xefd66282, 0x4000, SKIP_1]
        ["bug7s.25", 0x2000, 0xbd75b5eb, 0x4001, SKIP_1]
    ];
    "soundbrd:audio_cpu", 0x10000, 0x00, [
        ["bug35s.21", 0x4000, 0x65d9af57, 0x0, NONE]
    ];
    "char_tiles", 0x8000, 0x00, [
        ["bug34s.46", 0x4000, 0x8ea8fec4, 0x0, NONE]
        ["bug33s.47", 0x4000, 0x459c2b03, 0x4000, NONE]
    ];
    "obj_tiles", 0x40000, 0x00, [
        ["bug26s.147", 0x8000, 0x14033710, 0x0, NONE]
        ["bug19s.144", 0x8000, 0x838e0697, 0x8000, NONE]
        ["bug28s.146", 0x8000, 0x8b47d227, 0x10000, NONE]
        ["bug21s.143", 0x8000, 0x876a5666, 0x18000, NONE]
        ["bug30s.145", 0x8000, 0x11d8e2a8, 0x20000, NONE]
        ["bug23s.142", 0x8000, 0x015db5d8, 0x28000, NONE]
    ];
    "road", 0x8000, 0x00, [
        ["bug11s.225", 0x4000, 0x771af4e1, 0x0, NONE]
        ["bb3s.195", 0x200, 0x2ab3d5ff, 0x4000, NONE]
        ["bb4s.193", 0x200, 0x630f68a4, 0x4200, NONE]
        ["bb5s.194", 0x200, 0x65925c9e, 0x4400, NONE]
        ["bb6.224", 0x200, 0xad43e02a, 0x4600, NONE]
    ];
    "au_data", 0x10000, 0x00, [
        ["bug9.138", 0x4000, 0x7d84135b, 0x0, SKIP_1]
        ["bug10.95", 0x4000, 0xb518dd6f, 0x1, SKIP_1]
        ["bb1.163", 0x200, 0x0ddbd36d, 0x8000, SKIP_1]
        ["bb2.162", 0x200, 0x71d47de1, 0x8001, SKIP_1]
    ];
    "obj_map", 0x10000, 0x00, [
        ["bug16s.139", 0x8000, 0x1903a9ad, 0x0, NONE]
        ["bug17s.140", 0x8000, 0x82cabdd4, 0x8000, NONE]
    ];
    "obj_luts", 0x6000, 0x00, [
        ["bug13.32", 0x2000, 0x53604d7a, 0x0, NONE]
        ["bug18s.141", 0x4000, 0x67786327, 0x2000, NONE]
    ];
    "proms", 0x10000, 0x00, [
        ["bb10.41", 0x100, 0xf2368398, 0x0, NONE]
        ["bb11.40", 0x100, 0xbf77f624, 0x100, NONE]
        ["bb12.39", 0x100, 0x10a2e8d1, 0x200, NONE]
        ["bb13.42", 0x100, 0x40d10dfa, 0x300, NONE]
        ["bb14.19", 0x100, 0x0b821e0b, 0x400, NONE]
        ["bb9.190", 0x800, 0x6fc807d1, 0x500, NONE]
        ["bb9.162", 0x800, 0x6fc807d1, 0xd00, NONE]
        ["bb8.31", 0x100, 0x2330ff4f, 0x1600, NONE]
        ["bb7.188", 0x100, 0xb57b609f, 0x1500, NONE]
    ];
} }

romset! { TX1, "tx1", None, "TX-1 (World)", "1983", "Tatsumi (Atari/Namco/Taito license)", DRIVER_ID, [768, 240, 59.185_606_1, Horizontal], 1, 2, false, true, {
    "main_cpu", 0x100000, 0x00, [
        ["8412-136027-244.22", 0x4000, 0x2e9cefa2, 0x20000, SKIP_1]
        ["8412-136027-245.29", 0x4000, 0xade7895c, 0x20001, SKIP_1]
        ["8412-136027-249.45", 0x4000, 0x9bcb82db, 0x28000, SKIP_1]
        ["8412-136027-250.54", 0x4000, 0xc8c9368f, 0x28001, SKIP_1]
    ];
    "math_cpu", 0x100000, 0x00, [
        ["8411-136027-152.146", 0x2000, 0xb65eeea2, 0x4000, SKIP_1]
        ["8411-136027-151.132", 0x2000, 0x0d63dadc, 0x4001, SKIP_1]
    ];
    "soundbrd:audio_cpu", 0x10000, 0x00, [
        ["8411-136027-157.11", 0x2000, 0x10ae3075, 0x0, NONE]
    ];
    "char_tiles", 0x8000, 0x00, [
        ["8411-136027-156.204", 0x4000, 0x60f3c616, 0x0, NONE]
        ["8411-136027-155.174", 0x4000, 0xe59a6b72, 0x4000, NONE]
    ];
    "obj_tiles", 0x10000, 0x00, [
        ["8411-136027-114.203", 0x4000, 0xfc91328b, 0x0, NONE]
        ["8411-136027-116.258", 0x4000, 0x5745f671, 0x4000, NONE]
        ["8411-136027-115.173", 0x4000, 0x720e5873, 0x8000, NONE]
        ["8411-136027-117.232", 0x4000, 0x3c68d0bc, 0xc000, NONE]
    ];
    "road", 0x6000, 0x00, [
        ["8411-136027-146.56", 0x2000, 0x5635b8c1, 0x0, NONE]
        ["8411-136027-147.66", 0x2000, 0x03d83cf8, 0x2000, NONE]
        ["8411-136027-148.76", 0x2000, 0xad56013a, 0x4000, NONE]
    ];
    "au_data", 0x10000, 0x00, [
        ["8411-136027-153.184", 0x4000, 0xacf754e8, 0x0, SKIP_1]
        ["8411-136027-154.185", 0x4000, 0xf89d3e20, 0x1, SKIP_1]
        ["136027-143.ic223", 0x200, 0x22c77af6, 0x8000, SKIP_1]
        ["136027-142.ic213", 0x200, 0xf6b8b70b, 0x8001, SKIP_1]
    ];
    "obj_map", 0x8000, 0x00, [
        ["8411-136027-119.106", 0x4000, 0x88eec0fb, 0x0, NONE]
        ["8411-136027-120.73", 0x4000, 0x407cbe65, 0x4000, NONE]
    ];
    "obj_luts", 0x6000, 0x00, [
        ["8411-136027-113.48", 0x2000, 0x4b3d7956, 0x0, NONE]
        ["8411-136027-118.281", 0x4000, 0xde418dc7, 0x2000, NONE]
    ];
    "proms", 0x10000, 0x00, [
        ["136027-133.57", 0x100, 0x3b387d01, 0x0, NONE]
        ["136027-134.58", 0x100, 0xf6f4d7d9, 0x100, NONE]
        ["136027-135.59", 0x100, 0x824e7532, 0x200, NONE]
        ["136027-133.36", 0x100, 0x3b387d01, 0x300, NONE]
        ["136027-134.37", 0x100, 0xf6f4d7d9, 0x400, NONE]
        ["136027-135.38", 0x100, 0x824e7532, 0x500, NONE]
        ["136027-133.8", 0x100, 0x3b387d01, 0x600, NONE]
        ["136027-134.9", 0x100, 0xf6f4d7d9, 0x700, NONE]
        ["136027-135.10", 0x100, 0x824e7532, 0x800, NONE]
        ["136027-124.85", 0x100, 0x5aeef5cc, 0x900, NONE]
        ["136027-124.116", 0x100, 0x5aeef5cc, 0xa00, NONE]
        ["136027-124.148", 0x100, 0x5aeef5cc, 0xb00, NONE]
        ["136027-136.276", 0x200, 0x7b675b8b, 0xc00, NONE]
        ["136027-136.277", 0x200, 0x7b675b8b, 0xe00, NONE]
        ["136027-123.25", 0x100, 0x616a7a85, 0x1000, NONE]
        ["136027-138.ic33", 0x200, 0xfafb6917, 0x1100, NONE]
        ["136027-139.ic40", 0x200, 0x93deb894, 0x1300, NONE]
        ["136027-140.ic49", 0x200, 0xaa5ed232, 0x1500, NONE]
        ["136027-141.ic50", 0x200, 0x6b424cea, 0x1700, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&BUGGYBOY, &BUGGYBOYJR, &TX1];
