//! Complete Psikyo PS4 (PS6807) ROM set catalog and per-set hardware metadata.
//!
//! ROM checksums, layouts, and hardware configurations are derived from audited
//! MAME `mame0289` (`src/mame/psikyo/psikyo4.cpp`, BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver identifier registered in `cab_drivers::registry`.
pub const DRIVER_ID: &str = "psikyo4";

/// Human-readable family name.
pub const FAMILY_NAME: &str = "Psikyo PS4 (SH-2)";

/// Standard Psikyo PS4 320x224 @ 60 Hz screen specification (`ps4big`).
pub const PS4_SCREEN_224: ScreenSpec =
    ScreenSpec { width: 320, height: 224, refresh_hz: 60.0, orientation: Orientation::Horizontal };

/// Standard Psikyo PS4 320x240 @ 60 Hz screen specification (`ps4small`).
pub const PS4_SCREEN_240: ScreenSpec =
    ScreenSpec { width: 320, height: 240, refresh_hz: 60.0, orientation: Orientation::Horizontal };

/// Input control wiring variant on Psikyo PS4 boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ps4InputKind {
    /// Dual-screen Mahjong matrix panel (`hotgmck`, `hgkairak`, `hotgmck3`, `hotgm4ev`, `hotgmcki`).
    Mahjong,
    /// Standard joystick + 3 buttons (`loderndf`, `loderndfa`).
    Joystick,
    /// 4-button quiz cabinet (`hotdebut`).
    Quiz,
}

/// Per-set hardware metadata for a Psikyo PS4 game.
#[derive(Clone, Copy, Debug)]
pub struct Ps4Meta {
    /// Input control scheme.
    pub input_kind: Ps4InputKind,
    /// Visible screen height (`224` for `ps4big`, `240` for `ps4small`).
    pub screen_height: u32,
    /// Default JP4 region jumper word (`0x0001_0000` World for `loderndf`, `0` Japan otherwise).
    pub default_jp4: u32,
}

/// Returns hardware metadata for `shortname`.
#[must_use]
pub fn meta_for(shortname: &str) -> Ps4Meta {
    match shortname {
        "loderndf" | "loderndfa" => Ps4Meta {
            input_kind: Ps4InputKind::Joystick,
            screen_height: 240,
            default_jp4: 0x0001_0000,
        },
        "hotdebut" => {
            Ps4Meta { input_kind: Ps4InputKind::Quiz, screen_height: 240, default_jp4: 0 }
        }
        _ => Ps4Meta { input_kind: Ps4InputKind::Mahjong, screen_height: 224, default_jp4: 0 },
    }
}

const W32_SWAP: RomFlags = RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16);
const W32: RomFlags = RomFlags::GROUP_2_SKIP_2;
const W16_SWAP: RomFlags = RomFlags::SWAP_16;
const PLAIN: RomFlags = RomFlags::NONE;

static HOTGMCK_SET: RomSetDesc = RomSetDesc {
    shortname: "hotgmck",
    parent: None,
    bios: None,
    description: "Taisen Hot Gimmick (Japan)",
    year: "1997",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: PS4_SCREEN_224,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x30_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "2-u23.bin",
                    size: 0x08_0000,
                    crc32: 0x23ed_4aa5,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1-u22.bin",
                    size: 0x08_0000,
                    crc32: 0x5db3_649f,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "prog.bin",
                    size: 0x20_0000,
                    crc32: 0x500f_6b1b,
                    offset: 0x10_0000,
                    flags: W16_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx1",
            total_size: 0x200_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "0l.bin",
                    size: 0x40_0000,
                    crc32: 0x91f9_ba60,
                    offset: 0x000_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "0h.bin",
                    size: 0x40_0000,
                    crc32: 0xbfa8_00b7,
                    offset: 0x000_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "1l.bin",
                    size: 0x40_0000,
                    crc32: 0x4b67_0809,
                    offset: 0x080_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "1h.bin",
                    size: 0x40_0000,
                    crc32: 0xab51_3a4d,
                    offset: 0x080_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "2l.bin",
                    size: 0x40_0000,
                    crc32: 0x1a7d_51e9,
                    offset: 0x100_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "2h.bin",
                    size: 0x40_0000,
                    crc32: 0xbf86_6222,
                    offset: 0x100_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "3l.bin",
                    size: 0x40_0000,
                    crc32: 0xa8a6_46f7,
                    offset: 0x180_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "3h.bin",
                    size: 0x40_0000,
                    crc32: 0x8c32_becd,
                    offset: 0x180_0002,
                    flags: W32,
                },
            ],
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x80_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "snd0.bin",
                    size: 0x40_0000,
                    crc32: 0xc090_d51a,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "snd1.bin",
                    size: 0x40_0000,
                    crc32: 0xc242_43b5,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
            ],
        },
    ],
};

