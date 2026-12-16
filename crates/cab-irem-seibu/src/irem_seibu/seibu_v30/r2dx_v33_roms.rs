//! Static ROM set descriptors for Raiden II New / DX V33 and New Zero Team (`r2dx_v33.cpp`).
//!
//! Reference: MAME `seibu/r2dx_v33.cpp` (BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver identifier for `r2dx_v33` hardware.
pub const DRIVER_ID: &str = "r2dx_v33";

const fn rom(
    name: &'static str,
    size: usize,
    crc32: u32,
    offset: usize,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

static E_0: &[RomEntry] = &[rom("prg.223", 0x400000, 0xB3DBCF98, 0x0, RomFlags::NONE)];
static E_1: &[RomEntry] = &[rom("fix.613", 0x40000, 0x3DA27E39, 0x0, RomFlags::NONE)];
static E_2: &[RomEntry] = &[rom("bg.612", 0x400000, 0x162C61E9, 0x0, RomFlags::NONE)];
static E_3: &[RomEntry] = &[
    rom("obj1.724", 0x400000, 0x7D218985, 0x0, RomFlags::GROUP_2_SKIP_2),
    rom("obj2.725", 0x400000, 0x891B24D6, 0x2, RomFlags::GROUP_2_SKIP_2),
];
static E_4: &[RomEntry] = &[rom("pcm.099", 0x100000, 0x97CA2907, 0x0, RomFlags::NONE)];
static E_5: &[RomEntry] = &[rom("copx_d3.357", 0x20000, 0xFA2CF3AD, 0x0, RomFlags::NONE)];
static E_6: &[RomEntry] =
    &[rom("raidendx_eeprom-r2dx_v33.bin", 0x80, 0x0B34C0CA, 0x0, RomFlags::OPTIONAL)];
static E_7: &[RomEntry] =
    &[rom("raidenii_eeprom-r2dx_v33.bin", 0x80, 0xBA454777, 0x0, RomFlags::OPTIONAL)];
static E_8: &[RomEntry] = &[
    rom("seibu_1.u0224", 0x80000, 0xCE1BCAF4, 0x0, RomFlags::SKIP_1),
    rom("seibu_2.u0226", 0x80000, 0x03F6E32D, 0x1, RomFlags::SKIP_1),
];
static E_9: &[RomEntry] = &[rom("copx-d3.bin", 0x20000, 0xFA2CF3AD, 0x0, RomFlags::NONE)];
static E_10: &[RomEntry] = &[rom("seibu_3.u01019", 0x10000, 0x7EC1FBC3, 0x0, RomFlags::NONE)];
static E_11: &[RomEntry] = &[
    rom("seibu_5.u0616", 0x10000, 0xCE68BA3C, 0x0, RomFlags::SKIP_1),
    rom("seibu_6.u0617", 0x10000, 0xCF44AEA7, 0x1, RomFlags::SKIP_1),
];
static E_12: &[RomEntry] = &[
    rom("back-1", 0x100000, 0x8B7F9219, 0x0, RomFlags::NONE),
    rom("back-2", 0x80000, 0xCE61C952, 0x100000, RomFlags::NONE),
];
static E_13: &[RomEntry] = &[
    rom("obj-1", 0x200000, 0x45BE8029, 0x0, RomFlags::GROUP_2_SKIP_2),
    rom("obj-2", 0x200000, 0xCB61C19D, 0x2, RomFlags::GROUP_2_SKIP_2),
];
static E_14: &[RomEntry] = &[rom("seibu_4.u099", 0x40000, 0x48BE32B1, 0x0, RomFlags::NONE)];
static E_15: &[RomEntry] = &[
    rom("seibu_1.u0224", 0x80000, 0xCB277B46, 0x0, RomFlags::SKIP_1),
    rom("seibu_2.u0226", 0x80000, 0x6DEBBF78, 0x1, RomFlags::SKIP_1),
];
static E_16: &[RomEntry] = &[
    rom("prg1", 0x80000, 0x3C7D9410, 0x0, RomFlags::SKIP_1),
    rom("prg2", 0x80000, 0x6CBA032D, 0x1, RomFlags::SKIP_1),
];
static E_17: &[RomEntry] = &[rom("sound", 0x10000, 0x7EC1FBC3, 0x0, RomFlags::NONE)];
static E_18: &[RomEntry] = &[
    rom("fix1", 0x10000, 0x0C4895B0, 0x0, RomFlags::SKIP_1),
    rom("fix2", 0x10000, 0x07D8E387, 0x1, RomFlags::SKIP_1),
];
static E_19: &[RomEntry] = &[rom("6.pcm", 0x40000, 0x48BE32B1, 0x0, RomFlags::NONE)];
static E_20: &[RomEntry] = &[rom("mt28f800b1.u0230", 0x100000, 0x6AB49D8C, 0x0, RomFlags::NONE)];
static E_21: &[RomEntry] = &[rom("mx27c1000mc.u0366", 0x20000, 0xFA2CF3AD, 0x0, RomFlags::NONE)];
static E_22: &[RomEntry] = &[rom("syz-02.u019", 0x10000, 0x55371073, 0x0, RomFlags::NONE)];
static E_23: &[RomEntry] = &[
    rom("syz-04.u0616", 0x10000, 0x3515A45F, 0x0, RomFlags::SKIP_1),
    rom("syz-03.u0617", 0x10000, 0x02FBF9D7, 0x1, RomFlags::SKIP_1),
];
static E_24: &[RomEntry] = &[
    rom("szy-05.u0614", 0x100000, 0x8B7F9219, 0x0, RomFlags::NONE),
    rom("mt28f400b1.u0619", 0x80000, 0x266ACEE6, 0x100000, RomFlags::NONE),
];
static E_25: &[RomEntry] = &[
    rom("musha_obj-1a.u0729", 0x200000, 0x9B2CF68C, 0x0, RomFlags::GROUP_2_SKIP_2),
    rom("musha_obj-2a.u0730", 0x200000, 0xFCABEE05, 0x2, RomFlags::GROUP_2_SKIP_2),
];
static E_26: &[RomEntry] = &[rom("szy-01.u099", 0x40000, 0x48BE32B1, 0x0, RomFlags::NONE)];

static REG_R2DX_V33: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0x00, entries: E_0 },
    RomRegionDesc { name: "chars", total_size: 0x40000, fill_byte: 0x00, entries: E_1 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_2 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_3 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "math", total_size: 0x20000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "eeprom", total_size: 0x80, fill_byte: 0x00, entries: E_6 },
];
static REG_R2DX_V33_R2: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0x00, entries: E_0 },
    RomRegionDesc { name: "chars", total_size: 0x40000, fill_byte: 0x00, entries: E_1 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_2 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_3 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "math", total_size: 0x20000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "eeprom", total_size: 0x80, fill_byte: 0x00, entries: E_7 },
];
static REG_NZEROTEAM: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_8 },
    RomRegionDesc { name: "math", total_size: 0x20000, fill_byte: 0x00, entries: E_9 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_10 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_11 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0xFF, entries: E_12 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_13 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_14 },
];
static REG_NZEROTEAMA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_15 },
    RomRegionDesc { name: "math", total_size: 0x20000, fill_byte: 0x00, entries: E_9 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_10 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_11 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0xFF, entries: E_12 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_13 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_14 },
];
static REG_NZEROTEAMB: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_16 },
    RomRegionDesc { name: "math", total_size: 0x20000, fill_byte: 0x00, entries: E_9 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_17 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_18 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0xFF, entries: E_12 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_13 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_19 },
];
static REG_ZEROTM2K: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_20 },
    RomRegionDesc { name: "math", total_size: 0x20000, fill_byte: 0x00, entries: E_21 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_22 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_23 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0xFF, entries: E_24 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_25 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_26 },
];

