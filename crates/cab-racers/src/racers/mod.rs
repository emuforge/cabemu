//! Racing and sports boards (Pole Position, TX-1, Leland, Taito's scalers).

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