static HGKAIRAK_SET: RomSetDesc = RomSetDesc {
    shortname: "hgkairak",
    parent: None,
    bios: None,
    description: "Taisen Hot Gimmick Kairakuten (Japan)",
    year: "1998",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: PS4_SCREEN_224,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x30_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "2.u23",
                    size: 0x08_0000,
                    crc32: 0x1c1a_034d,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1.u22",
                    size: 0x08_0000,
                    crc32: 0x24b0_4aa2,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "prog.u1",
                    size: 0x10_0000,
                    crc32: 0x83cf_f542,
                    offset: 0x10_0000,
                    flags: W16_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx1",
            total_size: 0x300_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "0l.u2",
                    size: 0x40_0000,
                    crc32: 0xf747_2212,
                    offset: 0x000_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "0h.u11",
                    size: 0x40_0000,
                    crc32: 0x3001_9d0f,
                    offset: 0x000_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "1l.u3",
                    size: 0x40_0000,
                    crc32: 0xf46d_5002,
                    offset: 0x080_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "1h.u12",
                    size: 0x40_0000,
                    crc32: 0x2105_92b6,
                    offset: 0x080_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "2l.u4",
                    size: 0x40_0000,
                    crc32: 0xb98a_df21,
                    offset: 0x100_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "2h.u13",
                    size: 0x40_0000,
                    crc32: 0x8e3d_a1e1,
                    offset: 0x100_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "3l.u5",
                    size: 0x40_0000,
                    crc32: 0xfa7b_a4ed,
                    offset: 0x180_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "3h.u14",
                    size: 0x40_0000,
                    crc32: 0xa5d4_00ea,
                    offset: 0x180_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "4l.u6",
                    size: 0x40_0000,
                    crc32: 0x76c1_0026,
                    offset: 0x200_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "4h.u15",
                    size: 0x40_0000,
                    crc32: 0x799f_0889,
                    offset: 0x200_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "5l.u7",
                    size: 0x40_0000,
                    crc32: 0x4639_ef36,
                    offset: 0x280_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "5h.u16",
                    size: 0x40_0000,
                    crc32: 0x549e_9e9e,
                    offset: 0x280_0002,
                    flags: W32,
                },
            ],
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x80_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "snd0.u10",
                    size: 0x40_0000,
                    crc32: 0x0e8e_5fdf,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "snd1.u19",
                    size: 0x40_0000,
                    crc32: 0xd805_7d2f,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
            ],
        },
    ],
};

static HOTGMCK3_SET: RomSetDesc = RomSetDesc {
    shortname: "hotgmck3",
    parent: None,
    bios: None,
    description: "Taisen Hot Gimmick 3 Digital Surfing (Japan)",
    year: "1999",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: PS4_SCREEN_224,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x30_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "2.u22",
                    size: 0x08_0000,
                    crc32: 0x3b06_a4a3,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1.u23",
                    size: 0x08_0000,
                    crc32: 0x7aad_6b24,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "prog.u1",
                    size: 0x10_0000,
                    crc32: 0x316c_3356,
                    offset: 0x10_0000,
                    flags: W16_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx1",
            total_size: 0x400_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "0l.u2",
                    size: 0x40_0000,
                    crc32: 0xd4bb_d035,
                    offset: 0x000_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "0h.u11",
                    size: 0x40_0000,
                    crc32: 0xe883_2b0b,
                    offset: 0x000_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "1l.u3",
                    size: 0x40_0000,
                    crc32: 0x0842_6cb2,
                    offset: 0x080_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "1h.u12",
                    size: 0x40_0000,
                    crc32: 0x112c_6eea,
                    offset: 0x080_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "2l.u4",
                    size: 0x40_0000,
                    crc32: 0x0f19_7cd4,
                    offset: 0x100_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "2h.u13",
                    size: 0x40_0000,
                    crc32: 0xfc37_808c,
                    offset: 0x100_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "3l.u5",
                    size: 0x40_0000,
                    crc32: 0xc4d0_94dc,
                    offset: 0x180_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "3h.u14",
                    size: 0x40_0000,
                    crc32: 0xef0d_ad0a,
                    offset: 0x180_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "4l.u6",
                    size: 0x40_0000,
                    crc32: 0x5186_790f,
                    offset: 0x200_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "4h.u15",
                    size: 0x40_0000,
                    crc32: 0x187a_6f43,
                    offset: 0x200_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "5l.u7",
                    size: 0x40_0000,
                    crc32: 0xecf1_51f3,
                    offset: 0x280_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "5h.u16",
                    size: 0x40_0000,
                    crc32: 0x720b_f4ec,
                    offset: 0x280_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "6l.u8",
                    size: 0x40_0000,
                    crc32: 0xe490_404d,
                    offset: 0x300_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "6h.u17",
                    size: 0x40_0000,
                    crc32: 0x7e8a_141a,
                    offset: 0x300_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "7l.u9",
                    size: 0x40_0000,
                    crc32: 0x2ec7_8fb2,
                    offset: 0x380_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "7h.u18",
                    size: 0x40_0000,
                    crc32: 0xc173_5612,
                    offset: 0x380_0002,
                    flags: W32,
                },
            ],
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x80_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "snd0.u10",
                    size: 0x40_0000,
                    crc32: 0xd62a_0dba,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "snd1.u19",
                    size: 0x40_0000,
                    crc32: 0x1df9_1fb4,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
            ],
        },
    ],
};