/// All `r2dx_v33` ROM set descriptors (6 sets).
pub static ROM_SETS: &[RomSetDesc] = &[
    RomSetDesc {
        shortname: "r2dx_v33",
        parent: None,
        bios: None,
        description: "Raiden II New / Raiden DX (newer V33 PCB) (Raiden DX EEPROM)",
        year: "1996",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_R2DX_V33,
    },
    RomSetDesc {
        shortname: "r2dx_v33_r2",
        parent: Some("r2dx_v33"),
        bios: None,
        description: "Raiden II New / Raiden DX (newer V33 PCB) (Raiden II EEPROM)",
        year: "1996",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_R2DX_V33_R2,
    },
    RomSetDesc {
        shortname: "nzeroteam",
        parent: Some("zeroteam"),
        bios: None,
        description: "New Zero Team (V33 SYSTEM TYPE_B hardware)",
        year: "1997",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_NZEROTEAM,
    },
    RomSetDesc {
        shortname: "nzeroteama",
        parent: Some("zeroteam"),
        bios: None,
        description: "New Zero Team (V33 SYSTEM TYPE_B hardware, Zhongguo Shantou Yihuang license)",
        year: "1997",
        manufacturer: "Seibu Kaihatsu (Zhongguo Shantou Yihuang license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_NZEROTEAMA,
    },
    RomSetDesc {
        shortname: "nzeroteamb",
        parent: Some("zeroteam"),
        bios: None,
        description: "New Zero Team (V33 SYSTEM TYPE_B hardware, Haoyunlai Trading Company license)",
        year: "1997",
        manufacturer: "Seibu Kaihatsu (Haoyunlai Trading Company license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_NZEROTEAMB,
    },
    RomSetDesc {
        shortname: "zerotm2k",
        parent: Some("zeroteam"),
        bios: None,
        description: "Zero Team 2000",
        year: "2000",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_ZEROTM2K,
    },
];
