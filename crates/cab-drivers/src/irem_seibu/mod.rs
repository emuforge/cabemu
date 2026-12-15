//! Wave 3B Track 3C Irem (M62/M72/M90/M92/M107) and Seibu (Raiden/SPI) arcade board drivers.

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered Irem and Seibu arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all static ROM set descriptors for Irem and Seibu arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
