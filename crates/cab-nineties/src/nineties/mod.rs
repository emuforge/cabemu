//! 1990s 68000 and 68020 boards (Fuuki, Rare, SunA, Unico and others).

pub mod aquarium;
mod aquarium_roms;
pub mod battlera;
mod battlera_roms;
pub mod btoads;
mod btoads_roms;
mod btoads_sound;
mod canvas;
pub mod cbasebal;
mod cbasebal_roms;
pub mod drgnmst;
mod drgnmst_roms;
mod excellent_spr;
pub mod exterm;
mod exterm_roms;
mod exterm_sound;
mod fuuki_sound;
mod fuuki_video;
pub mod fuukifg2;
mod fuukifg2_roms;
pub mod fuukifg3;
mod fuukifg3_roms;
pub mod gcpinbal;
mod gcpinbal_roms;
pub mod gunbustr;
mod gunbustr_roms;
pub mod jchan;
mod jchan_roms;
mod kit;
mod konami_pcm;
pub mod mcatadv;
mod mcatadv_roms;
pub mod playmark;
mod playmark_roms;
pub mod policetr;
mod policetr_roms;
pub mod prmrsocr;
mod prmrsocr_roms;
pub mod rungun;
mod rungun_roms;
pub mod shangha3;
mod shangha3_roms;
pub mod silkroad;
mod silkroad_roms;
pub mod silvmil;
mod silvmil_roms;
pub mod slapshot;
mod slapshot_roms;
pub mod sslam;
mod sslam_roms;
pub mod stlforce;
mod stlforce_roms;
pub mod suna16;
mod suna16_roms;
mod suna_sound;
mod taito_picture;
#[cfg(test)]
mod tests;
pub mod unico;
mod unico_roms;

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
    DriverFactory {
        driver_id: unico::DRIVER_ID,
        family_name: "Unico Burglar X",
        create: unico::create_driver,
    },
    DriverFactory {
        driver_id: silkroad::DRIVER_ID,
        family_name: "Unico Silkroad",
        create: silkroad::create_driver,
    },
    DriverFactory {
        driver_id: drgnmst::DRIVER_ID,
        family_name: "Unico Dragon Master",
        create: drgnmst::create_driver,
    },
    DriverFactory {
        driver_id: suna16::DRIVER_ID,
        family_name: "SunA 68000",
        create: suna16::create_driver,
    },
    DriverFactory {
        driver_id: shangha3::DRIVER_ID,
        family_name: "Sun Electronics GA9201",
        create: shangha3::create_driver,
    },
    DriverFactory {
        driver_id: cbasebal::DRIVER_ID,
        family_name: "Capcom Baseball",
        create: cbasebal::create_driver,
    },
    DriverFactory {
        driver_id: battlera::DRIVER_ID,
        family_name: "Data East Battle Rangers",
        create: battlera::create_driver,
    },
    DriverFactory {
        driver_id: gcpinbal::DRIVER_ID,
        family_name: "Excellent System ES-9209B",
        create: gcpinbal::create_driver,
    },
    DriverFactory {
        driver_id: aquarium::DRIVER_ID,
        family_name: "Excellent System ES-9206",
        create: aquarium::create_driver,
    },
    DriverFactory {
        driver_id: jchan::DRIVER_ID,
        family_name: "Kaneko Jackie Chan",
        create: jchan::create_driver,
    },
    DriverFactory {
        driver_id: playmark::DRIVER_ID,
        family_name: "Playmark",
        create: playmark::create_driver,
    },
    DriverFactory {
        driver_id: sslam::DRIVER_ID,
        family_name: "Playmark Super Slam",
        create: sslam::create_driver,
    },
    DriverFactory {
        driver_id: silvmil::DRIVER_ID,
        family_name: "Para Silver Millennium",
        create: silvmil::create_driver,
    },
    DriverFactory {
        driver_id: stlforce::DRIVER_ID,
        family_name: "Electronic Devices",
        create: stlforce::create_driver,
    },
    DriverFactory {
        driver_id: policetr::DRIVER_ID,
        family_name: "P&P Marketing",
        create: policetr::create_driver,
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
        unico_roms::ROM_SETS,
        silkroad_roms::ROM_SETS,
        drgnmst_roms::ROM_SETS,
        suna16_roms::ROM_SETS,
        shangha3_roms::ROM_SETS,
        cbasebal_roms::ROM_SETS,
        battlera_roms::ROM_SETS,
        gcpinbal_roms::ROM_SETS,
        aquarium_roms::ROM_SETS,
        jchan_roms::ROM_SETS,
        playmark_roms::ROM_SETS,
        sslam_roms::ROM_SETS,
        silvmil_roms::ROM_SETS,
        stlforce_roms::ROM_SETS,
        policetr_roms::ROM_SETS,
    ]
    .concat()
}
