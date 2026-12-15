//! Namco System 1 and Namco System 86 board drivers.

#[path = "namco_sys_common.rs"]
pub mod namco_sys_common;
#[path = "namcos1.rs"]
pub mod namcos1;
#[path = "namcos1_roms.rs"]
pub mod namcos1_roms;
#[path = "namcos86.rs"]
pub mod namcos86;
#[path = "namcos86_roms.rs"]
pub mod namcos86_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static NAMCO_SYS_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: namcos1::DRIVER_ID,
        family_name: "Namco System 1",
        create: namcos1::create_driver,
    },
    DriverFactory {
        driver_id: namcos86::DRIVER_ID,
        family_name: "Namco System 86",
        create: namcos86::create_driver,
    },
];

/// Returns Namco System 1 and System 86 driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    NAMCO_SYS_DRIVERS
}

/// Returns static ROM set descriptors for Namco System 1 and System 86.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut sets = Vec::with_capacity(namcos1_roms::ALL_SETS.len() + namcos86_roms::ALL_SETS.len());
    sets.extend_from_slice(namcos1_roms::ALL_SETS);
    sets.extend_from_slice(namcos86_roms::ALL_SETS);
    sets
}
