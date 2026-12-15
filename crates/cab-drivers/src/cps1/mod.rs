//! Capcom CPS-1 arcade board drivers (68000 + Z80 + YM2151 + OKI6295, CPS-B
//! per-game mappers, Kabuki Z80 decryption, and built-in QSound HLE).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all board driver factories provided by the Capcom CPS-1 family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all parent and clone ROM set manifests provided by the Capcom CPS-1 family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
