//! Golden-age boards (Exidy, 8080, Universal, CVS, Atari 6502 and others).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

mod circus;
mod exidy;
mod starfire;
mod sun;
mod taito8080;
mod victory;

static DRIVERS: &[DriverFactory] = &[
    circus::DRIVER,
    exidy::DRIVER,
    starfire::DRIVER,
    sun::arabian::DRIVER,
    sun::kangaroo::DRIVER,
    taito8080::DRIVER,
    victory::DRIVER,
];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [
        circus::ROM_SETS,
        exidy::ROM_SETS,
        starfire::ROM_SETS,
        sun::ROM_SETS,
        taito8080::ROM_SETS,
        victory::ROM_SETS,
    ]
    .concat()
}
