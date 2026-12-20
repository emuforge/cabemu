//! Metro's 68000 boards and the others with Imagetek's video chips: Human's, Excellent System's
//! and Technosoft's.

mod board;
mod games;
mod hyprduel;
mod i4100;
mod i4100_draw;
mod inputs;
mod roms;
mod sound;
#[cfg(test)]
mod tests;

use cab_rom::{LoadedRomSet, RomSetDesc};

use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig};

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: "metro",
        family_name: "Metro / Imagetek I4100, I4220, I4300 68000",
        create: create_metro,
    },
    DriverFactory {
        driver_id: "metro_hyprduel",
        family_name: "Technosoft dual 68000 / Imagetek I4220",
        create: create_hyprduel,
    },
];

fn create_metro(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(board::Metro::new(rom_set, config)?))
}

fn create_hyprduel(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(hyprduel::Hyprduel::new(rom_set, config)?))
}

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    roms::SETS.iter().collect()
}
