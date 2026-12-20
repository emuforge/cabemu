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

/// The levels of the YM2151 and the two MSM6295s, from MAME's route gains.
#[must_use]
pub fn levels(ym: f64, oki1: f64, oki2: f64) -> [f64; 3] {
    [ym, oki1, oki2]
}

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
