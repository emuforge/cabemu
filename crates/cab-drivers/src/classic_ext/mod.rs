//! Wave 2E-2 extended classic arcade board drivers (remaining Galaxian,
//! Pac-Man, Donkey Kong, Williams, Galaga, 8080bw, and Centipede sets;
//! Vic Dual, Phoenix / Naughty Boy, Crazy Climber, Bally MCR 1/2/3/68k /
//! Astrocade, Mario Bros / Popeye, Zaxxon / Turbo, and Scramble /
//! Super Cobra / Fast Freddie / Space Firebird).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered Wave 2E-2 extended classic board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all static ROM set descriptors for Wave 2E-2 extended classic boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
