//! Static ROM set manifests for Namco 20 Year Reunion / 25th Anniversary (`namco_20pacgal`,
//! 2 parents + 6 clones).
//!
//! Generated verbatim from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/20pacgal.cpp`

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Native vertical refresh rate (`(73.728 MHz / 4 / 3) / (396 * 256) = 60.6061 Hz`).
pub const REFRESH_HZ: f64 = (73_728_000.0 / 4.0 / 3.0) / (396.0 * 256.0);

const SCREEN: ScreenSpec = ScreenSpec {
    width: 288,
    height: 224,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate90,
};

macro_rules! pacgal_regions {
    ($main_name:expr, $main_crc:expr, $prom_name:expr) => {
        &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x40000,
                fill_byte: 0x00,
                entries: &[RomEntry {
                    name: $main_name,
                    size: 0x40000,
                    crc32: $main_crc,
                    offset: 0x0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "proms",
                total_size: 0x8000,
                fill_byte: 0x00,
                entries: &[RomEntry {
                    name: $prom_name,
                    size: 0x8000,
                    crc32: 0xC19D_9AD0,
                    offset: 0x0,
                    flags: RomFlags::NONE,
                }],
            },
        ]
    };
}

static REGIONS_20PACGAL: &[RomRegionDesc] =
    pacgal_regions!("ms_pac-galaga_v1.08.u13", 0x2EA1_6809, "ms_pac-galaga.u14");
static REGIONS_20PACGALR4: &[RomRegionDesc] =
    pacgal_regions!("ms_pac-galaga_v1.04.u13", 0x6C47_4D2D, "ms_pac-galaga.u14");
static REGIONS_20PACGALR3: &[RomRegionDesc] =
    pacgal_regions!("ms_pac-galaga_v1.03.u13", 0xE13D_CE63, "ms_pac-galaga.u14");
static REGIONS_20PACGALR2: &[RomRegionDesc] =
    pacgal_regions!("ms_pac-galaga_v1.02.u13", 0xB939_F805, "ms_pac-galaga.u14");
static REGIONS_20PACGALR1: &[RomRegionDesc] =
    pacgal_regions!("ms_pac-galaga_v1.01.u13", 0x7715_9582, "ms_pac-galaga.u14");
static REGIONS_20PACGALR0: &[RomRegionDesc] =
    pacgal_regions!("ms_pac-galaga_v1.0.u13", 0x3C92_A269, "ms_pac-galaga.u14");
static REGIONS_25PACMANO: &[RomRegionDesc] =
    pacgal_regions!("pacman_25th_rev2.0.u13", 0x99A5_2784, "pacman_25th.u14");

static REGIONS_25PACMAN: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "flash",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pacman25ver3.u1",
            size: 0x40000,
            crc32: 0x55B0_076E,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pacman_25th.u14",
            size: 0x8000,
            crc32: 0xC19D_9AD0,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// All static ROM set descriptors for `namco_20pacgal`.
pub static ROM_SETS: &[RomSetDesc] = &[
    RomSetDesc {
        shortname: "20pacgal",
        parent: None,
        bios: None,
        description: "Ms. Pac-Man/Galaga - 20th Anniversary Class of 1981 Reunion (V1.08)",
        year: "2000",
        manufacturer: "Namco / Cosmodog",
        driver_id: "namco_20pacgal",
        screen: SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_20PACGAL,
    },
    RomSetDesc {
        shortname: "20pacgalr4",
        parent: Some("20pacgal"),
        bios: None,
        description: "Ms. Pac-Man/Galaga - 20th Anniversary Class of 1981 Reunion (V1.04)",
        year: "2000",
        manufacturer: "Namco / Cosmodog",
        driver_id: "namco_20pacgal",
        screen: SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_20PACGALR4,
    },
    RomSetDesc {
        shortname: "20pacgalr3",
        parent: Some("20pacgal"),
        bios: None,
        description: "Ms. Pac-Man/Galaga - 20th Anniversary Class of 1981 Reunion (V1.03)",
        year: "2000",
        manufacturer: "Namco / Cosmodog",
        driver_id: "namco_20pacgal",
        screen: SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_20PACGALR3,
    },
    RomSetDesc {
        shortname: "20pacgalr2",
        parent: Some("20pacgal"),
        bios: None,
        description: "Ms. Pac-Man/Galaga - 20th Anniversary Class of 1981 Reunion (V1.02)",
        year: "2000",
        manufacturer: "Namco / Cosmodog",
        driver_id: "namco_20pacgal",
        screen: SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_20PACGALR2,
    },
    RomSetDesc {
        shortname: "20pacgalr1",
        parent: Some("20pacgal"),
        bios: None,
        description: "Ms. Pac-Man/Galaga - 20th Anniversary Class of 1981 Reunion (V1.01)",
        year: "2000",
        manufacturer: "Namco / Cosmodog",
        driver_id: "namco_20pacgal",
        screen: SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_20PACGALR1,
    },
    RomSetDesc {
        shortname: "20pacgalr0",
        parent: Some("20pacgal"),
        bios: None,
        description: "Ms. Pac-Man/Galaga - 20th Anniversary Class of 1981 Reunion (V1.00)",
        year: "2000",
        manufacturer: "Namco / Cosmodog",
        driver_id: "namco_20pacgal",
        screen: SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_20PACGALR0,
    },
    RomSetDesc {
        shortname: "25pacman",
        parent: None,
        bios: None,
        description: "Pac-Man - 25th Anniversary Edition (Rev 3.00)",
        year: "2006",
        manufacturer: "Namco / Cosmodog",
        driver_id: "namco_20pacgal",
        screen: SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_25PACMAN,
    },
    RomSetDesc {
        shortname: "25pacmano",
        parent: Some("25pacman"),
        bios: None,
        description: "Pac-Man - 25th Anniversary Edition (Rev 2.00)",
        year: "2005",
        manufacturer: "Namco / Cosmodog",
        driver_id: "namco_20pacgal",
        screen: SCREEN,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS_25PACMANO,
    },
];
