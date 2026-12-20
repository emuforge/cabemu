//! Data East ARM boards (DECO32, DECO156 and MLC).
//!
//! - [`captaven`]: Captain America and The Avengers.
//!
//! What they share: the processor's run and memory ([`arm`]), the beam ([`beam`]), input words
//! ([`inputs`]), sound ([`sound`]) and picture helpers ([`video`]). The tilemap, sprite,
//! protection, interrupt and palette chips are `cab-dataeast`'s.

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

pub mod arm;
pub mod beam;
pub mod captaven;
mod captaven_roms;
pub mod inputs;
pub mod sound;
pub mod video;

static DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: captaven::DRIVER_ID,
    family_name: captaven::FAMILY_NAME,
    create: captaven::create_driver,
}];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    captaven_roms::ROM_SETS.iter().collect()
}
