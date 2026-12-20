//! Punch-Out!!, Super Punch-Out!! and Arm Wrestling ROM sets, from MAME 0.289's
//! `src/mame/nintendo/punchout.cpp` (BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

const fn rom(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

const fn region(
    name: &'static str,
    total_size: usize,
    fill_byte: u8,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte, entries }
}

/// A ROM that the board has and the emulation does not use.
const fn extra(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { flags: RomFlags::OPTIONAL, ..rom(name, offset, size, crc32) }
}

/// Punch-Out!! (Rev B).
pub static PUNCHOUT: RomSetDesc = RomSetDesc {
    shortname: "punchout",
    parent: None,
    bios: None,
    description: "Punch-Out!! (Rev B)",
    year: "1984",
    manufacturer: "Nintendo",
    driver_id: "punchout",
    screen: ScreenSpec {
        width: 256,
        height: 448,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("chp1-c.8l", 0x0, 0x2000, 0xA4003ADC),
                rom("chp1-c.8k", 0x2000, 0x2000, 0x745ECF40),
                rom("chp1-c.8j", 0x4000, 0x2000, 0x7A7F870E),
                rom("chp1-c.8h", 0x6000, 0x2000, 0x5D8123D7),
                rom("chp1-c.8f", 0x8000, 0x4000, 0xC8A55DDB),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("chp1-c.4k", 0xe000, 0x2000, 0xCB6EF376)]),
        region(
            "gfx1",
            0x4000,
            0xff,
            &[
                rom("chp1-b.4c", 0x0, 0x2000, 0x49B763BC),
                rom("chp1-b.4d", 0x2000, 0x2000, 0x08BC6D67),
            ],
        ),
        region(
            "gfx2",
            0x4000,
            0xff,
            &[
                rom("chp1-b.4a", 0x0, 0x2000, 0xC075F831),
                rom("chp1-b.4b", 0x2000, 0x2000, 0xC4CC2B5A),
            ],
        ),
        region(
            "gfx3",
            0x30000,
            0xff,
            &[
                rom("chp1-v.2r", 0x0, 0x4000, 0xBD1D4B2E),
                rom("chp1-v.2t", 0x4000, 0x4000, 0xDD9A688A),
                rom("chp1-v.2u", 0x8000, 0x2000, 0xDA6A3C4B),
                rom("chp1-v.2v", 0xc000, 0x2000, 0x8C734A67),
                rom("chp1-v.3r", 0x10000, 0x4000, 0x2E74AD1D),
                rom("chp1-v.3t", 0x14000, 0x4000, 0x630BA9FB),
                rom("chp1-v.3u", 0x18000, 0x2000, 0x6440321D),
                rom("chp1-v.3v", 0x1c000, 0x2000, 0xBB7B7198),
                rom("chp1-v.4r", 0x20000, 0x4000, 0x4E5B0FE9),
                rom("chp1-v.4t", 0x24000, 0x4000, 0x37FFC940),
                rom("chp1-v.4u", 0x28000, 0x2000, 0x1A7521D4),
            ],
        ),
        region(
            "gfx4",
            0x10000,
            0xff,
            &[
                rom("chp1-v.6p", 0x0, 0x2000, 0x75BE7AAE),
                rom("chp1-v.6n", 0x2000, 0x2000, 0xDAF74DE0),
                rom("chp1-v.8p", 0x8000, 0x2000, 0x4CB7EA82),
                rom("chp1-v.8n", 0xa000, 0x2000, 0x1C0D09AA),
            ],
        ),
        region(
            "proms",
            0x2100,
            0xff,
            &[
                rom("chp1-b-6e_pink.6e", 0x0, 0x200, 0xE9CA3AC6),
                rom("chp1-b-6f_pink.6f", 0x200, 0x200, 0x02BE56AB),
                rom("chp1-b-7f_pink.7f", 0x400, 0x200, 0x11DE55F1),
                rom("chp1-b-7e_pink.7e", 0x600, 0x200, 0xFDDAA777),
                rom("chp1-b-8e_pink.8e", 0x800, 0x200, 0xC3D5D71F),
                rom("chp1-b-8f_pink.8f", 0xa00, 0x200, 0xA3037155),
                extra("chp1-b-6e_white.6e", 0x1000, 0x200, 0xDDAC5F0E),
                extra("chp1-b-6f_white.6f", 0x1200, 0x200, 0x846C6261),
                extra("chp1-b-7f_white.7f", 0x1400, 0x200, 0x1682DD30),
                extra("chp1-b-7e_white.7e", 0x1600, 0x200, 0x47ADF7A2),
                extra("chp1-b-8e_white.8e", 0x1800, 0x200, 0xB0FC15A8),
                extra("chp1-b-8f_white.8f", 0x1a00, 0x200, 0x1FFD894A),
                extra("chp1-v-2d.2d", 0x2000, 0x100, 0x71DC0D48),
            ],
        ),
        region("vlm", 0x4000, 0x00, &[rom("chp1-c.6p", 0x0, 0x4000, 0xEA0BBB31)]),
    ],
};

