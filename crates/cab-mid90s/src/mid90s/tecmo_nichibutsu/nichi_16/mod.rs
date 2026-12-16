//! Nichibutsu 16-bit and NB1414M4/NB1412M2 arcade board drivers (`armedf`, `galivan`, `terracre`, `magmax`).
#![forbid(unsafe_code)]

pub mod armedf;
mod armedf_roms;
mod common;
pub mod galivan;
mod galivan_roms;
pub mod magmax;
pub mod nb1412m2;
pub mod nb1414m4;
pub mod terracre;
mod terracre_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: armedf::DRIVER_ID,
        family_name: "Nichibutsu Armed F / Terra Force / Legion / Sky Robo",
        create: armedf::create_driver,
    },
    DriverFactory {
        driver_id: galivan::DRIVER_ID,
        family_name: "Nichibutsu Galivan / Dangar / Ninja Emaki",
        create: galivan::create_driver,
    },
    DriverFactory {
        driver_id: terracre::DRIVER_ID,
        family_name: "Nichibutsu Terra Cresta / Amazon / Horekid",
        create: terracre::create_driver,
    },
    DriverFactory {
        driver_id: magmax::DRIVER_ID,
        family_name: "Nichibutsu Mag Max",
        create: magmax::create_driver,
    },
];

/// Returns all registered Nichibutsu 16-bit / NB1414M4 / NB1412M2 driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Nichibutsu 16-bit / NB1414M4 / NB1412M2 boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend_from_slice(armedf_roms::ROM_SETS);
    out.extend_from_slice(galivan_roms::ROM_SETS);
    out.extend_from_slice(terracre_roms::ROM_SETS);
    out.extend_from_slice(magmax::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nichi_16_driver_and_rom_set_counts() {
        assert_eq!(drivers().len(), 4);
        let sets = rom_sets();
        assert_eq!(sets.len(), 46);
        let parents = sets.iter().filter(|s| s.parent.is_none()).count();
        let clones = sets.iter().filter(|s| s.parent.is_some()).count();
        assert_eq!(parents, 13);
        assert_eq!(clones, 33);
    }
}
