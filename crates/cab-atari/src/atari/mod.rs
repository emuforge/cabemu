//! Atari raster boards (Gauntlet, Food Fight, Klax and others).

use cab_rom::RomSetDesc;

use crate::registry::{DriverConstructor, DriverFactory};

pub mod asic65;
pub mod atarig1;
mod atarig1_roms;
pub mod atarig42;
mod atarig42_roms;
pub mod atarigt;
mod atarigt_roms;
pub mod atarisy1;
mod atarisy1_roms;
pub mod atarisy2;
mod atarisy2_roms;
pub mod atetris;
mod atetris_roms;
pub mod badlands;
mod badlands_roms;
pub mod blstroid;
mod blstroid_roms;
pub mod cage;
pub mod cloak;
mod cloak_roms;
pub mod common;
pub mod cyberbal;
pub mod cyberbal4;
mod cyberbal_roms;
pub mod dial;
pub mod eeprom;
pub mod eprom;
mod eprom_roms;
pub mod foodf;
mod foodf_roms;
pub mod gauntlet;
mod gauntlet_roms;
pub mod jedi;
mod jedi_roms;
pub mod klax;
mod klax_roms;
pub mod motion;
pub mod rampart;
mod rampart_roms;
pub mod rle;
mod roms;
pub mod sac;
pub mod skate;
pub mod skullxbo;
mod skullxbo_roms;
pub mod sound;
pub mod sticks;
pub mod sy1code;
pub mod sy1font;
pub mod sy1os;
pub mod sy1service;
pub mod sy1sound;
pub mod sy1video;
pub mod sy2sound;
pub mod tiles;
pub mod toobin;
mod toobin_roms;
pub mod treads;
pub mod vad;
pub mod vadboards;
mod vadboards_roms;
pub mod vindictr;
mod vindictr_roms;
pub mod xybots;
mod xybots_roms;

const fn board(
    driver_id: &'static str,
    family_name: &'static str,
    create: DriverConstructor,
) -> DriverFactory {
    DriverFactory { driver_id, family_name, create }
}

static DRIVERS: &[DriverFactory] = &[
    board(atarig1::DRIVER_ID, atarig1::FAMILY_NAME, atarig1::create_driver),
    board(atarig42::DRIVER_ID, atarig42::FAMILY_NAME, atarig42::create_driver),
    board(atarigt::DRIVER_ID, atarigt::FAMILY_NAME, atarigt::create_driver),
    board(atarisy1::DRIVER_ID, atarisy1::FAMILY_NAME, atarisy1::create_driver),
    board(atarisy2::DRIVER_ID, atarisy2::FAMILY_NAME, atarisy2::create_driver),
    board(atetris::DRIVER_ID, atetris::FAMILY_NAME, atetris::create_driver),
    board(badlands::DRIVER_ID, badlands::FAMILY_NAME, badlands::create_driver),
    board(blstroid::DRIVER_ID, blstroid::FAMILY_NAME, blstroid::create_driver),
    board(cloak::DRIVER_ID, cloak::FAMILY_NAME, cloak::create_driver),
    board(cyberbal::DRIVER_ID, cyberbal::FAMILY_NAME, cyberbal::create_driver),
    board(cyberbal4::DRIVER_ID, cyberbal4::FAMILY_NAME, cyberbal4::create_driver),
    board(eprom::DRIVER_ID, eprom::FAMILY_NAME, eprom::create_driver),
    board(foodf::DRIVER_ID, foodf::FAMILY_NAME, foodf::create_driver),
    board(gauntlet::DRIVER_ID, gauntlet::FAMILY_NAME, gauntlet::create_driver),
    board(jedi::DRIVER_ID, jedi::FAMILY_NAME, jedi::create_driver),
    board(klax::DRIVER_ID, klax::FAMILY_NAME, klax::create_driver),
    board(rampart::DRIVER_ID, rampart::FAMILY_NAME, rampart::create_driver),
    board(skullxbo::DRIVER_ID, skullxbo::FAMILY_NAME, skullxbo::create_driver),
    board(toobin::DRIVER_ID, toobin::FAMILY_NAME, toobin::create_driver),
    board(vadboards::DRIVER_ID, vadboards::FAMILY_NAME, vadboards::create_driver),
    board(vindictr::DRIVER_ID, vindictr::FAMILY_NAME, vindictr::create_driver),
    board(xybots::DRIVER_ID, xybots::FAMILY_NAME, xybots::create_driver),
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
        atarig1::ROM_SETS,
        atarig42::ROM_SETS,
        atarigt::ROM_SETS,
        atarisy1::ROM_SETS,
        atarisy2::ROM_SETS,
        atetris::ROM_SETS,
        badlands::ROM_SETS,
        blstroid::ROM_SETS,
        cloak::ROM_SETS,
        cyberbal::ROM_SETS,
        cyberbal4::ROM_SETS,
        eprom::ROM_SETS,
        foodf::ROM_SETS,
        gauntlet::ROM_SETS,
        jedi::ROM_SETS,
        klax::ROM_SETS,
        rampart::ROM_SETS,
        skullxbo::ROM_SETS,
        toobin::ROM_SETS,
        vadboards::ROM_SETS,
        vindictr::ROM_SETS,
        xybots::ROM_SETS,
    ]
    .into_iter()
    .flatten()
    .collect()
}
