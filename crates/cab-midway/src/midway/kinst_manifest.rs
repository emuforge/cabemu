//! Killer Instinct (`kinst`) ROM set manifests, from audited MAME `mame0289`
//! `src/mame/rare/kinst.cpp` (BSD-3-Clause).
//!
//! MAME lists each boot ROM revision as a BIOS choice of `kinst`, `kinst2` and `kinst2uk`;
//! here each revision is a clone set of its own whose zip holds only its `u98` boot ROM, the
//! sound ROMs and the hard disk coming from the parent.
//!
//! The hard disk is MAME's `DISK_REGION("ata:0:hdd")` of each parent; clones use their parent's.

#![forbid(unsafe_code)]

use cab_rom::{
    DiskDesc, DiskFlags, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
    SetDisks,
};

/// Board driver identifier.
pub const DRIVER_ID: &str = "kinst";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Rare / Midway Killer Instinct";

/// Visible width.
pub const SCREEN_W: u32 = 320;
/// Visible height.
pub const SCREEN_H: u32 = 240;
/// `50 MHz / 8` pixel clock, 406 clocks a line, 261 lines a frame.
pub const REFRESH_HZ: f64 = 6_250_000.0 / (406.0 * 261.0);

const SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const fn rom(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

const fn dcs(name: &'static str, offset: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size: 0x8_0000, crc32, offset, flags: RomFlags::SKIP_1 }
}

static KI_DCS: [RomEntry; 8] = [
    dcs("u10-l1", 0x00_0000, 0xB6CC_155F),
    dcs("u11-l1", 0x20_0000, 0x0B5E_05DF),
    dcs("u12-l1", 0x40_0000, 0xD05C_E6AD),
    dcs("u13-l1", 0x60_0000, 0x7D09_54EA),
    dcs("u33-l1", 0x80_0000, 0x8BBE_4F0C),
    dcs("u34-l1", 0xA0_0000, 0xB2E7_3603),
    dcs("u35-l1", 0xC0_0000, 0x0AAE_F4FC),
    dcs("u36-l1", 0xE0_0000, 0x0577_BB60),
];

static KI2_DCS: [RomEntry; 8] = [
    dcs("ki2_l1.u10", 0x00_0000, 0xFDF6_ED51),
    dcs("ki2_l1.u11", 0x20_0000, 0xF9E7_0024),
    dcs("ki2_l1.u12", 0x40_0000, 0x2994_C199),
    dcs("ki2_l1.u13", 0x60_0000, 0x3FE6_327B),
    dcs("ki2_l1.u33", 0x80_0000, 0x6F4D_CDCF),
    dcs("ki2_l1.u34", 0xA0_0000, 0x5DB4_8206),
    dcs("ki2_l1.u35", 0xC0_0000, 0x7245_CE69),
    dcs("ki2_l1.u36", 0xE0_0000, 0x8920_ACBB),
];

macro_rules! boot {
    ($id:ident, $name:literal, $crc:literal) => {
        static $id: [RomEntry; 1] = [rom($name, 0, 0x8_0000, $crc)];
    };
}

boot!(KINST_BOOT, "ki-l15d.u98", 0x7B65_CA3D);
boot!(KINST14_BOOT, "ki-l14.u98", 0xAFED_B75F);
boot!(KINST13_BOOT, "ki-l13.u98", 0x65F7_EA31);
boot!(KINSTP47_BOOT, "ki-p47.u98", 0x05E6_7BCB);
boot!(KINST15AI_BOOT, "ki_l15di.u98", 0x230F_55FB);
boot!(KINST2_BOOT, "ki2-l14.u98", 0x27D0_285E);
boot!(KINST213_BOOT, "ki2-l13.u98", 0x25EB_DE3B);
boot!(KINST211_BOOT, "ki2-l11.u98", 0x0CB8_DE1E);
boot!(KINST210_BOOT, "ki2-l10.u98", 0xB17B_4B3D);
boot!(KINST214AI_BOOT, "ki2_l14p.u98", 0xD80C_937A);
boot!(KINST2UK_BOOT, "ki2-l14k.u98", 0x9CBD_00A8);

macro_rules! regions {
    ($id:ident, $boot:expr, $dcs:expr) => {
        static $id: [RomRegionDesc; 2] = [
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x8_0000,
                fill_byte: 0xFF,
                entries: $boot,
            },
            RomRegionDesc { name: "dcs", total_size: 0x100_0000, fill_byte: 0xFF, entries: $dcs },
        ];
    };
}

