//! Universal, Valadon, UPL, Nihon System, Kyugo, Sun and SNK 6502 boards.

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

pub mod bagman;
mod bagman_roms;
pub mod docastle;
mod docastle_roms;
pub mod freekick;
mod freekick_roms;
pub mod jack;
mod jack_roms;
pub mod kyugo;
mod kyugo_roms;
pub mod ladybug;
mod ladybug_roms;
pub mod mrdo;
mod mrdo_roms;
pub mod ninjakd2;
mod ninjakd2_roms;
pub mod nova2001;
mod nova2001_roms;
pub mod route16;
mod route16_roms;
mod shared;
pub mod snk6502;
mod snk6502_roms;
mod snk6502_sound;
pub mod xxmissio;
mod xxmissio_roms;

static DRIVERS: &[DriverFactory] = &[
    mrdo::DRIVER,
    ladybug::DRIVER,
    docastle::DRIVER,
    snk6502::DRIVER,
    ninjakd2::DRIVER,
    kyugo::DRIVER,
    route16::DRIVER,
    freekick::DRIVER,
    jack::DRIVER,
    bagman::DRIVER,
    nova2001::DRIVER,
    xxmissio::DRIVER,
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
        mrdo::SETS,
        ladybug::SETS,
        docastle::SETS,
        snk6502::SETS,
        ninjakd2::SETS,
        kyugo::SETS,
        route16::SETS,
        freekick::SETS,
        jack::SETS,
        bagman::SETS,
        nova2001::SETS,
        xxmissio::SETS,
    ]
    .concat()
}
