//! Universal, Valadon, UPL, Nihon System, Kyugo, Sun and SNK 6502 boards.

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

pub mod docastle;
mod docastle_crtc;
mod docastle_roms;
pub mod ladybug;
mod ladybug_roms;
pub mod mrdo;
mod mrdo_roms;
mod shared;

static DRIVERS: &[DriverFactory] = &[mrdo::DRIVER, ladybug::DRIVER, docastle::DRIVER];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [mrdo::SETS, ladybug::SETS, docastle::SETS].concat()
}
