//! 1980s Z80 and 6809 boards (Taito, Namco, Sanritsu, Alpha and others).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

mod common;
mod kikikai;

static DRIVERS: &[DriverFactory] = &[kikikai::DRIVER];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [kikikai::ROM_SETS].concat()
}
