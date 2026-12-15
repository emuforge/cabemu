//! Golden Age 2D arcade board drivers (Space Invaders, Pac-Man / Ms. Pac-Man,
//! Galaxian / Galaga, Frogger / Scramble).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all board driver factories provided by the Golden Age family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all parent and clone ROM set manifests provided by the Golden Age family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
