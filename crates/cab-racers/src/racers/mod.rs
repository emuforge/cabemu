//! Racing and sports boards (Pole Position, TX-1, Leland, Taito's scalers).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

pub mod leland;
mod leland_inputs;
mod leland_roms;
mod leland_sound;
mod leland_video;
mod machine;
mod namco_io;
pub mod polepos;
mod polepos_roms;
mod polepos_sound;
mod polepos_video;
mod roms;
mod trace;
pub mod tx1;
mod tx1_math;
mod tx1_roms;
mod tx1_sound;
mod tx1_video;

static DRIVERS: &[DriverFactory] = &[leland::DRIVER, polepos::DRIVER, tx1::DRIVER];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [leland::SETS, polepos::SETS, tx1::SETS].concat()
}
