//! Atari's vector boards: the Digital Vector Generator (Asteroids, Asteroids Deluxe, Lunar
//! Lander) and the Analog Vector Generator (Tempest, Battlezone, Red Baron, Black Widow,
//! Gravitar, Space Duel, Major Havoc, Star Wars, The Empire Strikes Back).

use cab_board::beam;
use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

pub mod asteroid;
mod asteroid_sound;
mod avg;
pub mod avg_board;
mod bwidow;
mod bzone;
mod discrete;
mod dvg;
mod er2055;
mod mathbox;
mod matrix;
mod mc6809;
pub mod mhavoc;
mod mos6502;
mod pad;
mod roms;
pub mod starwars;
mod strokes;
mod tempest;
#[cfg(test)]
mod tests;

/// The picture's size on a 4:3 screen: a full HD screen's height.
pub const WIDTH: usize = 1440;
/// Pixels down.
pub const HEIGHT: usize = 1080;

/// The monitors' brightness for each of the generators' 16 levels. The games draw most lines at
/// half the levels or less (an Asteroids rock is 7), and an operator turns the monitor up until those
/// are bright: the curve is the 0.6th power, which keeps every level apart.
const TONE: [u8; 256] =
    beam::tone(&[0, 50, 76, 97, 115, 132, 147, 161, 175, 188, 200, 211, 223, 234, 245, 255]);

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: asteroid::DRIVER_ID,
        family_name: "Atari Digital Vector Generator",
        create: asteroid::create_driver,
    },
    DriverFactory {
        driver_id: "atari_tempest",
        family_name: "Atari Tempest",
        create: avg_board::create_driver,
    },
    DriverFactory {
        driver_id: "atari_bzone",
        family_name: "Atari Battlezone",
        create: avg_board::create_driver,
    },
    DriverFactory {
        driver_id: "atari_bwidow",
        family_name: "Atari Black Widow",
        create: avg_board::create_driver,
    },
    DriverFactory {
        driver_id: mhavoc::DRIVER_ID,
        family_name: "Atari Major Havoc",
        create: mhavoc::create_driver,
    },
    DriverFactory {
        driver_id: starwars::DRIVER_ID,
        family_name: "Atari Star Wars",
        create: starwars::create_driver,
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
    roms::SETS
        .iter()
        .copied()
        .filter(|s| DRIVERS.iter().any(|d| d.driver_id == s.driver_id))
        .collect()
}
