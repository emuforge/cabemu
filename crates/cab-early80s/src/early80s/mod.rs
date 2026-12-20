//! Gottlieb, Stern and Nintendo Punch-Out!! boards.

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

mod gottlieb;
mod punchout;
pub mod stern;

static DRIVERS: &[DriverFactory] = &[gottlieb::DRIVER, punchout::DRIVER, stern::DRIVER];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [gottlieb::ROM_SETS, punchout::ROM_SETS, stern::ROM_SETS].concat()
}
