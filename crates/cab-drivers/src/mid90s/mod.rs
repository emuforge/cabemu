//! Wave 3B Track 3E mid-90s and classic arcade board drivers:
//! NMK16, Jaleco (MegaSys1, Tetris Plus 2, Cisco Heat, classic Z80/68k),
//! Seta 1 / 2, Technos, Tecmo, and Nichibutsu.
#![forbid(unsafe_code)]

pub mod nmk_jaleco;
pub mod seta;
pub mod technos;
pub mod tecmo_nichibutsu;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static ALL_DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all registered mid-90s and classic arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    ALL_DRIVERS
        .get_or_init(|| {
            let mut out = Vec::new();
            out.extend_from_slice(nmk_jaleco::drivers());
            out.extend_from_slice(seta::drivers());
            out.extend_from_slice(technos::drivers());
            out.extend_from_slice(tecmo_nichibutsu::drivers());
            out
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for mid-90s and classic arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(nmk_jaleco::rom_sets());
    out.extend(seta::rom_sets());
    out.extend(technos::rom_sets());
    out.extend(tecmo_nichibutsu::rom_sets());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn mid90s_manifests_have_no_duplicate_shortnames_and_valid_drivers() {
        let drvs = drivers();
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), drvs.len(), "duplicate driver_id in mid90s");

        let sets = rom_sets();
        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate mid90s shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown mid90s driver '{}'",
                s.shortname,
                s.driver_id
            );
            assert!(!s.regions.is_empty(), "ROM set '{}' has zero regions", s.shortname);
        }
        for s in &sets {
            if let Some(parent) = s.parent {
                assert!(
                    seen.contains(parent),
                    "clone '{}' references unknown parent '{}'",
                    s.shortname,
                    parent
                );
            }
        }
    }

    #[test]
    fn mid90s_has_no_global_shortname_or_driver_collisions() {
        let mut all_seen = HashSet::new();
        for s in crate::registry::all_rom_sets() {
            assert!(all_seen.insert(s.shortname), "global duplicate shortname '{}'", s.shortname);
        }
        let mut drv_seen = HashSet::new();
        for d in crate::registry::all_drivers() {
            assert!(drv_seen.insert(d.driver_id), "global duplicate driver_id '{}'", d.driver_id);
        }
    }
}