/// Super Punch-Out!! (Rev B).
pub static SPNCHOUT: RomSetDesc = RomSetDesc {
    shortname: "spnchout",
    parent: None,
    bios: None,
    description: "Super Punch-Out!! (Rev B)",
    year: "1984",
    manufacturer: "Nintendo",
    driver_id: "punchout",
    screen: ScreenSpec {
        width: 256,
        height: 448,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("chs1-c.8l", 0x0, 0x2000, 0x703B9780),
                rom("chs1-c.8k", 0x2000, 0x2000, 0xE13719F6),
                rom("chs1-c.8j", 0x4000, 0x2000, 0x1FA629E8),
                rom("chs1-c.8h", 0x6000, 0x2000, 0x15A6C068),
                rom("chs1-c.8f", 0x8000, 0x4000, 0x4FF3CDD9),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("chp1-c.4k", 0xe000, 0x2000, 0xCB6EF376)]),
        region(
            "gfx1",
            0x4000,
            0xff,
            &[
                rom("chs1-b.4c", 0x0, 0x2000, 0x9F2EDE2D),
                rom("chs1-b.4d", 0x2000, 0x2000, 0x143AE5C6),
            ],
        ),
        region(
            "gfx2",
            0x4000,
            0xff,
            &[
                rom("chp1-b.4a", 0x0, 0x2000, 0xC075F831),
                rom("chp1-b.4b", 0x2000, 0x2000, 0xC4CC2B5A),
            ],
        ),
        region(
            "gfx3",
            0x30000,
            0xff,
            &[
                rom("chs1-v.2r", 0x0, 0x4000, 0xFF33405D),
                rom("chs1-v.2t", 0x4000, 0x4000, 0xF507818B),
                rom("chs1-v.2u", 0x8000, 0x4000, 0x0995FC95),
                rom("chs1-v.2v", 0xc000, 0x2000, 0xF44D9878),
                rom("chs1-v.3r", 0x10000, 0x4000, 0x09570945),
                rom("chs1-v.3t", 0x14000, 0x4000, 0x42C6861C),
                rom("chs1-v.3u", 0x18000, 0x4000, 0xBF5D02DD),
                rom("chs1-v.3v", 0x1c000, 0x2000, 0x5673F4FC),
                rom("chs1-v.4r", 0x20000, 0x4000, 0x8E155758),
                rom("chs1-v.4t", 0x24000, 0x4000, 0xB4E43448),
                rom("chs1-v.4u", 0x28000, 0x4000, 0x74E0D956),
            ],
        ),
        region(
            "gfx4",
            0x10000,
            0xff,
            &[
                rom("chp1-v.6p", 0x0, 0x2000, 0x75BE7AAE),
                rom("chp1-v.6n", 0x2000, 0x2000, 0xDAF74DE0),
                rom("chp1-v.8p", 0x8000, 0x2000, 0x4CB7EA82),
                rom("chp1-v.8n", 0xa000, 0x2000, 0x1C0D09AA),
            ],
        ),
        region(
            "proms",
            0x2100,
            0xff,
            &[
                rom("chs1-b-6e_pink.6e", 0x0, 0x200, 0x0AD4D727),
                rom("chs1-b-6f_pink.6f", 0x200, 0x200, 0x86F5CFDB),
                rom("chs1-b-7f_pink.7f", 0x400, 0x200, 0x8BD406F8),
                rom("chs1-b-7e_pink.7e", 0x600, 0x200, 0x4C7E3A67),
                rom("chs1-b-8e_pink.8e", 0x800, 0x200, 0xEC659313),
                rom("chs1-b-8f_pink.8f", 0xa00, 0x200, 0x8B493C09),
                extra("chs1-b-6e_white.6e", 0x1000, 0x200, 0x8EFD867F),
                extra("chs1-b-6f_white.6f", 0x1200, 0x200, 0x279D6CBC),
                extra("chs1-b-7f_white.7f", 0x1400, 0x200, 0xCAD6B7AD),
                extra("chs1-b-7e_white.7e", 0x1600, 0x200, 0x9E170F64),
                extra("chs1-b-8e_white.8e", 0x1800, 0x200, 0x3A2E333B),
                extra("chs1-b-8f_white.8f", 0x1a00, 0x200, 0x1663EED7),
                extra("chs1-v.2d", 0x2000, 0x100, 0x71DC0D48),
            ],
        ),
        region("vlm", 0x4000, 0x00, &[rom("chs1-c.6p", 0x0, 0x4000, 0xAD8B64B8)]),
    ],
};

