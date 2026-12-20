//! Racing and sports boards (Pole Position, TX-1, Leland, Taito's scalers).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

pub mod amspdwy;
mod amspdwy_roms;
mod chunks;
pub mod cyclwarr;
mod cyclwarr_roms;
pub mod leland;
mod leland_inputs;
mod leland_roms;
mod leland_sound;
mod leland_video;
pub mod lockon;
mod lockon_roms;
mod machine;
mod namco_io;
pub mod namcofl;
mod namcofl_c75;
mod namcofl_roms;
pub mod polepos;
mod polepos_roms;
mod polepos_sound;
mod polepos_video;
mod roms;
pub mod sprint1;
mod sprint1_roms;
pub mod sprint4;
mod sprint4_roms;
pub mod sprint8;
mod sprint8_roms;
pub mod taito020;
mod taito020_roms;
pub mod topspeed;
mod topspeed_roms;
mod trace;
pub mod tx1;
mod tx1_math;
mod tx1_roms;
mod tx1_sound;
mod tx1_video;

static DRIVERS: &[DriverFactory] = &[
    amspdwy::DRIVER,
    cyclwarr::DRIVER,
    leland::DRIVER,
    lockon::DRIVER,
    namcofl::DRIVER,
    polepos::DRIVER,
    sprint1::DRIVER,
    sprint4::DRIVER,
    sprint8::DRIVER,
    taito020::DRIVER,
    topspeed::DRIVER,
    tx1::DRIVER,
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
        amspdwy::SETS,
        cyclwarr::SETS,
        leland::SETS,
        lockon::SETS,
        namcofl::SETS,
        polepos::SETS,
        sprint1::SETS,
        sprint4::SETS,
        sprint8::SETS,
        taito020::SETS,
        topspeed::SETS,
        tx1::SETS,
    ]
    .concat()
}
