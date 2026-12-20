//! Data East ARM boards (DECO32, DECO156 and MLC).
//!
//! - [`captaven`]: Captain America and The Avengers.
//! - [`fghthist`]: Fighter's History and Night Slashers, with [`ace_mix`] for the latter's picture.
//! - [`deco156`]: Osman, Magical Drop, Joe & Mac Returns, Heavy Smash and the like.
//!
//! What they share: the processor's run and memory ([`arm`]), the beam ([`beam`]), input words
//! ([`inputs`]), sound ([`sound`]) and picture helpers ([`video`]). The tilemap, sprite,
//! protection, interrupt and palette chips are `cab-dataeast`'s.

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

pub mod ace_mix;
pub mod arm;
pub mod beam;
pub mod captaven;
mod captaven_roms;
pub mod deco156;
mod deco156_roms;
pub mod fghthist;
mod fghthist_roms;
pub mod inputs;
pub mod sound;
pub mod video;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: captaven::DRIVER_ID,
        family_name: captaven::FAMILY_NAME,
        create: captaven::create_driver,
    },
    DriverFactory {
        driver_id: fghthist::FGHTHIST_ID,
        family_name: "Data East Fighter's History",
        create: fghthist::create_fghthist,
    },
    DriverFactory {
        driver_id: fghthist::NSLASHER_ID,
        family_name: "Data East Night Slashers",
        create: fghthist::create_nslasher,
    },
    DriverFactory {
        driver_id: deco156::SIMPLE_ID,
        family_name: "Data East 156 and Mitchell MT5601",
        create: deco156::create_driver,
    },
    DriverFactory {
        driver_id: deco156::HVYSMSH_ID,
        family_name: "Data East Heavy Smash",
        create: deco156::create_driver,
    },
];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    captaven_roms::ROM_SETS
        .iter()
        .chain(fghthist_roms::ROM_SETS)
        .chain(deco156_roms::ROM_SETS)
        .collect()
}