static HOTGM4EV_SET: RomSetDesc = RomSetDesc {
    shortname: "hotgm4ev",
    parent: None,
    bios: None,
    description: "Taisen Hot Gimmick 4 Ever (Japan)",
    year: "2000",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: PS4_SCREEN_224,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x50_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "2.u22",
                    size: 0x08_0000,
                    crc32: 0x3334_c21e,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1.u23",
                    size: 0x08_0000,
                    crc32: 0xb1a1_c643,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "prog.u1",
                    size: 0x40_0000,
                    crc32: 0xad55_6d8e,
                    offset: 0x10_0000,
                    flags: W16_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx1",
            total_size: 0x800_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "0l.u2",
                    size: 0x40_0000,
                    crc32: 0xf659_86f7,
                    offset: 0x000_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "0h.u11",
                    size: 0x40_0000,
                    crc32: 0x51fd_07a9,
                    offset: 0x000_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "1l.u3",
                    size: 0x40_0000,
                    crc32: 0xf59d_21d7,
                    offset: 0x080_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "1h.u12",
                    size: 0x40_0000,
                    crc32: 0x60ea_4797,
                    offset: 0x080_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "2l.u4",
                    size: 0x40_0000,
                    crc32: 0xfbaf_05e3,
                    offset: 0x100_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "2h.u13",
                    size: 0x40_0000,
                    crc32: 0x6128_1612,
                    offset: 0x100_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "3l.u5",
                    size: 0x40_0000,
                    crc32: 0xe2e1_bd9f,
                    offset: 0x180_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "3h.u14",
                    size: 0x40_0000,
                    crc32: 0xc442_6542,
                    offset: 0x180_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "4l.u6",
                    size: 0x40_0000,
                    crc32: 0x7298_a242,
                    offset: 0x200_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "4h.u15",
                    size: 0x40_0000,
                    crc32: 0xfe91_b459,
                    offset: 0x200_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "5l.u7",
                    size: 0x40_0000,
                    crc32: 0xcc71_4a7d,
                    offset: 0x280_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "5h.u16",
                    size: 0x40_0000,
                    crc32: 0x2f14_9cf9,
                    offset: 0x280_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "6l.u8",
                    size: 0x40_0000,
                    crc32: 0xbfe9_7dfe,
                    offset: 0x300_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "6h.u17",
                    size: 0x40_0000,
                    crc32: 0x3473_052a,
                    offset: 0x300_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "7l.u9",
                    size: 0x40_0000,
                    crc32: 0x022a_8a31,
                    offset: 0x380_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "7h.u18",
                    size: 0x40_0000,
                    crc32: 0x77e4_7409,
                    offset: 0x380_0002,
                    flags: W32,
                },
            ],
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x80_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "snd0.u10",
                    size: 0x40_0000,
                    crc32: 0x051e_2fed,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "snd1.u19",
                    size: 0x40_0000,
                    crc32: 0x0de0_232d,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
            ],
        },
    ],
};