regions!(KINST_REGIONS, &KINST_BOOT, &KI_DCS);
regions!(KINST14_REGIONS, &KINST14_BOOT, &KI_DCS);
regions!(KINST13_REGIONS, &KINST13_BOOT, &KI_DCS);
regions!(KINSTP47_REGIONS, &KINSTP47_BOOT, &KI_DCS);
regions!(KINST15AI_REGIONS, &KINST15AI_BOOT, &KI_DCS);
regions!(KINST2_REGIONS, &KINST2_BOOT, &KI2_DCS);
regions!(KINST213_REGIONS, &KINST213_BOOT, &KI2_DCS);
regions!(KINST211_REGIONS, &KINST211_BOOT, &KI2_DCS);
regions!(KINST210_REGIONS, &KINST210_BOOT, &KI2_DCS);
regions!(KINST214AI_REGIONS, &KINST214AI_BOOT, &KI2_DCS);
regions!(KINST2UK_REGIONS, &KINST2UK_BOOT, &KI2_DCS);

macro_rules! set {
    ($id:ident, $short:literal, $parent:expr, $desc:literal, $year:literal, $regions:expr) => {
        static $id: RomSetDesc = RomSetDesc {
            shortname: $short,
            parent: $parent,
            bios: None,
            description: $desc,
            year: $year,
            manufacturer: "Rare / Nintendo (Midway license)",
            driver_id: DRIVER_ID,
            screen: SCREEN,
            players: 2,
            buttons: 6,
            uses_pointer: false,
            uses_analog: false,
            regions: $regions,
        };
    };
}

set!(KINST, "kinst", None, "Killer Instinct (v1.5d)", "1994", &KINST_REGIONS);
set!(KINST14, "kinst14", Some("kinst"), "Killer Instinct (v1.4)", "1994", &KINST14_REGIONS);
set!(KINST13, "kinst13", Some("kinst"), "Killer Instinct (v1.3)", "1994", &KINST13_REGIONS);
set!(
    KINSTP47,
    "kinstp47",
    Some("kinst"),
    "Killer Instinct (proto v4.7)",
    "1994",
    &KINSTP47_REGIONS
);
set!(
    KINST15AI,
    "kinst15ai",
    Some("kinst"),
    "Killer Instinct (v1.5d AnyIDE)",
    "1994",
    &KINST15AI_REGIONS
);
set!(KINST2, "kinst2", None, "Killer Instinct 2 (v1.4)", "1996", &KINST2_REGIONS);
set!(KINST213, "kinst213", Some("kinst2"), "Killer Instinct 2 (v1.3)", "1996", &KINST213_REGIONS);
set!(KINST211, "kinst211", Some("kinst2"), "Killer Instinct 2 (v1.1)", "1996", &KINST211_REGIONS);
set!(KINST210, "kinst210", Some("kinst2"), "Killer Instinct 2 (v1.0)", "1996", &KINST210_REGIONS);
set!(
    KINST214AI,
    "kinst214ai",
    Some("kinst2"),
    "Killer Instinct 2 (v1.4 AnyIDE)",
    "1996",
    &KINST214AI_REGIONS
);
set!(
    KINST2UK,
    "kinst2uk",
    Some("kinst2"),
    "Killer Instinct 2 (v1.4k, upgrade kit)",
    "1996",
    &KINST2UK_REGIONS
);

/// All Killer Instinct sets: 2 parents and 9 clones.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &KINST,
    &KINST14,
    &KINST13,
    &KINSTP47,
    &KINST15AI,
    &KINST2,
    &KINST213,
    &KINST211,
    &KINST210,
    &KINST214AI,
    &KINST2UK,
];

/// The board's IDE drive, as the set's disk region names it.
pub const HDD_REGION: &str = "ata:0:hdd";

/// The hard disk of each parent set (`DISK_IMAGE`); clones use their parent's.
pub static DISK_SETS: &[SetDisks] = &[
    SetDisks {
        shortname: "kinst",
        disks: &[DiskDesc {
            region: HDD_REGION,
            name: "kinst",
            sha1: "81d833236e994528d1482979261401b198d1ca53",
            flags: DiskFlags::NONE,
        }],
    },
    SetDisks {
        shortname: "kinst2",
        disks: &[DiskDesc {
            region: HDD_REGION,
            name: "kinst2",
            sha1: "e7c9291b4648eae0012ea0cc230731ed4987d1d5",
            flags: DiskFlags::NONE,
        }],
    },
];
