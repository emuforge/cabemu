//! 1990s 68000 and 68020 boards (Fuuki, Rare, SunA, Unico and others).

pub mod btoads;
mod btoads_roms;
mod btoads_sound;
pub mod exterm;
mod exterm_roms;
mod exterm_sound;
mod fuuki_sound;
mod fuuki_video;
pub mod fuukifg2;
mod fuukifg2_roms;
pub mod fuukifg3;
mod fuukifg3_roms;
pub mod gunbustr;
mod gunbustr_roms;
mod kit;
mod konami_pcm;
pub mod mcatadv;
mod mcatadv_roms;
pub mod prmrsocr;
mod prmrsocr_roms;
pub mod rungun;
mod rungun_roms;
pub mod slapshot;
mod slapshot_roms;
mod taito_picture;
#[cfg(test)]
mod tests;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: btoads::DRIVER_ID,
        family_name: "Rare Battletoads",
        create: btoads::create_driver,
    },
    DriverFactory {
        driver_id: fuukifg3::DRIVER_ID,
        family_name: "Fuuki FG-3",
        create: fuukifg3::create_driver,
    },
    DriverFactory {
        driver_id: fuukifg2::DRIVER_ID,
        family_name: "Fuuki FG-2",
        create: fuukifg2::create_driver,
    },
    DriverFactory {
        driver_id: rungun::DRIVER_ID,
        family_name: "Konami Run and Gun",
        create: rungun::create_driver,
    },
    DriverFactory {
        driver_id: prmrsocr::DRIVER_ID,
        family_name: "Konami Premier Soccer",
        create: prmrsocr::create_driver,
    },
    DriverFactory {
        driver_id: mcatadv::DRIVER_ID,
        family_name: "Wintechno Magical Cat Adventure",
        create: mcatadv::create_driver,
    },
    DriverFactory {
        driver_id: exterm::DRIVER_ID,
        family_name: "Premier Exterminator",
        create: exterm::create_driver,
    },
    DriverFactory {
        driver_id: slapshot::DRIVER_ID,
        family_name: "Taito Slap Shot",
        create: slapshot::create_driver,
    },
    DriverFactory {
        driver_id: gunbustr::DRIVER_ID,
        family_name: "Taito Gunbuster",
        create: gunbustr::create_driver,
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
        btoads_roms::ROM_SETS,
        fuukifg3_roms::ROM_SETS,
        fuukifg2_roms::ROM_SETS,
        rungun_roms::ROM_SETS,
        prmrsocr_roms::ROM_SETS,
        mcatadv_roms::ROM_SETS,
        exterm_roms::ROM_SETS,
        slapshot_roms::ROM_SETS,
        gunbustr_roms::ROM_SETS,
    ]
    .concat()
}