static HOTGMCKI_SET: RomSetDesc = RomSetDesc {
    shortname: "hotgmcki",
    parent: None,
    bios: None,
    description: "Mahjong Hot Gimmick Integral (Japan)",
    year: "2001",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: PS4_SCREEN_224,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x30_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "2.u22",
                    size: 0x08_0000,
                    crc32: 0xabc1_92dd,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1.u23",
                    size: 0x08_0000,
                    crc32: 0x8be8_96d0,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "prog.u1",
                    size: 0x20_0000,
                    crc32: 0x9017_ae8e,
                    offset: 0x10_0000,
                    flags: W16_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx1",
            total_size: 0x400_0000,
            fill_byte: 0xFF,
            entries: &[
                RomEntry {
                    name: "0l.u2",
                    size: 0x20_0000,
                    crc32: 0x58ae_45eb,
                    offset: 0x000_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "0l.u2",
                    size: 0x20_0000,
                    crc32: 0x58ae_45eb,
                    offset: 0x040_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "0h.u11",
                    size: 0x20_0000,
                    crc32: 0xd7bb_b929,
                    offset: 0x000_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "0h.u11",
                    size: 0x20_0000,
                    crc32: 0xd7bb_b929,
                    offset: 0x040_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "1l.u3",
                    size: 0x20_0000,
                    crc32: 0x2757_6360,
                    offset: 0x080_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "1l.u3",
                    size: 0x20_0000,
                    crc32: 0x2757_6360,
                    offset: 0x0c0_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "1h.u12",
                    size: 0x20_0000,
                    crc32: 0x7439_a63f,
                    offset: 0x080_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "1h.u12",
                    size: 0x20_0000,
                    crc32: 0x7439_a63f,
                    offset: 0x0c0_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "2l.u4",
                    size: 0x20_0000,
                    crc32: 0xfda6_4e24,
                    offset: 0x100_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "2l.u4",
                    size: 0x20_0000,
                    crc32: 0xfda6_4e24,
                    offset: 0x140_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "2h.u13",
                    size: 0x20_0000,
                    crc32: 0x8be5_4ea6,
                    offset: 0x100_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "2h.u13",
                    size: 0x20_0000,
                    crc32: 0x8be5_4ea6,
                    offset: 0x140_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "3l.u5",
                    size: 0x20_0000,
                    crc32: 0x9250_7b3f,
                    offset: 0x180_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "3l.u5",
                    size: 0x20_0000,
                    crc32: 0x9250_7b3f,
                    offset: 0x1c0_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "3h.u14",
                    size: 0x20_0000,
                    crc32: 0x042b_ef5e,
                    offset: 0x180_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "3h.u14",
                    size: 0x20_0000,
                    crc32: 0x042b_ef5e,
                    offset: 0x1c0_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "4l.u6",
                    size: 0x20_0000,
                    crc32: 0x023b_6d70,
                    offset: 0x200_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "4l.u6",
                    size: 0x20_0000,
                    crc32: 0x023b_6d70,
                    offset: 0x240_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "4h.u15",
                    size: 0x20_0000,
                    crc32: 0x9be7_e8b1,
                    offset: 0x200_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "4h.u15",
                    size: 0x20_0000,
                    crc32: 0x9be7_e8b1,
                    offset: 0x240_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "5l.u7",
                    size: 0x20_0000,
                    crc32: 0x7aa5_4306,
                    offset: 0x280_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "5l.u7",
                    size: 0x20_0000,
                    crc32: 0x7aa5_4306,
                    offset: 0x2c0_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "5h.u16",
                    size: 0x20_0000,
                    crc32: 0xe6b4_8e52,
                    offset: 0x280_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "5h.u16",
                    size: 0x20_0000,
                    crc32: 0xe6b4_8e52,
                    offset: 0x2c0_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "6l.u8",
                    size: 0x20_0000,
                    crc32: 0xdfe6_75e9,
                    offset: 0x300_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "6l.u8",
                    size: 0x20_0000,
                    crc32: 0xdfe6_75e9,
                    offset: 0x340_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "6h.u17",
                    size: 0x20_0000,
                    crc32: 0x4591_9576,
                    offset: 0x300_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "6h.u17",
                    size: 0x20_0000,
                    crc32: 0x4591_9576,
                    offset: 0x340_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "7l.u9",
                    size: 0x20_0000,
                    crc32: 0xcd3a_f598,
                    offset: 0x380_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "7l.u9",
                    size: 0x20_0000,
                    crc32: 0xcd3a_f598,
                    offset: 0x3c0_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "7h.u18",
                    size: 0x20_0000,
                    crc32: 0xa3fd_4ae5,
                    offset: 0x380_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "7h.u18",
                    size: 0x20_0000,
                    crc32: 0xa3fd_4ae5,
                    offset: 0x3c0_0002,
                    flags: W32,
                },
            ],
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x80_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "snd0.u10",
                    size: 0x40_0000,
                    crc32: 0x5f27_5f35,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "snd1.u19",
                    size: 0x40_0000,
                    crc32: 0x9860_8779,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
            ],
        },
    ],
};

