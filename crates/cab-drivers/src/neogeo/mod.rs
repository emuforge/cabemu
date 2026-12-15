//! SNK Neo Geo MVS arcade board driver (68000 + Z80 + YM2610 + LSPC + built-in
//! `forge-ng-bios` + audited encrypted cartridge ciphers).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all board driver factories provided by the SNK Neo Geo MVS family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    &[]
}

/// Returns all parent and clone ROM set manifests provided by the SNK Neo Geo MVS family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    Vec::new()
}
