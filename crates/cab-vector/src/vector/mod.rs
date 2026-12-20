//! Sega G80, Cinematronics and other vector boards.

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

pub mod aztarac;
pub mod cchasm;
pub mod cinemat;
mod ctc;
pub mod g80;
pub mod omegrace;
mod overlay;
mod pad;
mod psg;
mod ptm;
mod sets;
#[cfg(test)]
mod tests;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: g80::DRIVER_ID,
        family_name: "Sega G80 vector",
        create: g80::create_driver,
    },
    DriverFactory {
        driver_id: g80::raster::DRIVER_ID,
        family_name: "Sega G80 raster",
        create: g80::raster::create_driver,
    },
    DriverFactory {
        driver_id: cinemat::DRIVER_ID,
        family_name: "Cinematronics vector",
        create: cinemat::create_driver,
    },
    DriverFactory {
        driver_id: omegrace::DRIVER_ID,
        family_name: "Omega Race",
        create: omegrace::create_driver,
    },
    DriverFactory {
        driver_id: aztarac::DRIVER_ID,
        family_name: "Aztarac",
        create: aztarac::create_driver,
    },
    DriverFactory {
        driver_id: cchasm::DRIVER_ID,
        family_name: "Cosmic Chasm",
        create: cchasm::create_driver,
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
    let single: &[&RomSetDesc] = &[&omegrace::OMEGRACE, &aztarac::AZTARAC, &cchasm::CCHASM];
    [g80::roms::SETS, g80::raster_roms::SETS, cinemat::roms::SETS, single].concat()
}
