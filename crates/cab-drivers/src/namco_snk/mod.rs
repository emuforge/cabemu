//! Wave 2E-1 Namco and SNK arcade board drivers (Namco System 1, System 86,
//! Mappy, Rally-X, Gaplus, Pac-Land, Sky Kid, Baraduke, Warp & Warp;
//! SNK Pre-NeoGeo, SNK68, Beast Busters, Prehistoric Isle, and Lasso).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered Wave 2E-1 Namco and SNK board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all static ROM set descriptors for Wave 2E-1 Namco and SNK boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
