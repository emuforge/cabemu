//! Tecmo and Nichibutsu arcade board drivers (Wave 3B Track 3E).
#![forbid(unsafe_code)]

pub mod nichi_16;
pub mod nichi_8;
pub mod tecmo_16;
pub mod tecmo_8;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static ALL_DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all registered Tecmo and Nichibutsu driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    ALL_DRIVERS
        .get_or_init(|| {
            let mut out = Vec::new();
            out.extend_from_slice(tecmo_16::drivers());
            out.extend_from_slice(tecmo_8::drivers());
            out.extend_from_slice(nichi_16::drivers());
            out.extend_from_slice(nichi_8::drivers());
            out
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for Tecmo and Nichibutsu boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(tecmo_16::rom_sets());
    out.extend(tecmo_8::rom_sets());
    out.extend(nichi_16::rom_sets());
    out.extend(nichi_8::rom_sets());
    out
}
