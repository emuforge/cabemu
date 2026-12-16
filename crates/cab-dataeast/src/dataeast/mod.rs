//! Data East non-ARM arcade board drivers:
//!
//! - [`shared`]: Shared Data East custom ASICs (`deco16ic`, `decospr`, `decbac06`, `decmxc06`,
//!   `deckarn`, `deco_ace`, `deco104`/`deco146` protection, `deco56`/`74`/`102` decryption,
//!   and shared HuC6280/YM2151/OKI6295 sound subsystems)
//! - [`deco16_68k`]: DECO 16-bit 68000 boards (`cninja`, `rohga`, `cbuster`, `darkseal`,
//!   `dassault`, `boogwing`, `dietgo`, `funkyjet`, `lemmings`, `vaportra`, `supbtime`,
//!   `tumbleb`, `madmotor`, `dblewing`, `sshangha`, `pktgaldx`, `dreambal`, `mirage`)
//! - [`dec0_dec8`]: DEC0, DEC8, Karnov, and mid-1980s boards (`dec0`, `dec8`, `karnov`,
//!   `stadhero`, `actfancr`, `thedeep`, `brkthru`, `shootout`, `sidepckt`, `pcktgal`,
//!   `exprraid`, `kchamp`, `metlclsh`, `compgolf`, `firetrap`, `kingofb`, `chanbara`, `bwing`)
//! - [`classic_cass`]: Classic 6502 / DECO CPU-7 / DECO16 / DECO Cassette System boards
//!   (`btime`, `decocass`, `liberate`, `progolf`)

pub mod classic_cass;
pub mod dec0_dec8;
pub mod deco16_68k;
pub mod shared;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered Data East arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    static DRIVERS: std::sync::OnceLock<Vec<DriverFactory>> = std::sync::OnceLock::new();
    DRIVERS.get_or_init(|| {
        let mut out = Vec::new();
        out.extend_from_slice(classic_cass::drivers());
        out.extend_from_slice(dec0_dec8::drivers());
        out.extend_from_slice(deco16_68k::drivers());
        out
    })
}

/// Returns all static ROM set descriptors for Data East arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(classic_cass::rom_sets());
    out.extend(dec0_dec8::rom_sets());
    out.extend(deco16_68k::rom_sets());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::registry::{all_drivers, all_rom_sets};

    #[test]
    fn dataeast_driver_ids_and_shortnames_are_globally_unique() {
        let mut seen_drivers = HashSet::new();
        for drv in all_drivers() {
            assert!(
                seen_drivers.insert(drv.driver_id),
                "duplicate global driver_id: {}",
                drv.driver_id
            );
        }

        let mut seen_sets = HashSet::new();
        for set in all_rom_sets() {
            let key = set.shortname.to_ascii_lowercase();
            assert!(seen_sets.insert(key), "duplicate global ROM shortname: {}", set.shortname);
        }
    }
}
