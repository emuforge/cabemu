//! Racing and sports boards (Pole Position, TX-1, Leland, Taito's scalers).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

mod machine;
mod namco54;
mod namco_io;
pub mod polepos;
mod polepos_roms;
mod polepos_sound;
mod polepos_video;
mod roms;
mod trace;

static DRIVERS: &[DriverFactory] = &[polepos::DRIVER];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [polepos::SETS].concat()
}
