//! Wave 3B Track 3B Konami classic, 6809/HD6309/052001, and 68000 arcade board drivers.

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered Konami arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all static ROM set descriptors for Konami arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
