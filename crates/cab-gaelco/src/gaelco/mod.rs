//! Gaelco and ESD 16-bit boards.

pub mod abm;
mod abm_roms;
pub mod common;
mod crypt;
pub mod esd16;
mod esd16_roms;
mod esd_sound;
mod gae1;
mod gae1_video;
pub mod gaelco2;
mod gaelco2_roms;
mod karnak_sound;
mod mcu;
#[cfg(test)]
mod tests;
pub mod type1;
mod type1_mcu_roms;
mod type1_roms;
mod type1_video;
pub mod xorworld;
mod xorworld_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: type1::DRIVER_ID,
        family_name: "Gaelco 68000 (first video hardware)",
        create: type1::create_driver,
    },
    DriverFactory {
        driver_id: gaelco2::DRIVER_ID,
        family_name: "Gaelco 68000 (GAE1 and CG-1V)",
        create: gaelco2::create_driver,
    },
    DriverFactory {
        driver_id: abm::DRIVER_ID,
        family_name: "ABM 68000",
        create: abm::create_driver,
    },
    DriverFactory {
        driver_id: esd16::DRIVER_ID,
        family_name: "ESD 16-bit",
        create: esd16::create_driver,
    },
    DriverFactory {
        driver_id: xorworld::DRIVER_ID,
        family_name: "Gaelco Xor World",
        create: xorworld::create_driver,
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
    [
        type1_roms::ROM_SETS,
        type1_mcu_roms::ROM_SETS,
        gaelco2_roms::ROM_SETS,
        abm_roms::ROM_SETS,
        esd16_roms::ROM_SETS,
        xorworld_roms::ROM_SETS,
    ]
    .concat()
}
