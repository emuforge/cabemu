//! Cave CV1000-B and CV1000-D boards (SH-3).

mod amm;
mod blend;
mod blitter;
pub mod board;
pub mod manifest;
mod nand;
mod rtc;
mod ymz770;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: manifest::DRIVER_ID,
    family_name: "Cave CV1000",
    create: board::create_driver,
}];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    manifest::ROM_SETS.to_vec()
}
