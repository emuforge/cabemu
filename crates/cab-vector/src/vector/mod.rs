//! Sega G80, Cinematronics and other vector boards.

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

pub mod g80;
mod pad;
mod sets;

static DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: g80::DRIVER_ID,
    family_name: "Sega G80 vector",
    create: g80::create_driver,
}];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    g80::roms::SETS.to_vec()
}
