//! Wave 2D 16-bit shoot-'em-up and arcade board drivers (Cave 68k,
//! Kaneko 16 / Expro02 / Snow Bros, Toaplan 1 / Raizing / Slap Fight /
//! Twin Cobra / Fire Shark, Video System, Dooyong, and Alpha68k).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered Wave 2D 16-bit shmup board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all static ROM set descriptors for Wave 2D 16-bit shmup boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
