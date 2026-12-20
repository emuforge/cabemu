//! Gottlieb, Stern and Nintendo Punch-Out!! boards.

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

mod gottlieb;

static DRIVERS: &[DriverFactory] = &[gottlieb::DRIVER];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    gottlieb::ROM_SETS.to_vec()
}
