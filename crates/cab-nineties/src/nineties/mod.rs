//! 1990s 68000 and 68020 boards (Fuuki, Rare, SunA, Unico and others).

pub mod btoads;
mod btoads_roms;
mod btoads_sound;
mod fuuki_sound;
mod fuuki_video;
pub mod fuukifg3;
mod fuukifg3_roms;
mod kit;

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
];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [btoads_roms::ROM_SETS, fuukifg3_roms::ROM_SETS].concat()
}
