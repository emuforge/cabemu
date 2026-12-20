//! 1980s Z80 and 6809 boards (Taito, Namco, Sanritsu, Alpha and others).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

mod chaknpop;
#[expect(dead_code, reason = "some parts are for boards that are not here yet")]
mod common;
mod flstory;
mod kikikai;
mod tceptor;
mod toypop;

#[cfg(test)]
mod tests;

static DRIVERS: &[DriverFactory] =
    &[chaknpop::DRIVER, flstory::DRIVER, kikikai::DRIVER, tceptor::DRIVER, toypop::DRIVER];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [chaknpop::ROM_SETS, flstory::ROM_SETS, kikikai::ROM_SETS, tceptor::ROM_SETS, toypop::ROM_SETS]
        .concat()
}
