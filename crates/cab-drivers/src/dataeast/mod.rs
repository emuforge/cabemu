//! Wave 3B Track 3D Data East (DECO Cassette, DEC8, DEC0, DECO16, DECO32) arcade board drivers.

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered Data East arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all static ROM set descriptors for Data East arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
