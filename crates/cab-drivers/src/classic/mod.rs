//! Classic early-1980s 2D arcade board drivers (Donkey Kong, Centipede, and
//! Williams classics: Defender, Joust, Robotron).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all board driver factories provided by the Classic family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all parent and clone ROM set manifests provided by the Classic family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
