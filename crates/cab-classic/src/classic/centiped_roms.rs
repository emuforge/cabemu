//! Static ROM set manifests for Atari Centipede (`centiped`) and clones.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static CENTIPED_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136001-407.d1",
                size: 0x800,
                crc32: 0xC4D995EB,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-408.e1",
                size: 0x800,
                crc32: 0xBCDEBE1B,
                offset: 0x2800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-409.fh1",
                size: 0x800,
                crc32: 0x66D7B04A,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-410.j1",
                size: 0x800,
                crc32: 0x33CE4640,
                offset: 0x3800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136001-211.f7",
                size: 0x800,
                crc32: 0x880ACFB9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-212.hj7",
                size: 0x800,
                crc32: 0xB1397029,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "136001-213.p4",
            size: 0x100,
            crc32: 0x6FA3093A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `centiped`.
pub static CENTIPED_DESC: RomSetDesc = RomSetDesc {
    shortname: "centiped",
    parent: None,
    bios: None,
    description: "Centipede (revision 4)",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "centiped",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: CENTIPED_REGIONS,
};

static CENTIPED3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136001-307.d1",
                size: 0x800,
                crc32: 0x5AB0D9DE,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-308.e1",
                size: 0x800,
                crc32: 0x4C07FD3E,
                offset: 0x2800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-309.fh1",
                size: 0x800,
                crc32: 0xFF69B424,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-310.j1",
                size: 0x800,
                crc32: 0x44E40FA4,
                offset: 0x3800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136001-211.f7",
                size: 0x800,
                crc32: 0x880ACFB9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-212.hj7",
                size: 0x800,
                crc32: 0xB1397029,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "136001-213.p4",
            size: 0x100,
            crc32: 0x6FA3093A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `centiped3`.
pub static CENTIPED3_DESC: RomSetDesc = RomSetDesc {
    shortname: "centiped3",
    parent: Some("centiped"),
    bios: None,
    description: "Centipede (revision 3)",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "centiped",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: CENTIPED3_REGIONS,
};

/// All registered parent and clone ROM set descriptors for this driver.
pub static ROM_SETS: &[&RomSetDesc] = &[&CENTIPED_DESC, &CENTIPED3_DESC];
