//! Tecmo 8-bit Z80 arcade board drivers (`tecmo`, `bombjack`, `solomon`, `tehkanwc`, `senjyo`,
//! `wc90`, `wc90b`, `pbaction`, `tbowl`, `lvcards`).
#![forbid(unsafe_code)]

pub mod bombjack;
pub mod common;
pub mod lvcards;
pub mod pbaction;
pub mod roms;
pub mod senjyo;
pub mod solomon;
pub mod tbowl;
pub mod tecmo;
pub mod tehkanwc;
pub mod wc90;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: tecmo::DRIVER_ID,
        family_name: "Tecmo 8-bit Z80 (Rygar / Gemini Wing / Silk Worm / Back Fire)",
        create: tecmo::create_driver,
    },
    DriverFactory {
        driver_id: bombjack::DRIVER_ID,
        family_name: "Tehkan Bomb Jack / Sega Calorie Kun",
        create: bombjack::create_driver,
    },
    DriverFactory {
        driver_id: solomon::DRIVER_ID,
        family_name: "Tecmo Solomon's Key",
        create: solomon::create_driver,
    },
    DriverFactory {
        driver_id: tehkanwc::DRIVER_ID,
        family_name: "Tehkan World Cup / Gridiron Fight / Tee'd Off",
        create: tehkanwc::create_driver,
    },
    DriverFactory {
        driver_id: senjyo::DRIVER_ID,
        family_name: "Tehkan Senjyo / Star Force / Baluba-louk no Densetsu",
        create: senjyo::create_driver,
    },
    DriverFactory {
        driver_id: wc90::DRIVER_ID_WC90,
        family_name: "Tecmo World Cup '90",
        create: wc90::create_wc90,
    },
    DriverFactory {
        driver_id: wc90::DRIVER_ID_WC90B,
        family_name: "Tecmo World Cup '90 (Bootleg)",
        create: wc90::create_wc90b,
    },
    DriverFactory {
        driver_id: pbaction::DRIVER_ID,
        family_name: "Tehkan Pinball Action",
        create: pbaction::create_driver,
    },
    DriverFactory {
        driver_id: tbowl::DRIVER_ID,
        family_name: "Tecmo Bowl",
        create: tbowl::create_driver,
    },
    DriverFactory {
        driver_id: lvcards::DRIVER_ID,
        family_name: "Tehkan Lovely Cards / Lovely Poker / Pontoon",
        create: lvcards::create_driver,
    },
];

/// Returns all registered Tecmo 8-bit driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Tecmo 8-bit boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    roms::ALL_ROM_SETS.to_vec()
}
