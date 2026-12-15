//! Sega Wave 2B arcade board drivers (System 1/2, 16A/B, 18, 24, C2, Hang-On, OutRun,
//! X-Board, Y-Board, and System E).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered Sega Wave 2B board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all static ROM set descriptors for Sega Wave 2B boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
