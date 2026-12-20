//! Atari raster boards (Gauntlet, Food Fight, Klax and others).

use cab_rom::RomSetDesc;

use crate::registry::{DriverConstructor, DriverFactory};

pub mod blstroid;
mod blstroid_roms;
pub mod common;
pub mod dial;
pub mod eeprom;
pub mod gauntlet;
mod gauntlet_roms;
pub mod klax;
mod klax_roms;
pub mod motion;
mod roms;
pub mod slapstic;
pub mod sound;
pub mod tiles;
pub mod toobin;
mod toobin_roms;
pub mod treads;
pub mod vindictr;
mod vindictr_roms;
pub mod xybots;
mod xybots_roms;

const fn board(
    driver_id: &'static str,
    family_name: &'static str,
    create: DriverConstructor,
) -> DriverFactory {
    DriverFactory { driver_id, family_name, create }
}

static DRIVERS: &[DriverFactory] = &[
    board(blstroid::DRIVER_ID, blstroid::FAMILY_NAME, blstroid::create_driver),
    board(gauntlet::DRIVER_ID, gauntlet::FAMILY_NAME, gauntlet::create_driver),
    board(klax::DRIVER_ID, klax::FAMILY_NAME, klax::create_driver),
    board(toobin::DRIVER_ID, toobin::FAMILY_NAME, toobin::create_driver),
    board(vindictr::DRIVER_ID, vindictr::FAMILY_NAME, vindictr::create_driver),
    board(xybots::DRIVER_ID, xybots::FAMILY_NAME, xybots::create_driver),
];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [
        blstroid::ROM_SETS,
        gauntlet::ROM_SETS,
        klax::ROM_SETS,
        toobin::ROM_SETS,
        vindictr::ROM_SETS,
        xybots::ROM_SETS,
    ]
    .into_iter()
    .flatten()
    .collect()
}