/// Arm Wrestling.
pub static ARMWREST: RomSetDesc = RomSetDesc {
    shortname: "armwrest",
    parent: None,
    bios: None,
    description: "Arm Wrestling",
    year: "1985",
    manufacturer: "Nintendo",
    driver_id: "punchout",
    screen: ScreenSpec {
        width: 256,
        height: 448,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("chv1-c.8l", 0x0, 0x2000, 0xB09764C1),
                rom("chv1-c.8k", 0x2000, 0x2000, 0x0E147FF7),
                rom("chv1-c.8j", 0x4000, 0x2000, 0xE7365289),
                rom("chv1-c.8h", 0x6000, 0x2000, 0xA2118EEC),
                rom("chpv-c.8f", 0x8000, 0x4000, 0x664A07C4),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("chp1-c.4k", 0xe000, 0x2000, 0xCB6EF376)]),
        region(
            "gfx1",
            0x8000,
            0xff,
            &[
                rom("chpv-b.2e", 0x0, 0x4000, 0x8B45F365),
                rom("chpv-b.2d", 0x4000, 0x4000, 0xB1A2850C),
            ],
        ),
        region(
            "gfx2",
            0xc000,
            0xff,
            &[
                rom("chpv-b.2m", 0x0, 0x4000, 0x19245B37),
                rom("chpv-b.2l", 0x4000, 0x4000, 0x46797941),
                rom("chpv-b.2k", 0xa000, 0x2000, 0xDE189B00),
            ],
        ),
        region(
            "gfx3",
            0x30000,
            0xff,
            &[
                rom("chv1-v.2r", 0x0, 0x4000, 0xD86056D9),
                rom("chv1-v.2t", 0x4000, 0x4000, 0x5AD77059),
                rom("chv1-v.2v", 0xc000, 0x4000, 0xA0FD7338),
                rom("chv1-v.3r", 0x10000, 0x4000, 0x690E26FB),
                rom("chv1-v.3t", 0x14000, 0x4000, 0xEA5D7759),
                rom("chv1-v.3v", 0x1c000, 0x4000, 0xCEB37C05),
                rom("chv1-v.4r", 0x20000, 0x4000, 0xE291CBA0),
                rom("chv1-v.4t", 0x24000, 0x4000, 0xE01F3B59),
            ],
        ),
        region(
            "gfx4",
            0x10000,
            0xff,
            &[
                rom("chv1-v.6p", 0x0, 0x2000, 0xD834E142),
                rom("chv1-v.8p", 0x8000, 0x2000, 0xA2F531DB),
            ],
        ),
        region(
            "proms",
            0xe00,
            0x00,
            &[
                rom("chpv-b.7b", 0x0, 0x200, 0xDF6FDEB3),
                rom("chpv-b.7c", 0x200, 0x200, 0xB1DA5F42),
                rom("chpv-b.7d", 0x400, 0x200, 0x4EDE813E),
                rom("chpv-b.4b", 0x600, 0x200, 0x9D51416E),
                rom("chpv-b.4c", 0x800, 0x200, 0xB8A25795),
                rom("chpv-b.4d", 0xa00, 0x200, 0x474FC3B1),
                extra("chv1-b.3c", 0xc00, 0x100, 0xC3F92EA2),
                extra("chpv-v.2d", 0xd00, 0x100, 0x71DC0D48),
            ],
        ),
        region("vlm", 0x4000, 0x00, &[rom("chv1-c.6p", 0x0, 0x4000, 0x31B52896)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&PUNCHOUT, &SPNCHOUT, &ARMWREST];
