//! Wave 3B Track 3E mid-90s 2D arcade board drivers (NMK16, Seta/X1-010, Jaleco MegaSys1, Psikyo, Midway).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered mid-90s 2D arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all static ROM set descriptors for mid-90s 2D arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
