//! Seibu Kaihatsu's SPI boards: a 386 with two-player cartridges (SXX2C), and the single boards
//! made from them (SXX2E, SXX2F, SXX2G and SYS386I).

pub mod board;
pub mod flash;
pub mod graphics;
pub mod okis;
pub mod roms;
pub mod rtc;
pub mod samples;
pub mod sound;
pub mod video;

#[cfg(test)]
mod tests;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory { driver_id: roms::DRIVER_ID, family_name: "Seibu SPI", create: board::create },
    DriverFactory {
        driver_id: roms::SINGLE_DRIVER_ID,
        family_name: "Seibu SPI single boards",
        create: board::create,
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
    roms::ROM_SETS.iter().collect()
}
