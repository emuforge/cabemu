//! Capcom Wave 2A arcade board drivers (CPS-2, Pre-CPS Capcom, and Mitchell).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered Capcom Wave 2A board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all static ROM set descriptors for Capcom Wave 2A boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
