//! Wave 3B Track 3A arcade board drivers (IGS PGM and IGS011 hardware).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered IGS arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all static ROM set descriptors for IGS arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
