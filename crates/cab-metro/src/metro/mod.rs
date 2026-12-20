//! Metro's 68000 boards and the others with Imagetek's video chips: Human's, Excellent System's
//! and Technosoft's.

mod board;
mod games;
mod i4100;
mod i4100_draw;
mod inputs;
mod roms;
mod sound;

use cab_rom::{LoadedRomSet, RomSetDesc};

use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig};

static DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: "metro",
    family_name: "Metro / Imagetek I4100, I4220, I4300 68000",
    create: create_metro,
}];

fn create_metro(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(board::Metro::new(rom_set, config)?))
}

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    roms::SETS.iter().filter(|s| s.driver_id == "metro").collect()
}
