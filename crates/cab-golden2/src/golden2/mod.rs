//! Golden-age boards (Exidy, 8080, Universal, CVS, Atari 6502 and others).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
