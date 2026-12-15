//! Taito Wave 2C arcade board drivers (F2, B, Z, L, X, H, TNZS, Asuka, SJ, Arkanoid,
//! Bubble Bobble, Rastan, Darius, Operation Wolf, and Qix).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered Taito Wave 2C board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all static ROM set descriptors for Taito Wave 2C boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
