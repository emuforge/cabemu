//! Taito Classic Z80 / 6809 arcade board drivers (`taito_l`, `tnzs`, `taitosj`,
//! `arkanoid`, `bublbobl`, `qix`, `taito_roundup`, `tsamurai`, `superqix`, `lkage`).

#[path = "arkanoid.rs"]
pub mod arkanoid;
#[path = "arkanoid_roms.rs"]
pub mod arkanoid_roms;
#[path = "bublbobl.rs"]
pub mod bublbobl;
#[path = "bublbobl_roms.rs"]
pub mod bublbobl_roms;
#[path = "classic_misc.rs"]
pub mod classic_misc;
#[path = "classic_misc_roms.rs"]
pub mod classic_misc_roms;
#[path = "qix.rs"]
pub mod qix;
#[path = "qix_roms.rs"]
pub mod qix_roms;
#[path = "taito_l.rs"]
pub mod taito_l;
#[path = "taito_l_roms.rs"]
pub mod taito_l_roms;
#[path = "taitosj.rs"]
pub mod taitosj;
#[path = "taitosj_roms.rs"]
pub mod taitosj_roms;
#[path = "tnzs.rs"]
pub mod tnzs;
#[path = "tnzs_roms.rs"]
pub mod tnzs_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Static driver factories for all 10 Taito Classic Z80 / 6809 arcade board families.
static CLASSIC_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: taito_l::DRIVER_ID,
        family_name: "Taito L-System",
        create: taito_l::create_driver,
    },
    DriverFactory {
        driver_id: tnzs::DRIVER_ID,
        family_name: "Taito TNZS / SETA001",
        create: tnzs::create_driver,
    },
    DriverFactory {
        driver_id: taitosj::DRIVER_ID,
        family_name: "Taito SJ System",
        create: taitosj::create_driver,
    },
    DriverFactory {
        driver_id: arkanoid::DRIVER_ID,
        family_name: "Taito Arkanoid",
        create: arkanoid::create_driver,
    },
    DriverFactory {
        driver_id: bublbobl::DRIVER_ID,
        family_name: "Taito Bubble Bobble",
        create: bublbobl::create_driver,
    },
    DriverFactory {
        driver_id: qix::DRIVER_ID,
        family_name: "Taito Qix",
        create: qix::create_driver,
    },
    DriverFactory {
        driver_id: classic_misc::ROUNDUP_DRIVER_ID,
        family_name: "Taito Roundup / The Pit",
        create: classic_misc::create_roundup_driver,
    },
    DriverFactory {
        driver_id: classic_misc::TSAMURAI_DRIVER_ID,
        family_name: "Taito Samurai",
        create: classic_misc::create_tsamurai_driver,
    },
    DriverFactory {
        driver_id: classic_misc::SUPERQIX_DRIVER_ID,
        family_name: "Taito Super Qix",
        create: classic_misc::create_superqix_driver,
    },
    DriverFactory {
        driver_id: classic_misc::LKAGE_DRIVER_ID,
        family_name: "Taito Legend of Kage",
        create: classic_misc::create_lkage_driver,
    },
];

/// Returns all registered Taito Classic Z80 / 6809 driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    CLASSIC_DRIVERS
}

/// Returns all static ROM set descriptors for Taito Classic Z80 / 6809 boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(224);
    out.extend_from_slice(taito_l_roms::ROM_SETS);
    out.extend_from_slice(tnzs_roms::ROM_SETS);
    out.extend_from_slice(taitosj_roms::ROM_SETS);
    out.extend_from_slice(arkanoid_roms::ROM_SETS);
    out.extend_from_slice(bublbobl_roms::ROM_SETS);
    out.extend_from_slice(qix_roms::ROM_SETS);
    out.extend_from_slice(classic_misc_roms::ROM_SETS);
    out
}
