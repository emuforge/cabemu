//! 1980s Z80 and 6809 boards (Taito, Namco, Sanritsu, Alpha and others).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

mod chaknpop;
mod common;
mod flstory;
mod kikikai;
mod toypop;

static DRIVERS: &[DriverFactory] =
    &[chaknpop::DRIVER, flstory::DRIVER, kikikai::DRIVER, toypop::DRIVER];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [chaknpop::ROM_SETS, flstory::ROM_SETS, kikikai::ROM_SETS, toypop::ROM_SETS].concat()
}
