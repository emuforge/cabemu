//! Atari raster boards (Gauntlet, Food Fight, Klax and others).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

pub mod eeprom;
pub mod gauntlet;
mod gauntlet_roms;
pub mod motion;
mod roms;
pub mod slapstic;
pub mod sound;
pub mod tiles;
pub mod treads;

static DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: gauntlet::DRIVER_ID,
    family_name: gauntlet::FAMILY_NAME,
    create: gauntlet::create_driver,
}];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [gauntlet::ROM_SETS].into_iter().flatten().collect()
}
