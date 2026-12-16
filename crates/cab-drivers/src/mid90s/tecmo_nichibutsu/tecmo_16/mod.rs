//! Tecmo 16-bit M68000 arcade board drivers:
//! `gaiden` (Ninja Gaiden / Shadow Warriors / Wild Fang / Raiga / Dragon Bowl),
//! `tecmo16` (Final Star Force / Riot / Ganbare Ginkun),
//! `spbactn` (Super Pinball Action), and `tecmosys` (Deroon DeroDero / Angel Eyes).
#![forbid(unsafe_code)]

pub mod gaiden;
pub mod roms;
pub mod spbactn;
pub mod tecmo16;
pub mod tecmosys;
pub mod video;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: gaiden::DRIVER_ID,
        family_name: "Tecmo Gaiden / Wild Fang / Raiga / Dragon Bowl",
        create: gaiden::create_driver,
    },
    DriverFactory {
        driver_id: tecmo16::DRIVER_ID,
        family_name: "Tecmo 16-bit (Final Star Force / Riot / Ganbare Ginkun)",
        create: tecmo16::create_driver,
    },
    DriverFactory {
        driver_id: spbactn::DRIVER_ID,
        family_name: "Tecmo Super Pinball Action",
        create: spbactn::create_driver,
    },
    DriverFactory {
        driver_id: tecmosys::DRIVER_ID,
        family_name: "Tecmo System (Deroon DeroDero / Angel Eyes)",
        create: tecmosys::create_driver,
    },
];

/// Returns all registered Tecmo 16-bit driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Tecmo 16-bit boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    roms::ROM_SETS.iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tecmo16_catalog_counts_and_color_decoders() {
        assert_eq!(drivers().len(), 4);
        assert_eq!(rom_sets().len(), 30);
        assert_eq!(video::xbgr444_to_rgba(0x0F00), [0, 0, 255, 255]);
        assert_eq!(video::xbgr444_to_rgba(0x00F0), [0, 255, 0, 255]);
        assert_eq!(video::xbgr444_to_rgba(0x000F), [255, 0, 0, 255]);
        assert_eq!(video::xgrb555_to_rgba(0x7C00), [0, 255, 0, 255]);
        assert_eq!(video::xgrb555_to_rgba(0x03E0), [255, 0, 0, 255]);
        assert_eq!(video::xgrb555_to_rgba(0x001F), [0, 0, 255, 255]);
    }
}