static LODERNDF_GFX: &[RomEntry] = &[
    RomEntry { name: "0l.u2", size: 0x80_0000, crc32: 0xccae_855d, offset: 0x000_0000, flags: W32 },
    RomEntry {
        name: "0h.u11",
        size: 0x80_0000,
        crc32: 0x7a14_6c59,
        offset: 0x000_0002,
        flags: W32,
    },
    RomEntry { name: "1l.u3", size: 0x80_0000, crc32: 0x7a9c_d21e, offset: 0x100_0000, flags: W32 },
    RomEntry {
        name: "1h.u12",
        size: 0x80_0000,
        crc32: 0x78f4_0d0d,
        offset: 0x100_0002,
        flags: W32,
    },
];

static LODERNDF_YMF: &[RomEntry] = &[RomEntry {
    name: "snd0.u10",
    size: 0x80_0000,
    crc32: 0x2da3_788f,
    offset: 0x00_0000,
    flags: PLAIN,
}];

static LODERNDF_SET: RomSetDesc = RomSetDesc {
    shortname: "loderndf",
    parent: None,
    bios: None,
    description: "Lode Runner - The Dig Fight (ver. B)",
    year: "2000",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: PS4_SCREEN_240,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x30_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "1b.u23",
                    size: 0x08_0000,
                    crc32: 0xfae9_2286,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "2b.u22",
                    size: 0x08_0000,
                    crc32: 0xfe24_24c0,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc { name: "gfx1", total_size: 0x200_0000, fill_byte: 0, entries: LODERNDF_GFX },
        RomRegionDesc { name: "ymf", total_size: 0x80_0000, fill_byte: 0, entries: LODERNDF_YMF },
    ],
};

static LODERNDFA_SET: RomSetDesc = RomSetDesc {
    shortname: "loderndfa",
    parent: Some("loderndf"),
    bios: None,
    description: "Lode Runner - The Dig Fight (ver. A)",
    year: "2000",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: PS4_SCREEN_240,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x30_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "12.u23",
                    size: 0x08_0000,
                    crc32: 0x661d_372e,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "3.u22",
                    size: 0x08_0000,
                    crc32: 0x0a63_529f,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc { name: "gfx1", total_size: 0x200_0000, fill_byte: 0, entries: LODERNDF_GFX },
        RomRegionDesc { name: "ymf", total_size: 0x80_0000, fill_byte: 0, entries: LODERNDF_YMF },
    ],
};

static HOTDEBUT_SET: RomSetDesc = RomSetDesc {
    shortname: "hotdebut",
    parent: None,
    bios: None,
    description: "Quiz de Idol! Hot Debut (Japan)",
    year: "2000",
    manufacturer: "MOSS / Psikyo",
    driver_id: DRIVER_ID,
    screen: PS4_SCREEN_240,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x30_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "1.u23",
                    size: 0x08_0000,
                    crc32: 0x0b0d_0027,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "2.u22",
                    size: 0x08_0000,
                    crc32: 0xc3b5_180b,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx1",
            total_size: 0x180_0000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "0l.u2",
                    size: 0x40_0000,
                    crc32: 0x15da_9983,
                    offset: 0x000_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "0h.u11",
                    size: 0x40_0000,
                    crc32: 0x76d7_b73f,
                    offset: 0x000_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "1l.u3",
                    size: 0x40_0000,
                    crc32: 0x76ea_3498,
                    offset: 0x080_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "1h.u12",
                    size: 0x40_0000,
                    crc32: 0xa056_859f,
                    offset: 0x080_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "2l.u4",
                    size: 0x40_0000,
                    crc32: 0x9d2d_1bb1,
                    offset: 0x100_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "2h.u13",
                    size: 0x40_0000,
                    crc32: 0xa775_3c4d,
                    offset: 0x100_0002,
                    flags: W32,
                },
            ],
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "snd0.u10",
                size: 0x40_0000,
                crc32: 0xeef2_8aa7,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
    ],
};

/// All audited Psikyo PS4 ROM set descriptors (7 parents, 1 clone).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &HOTGMCK_SET,
    &HGKAIRAK_SET,
    &HOTGMCK3_SET,
    &HOTGM4EV_SET,
    &HOTGMCKI_SET,
    &LODERNDF_SET,
    &LODERNDFA_SET,
    &HOTDEBUT_SET,
];
