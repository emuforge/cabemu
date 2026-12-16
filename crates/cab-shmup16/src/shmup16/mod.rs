//! Wave 2D 16-bit shoot-'em-up and arcade board drivers (Cave 68k,
//! Kaneko 16 / Expro02 / Snow Bros, Toaplan 1 / Raizing / Slap Fight /
//! Twin Cobra / Fire Shark, Video System, Dooyong, and Alpha68k).

pub mod cave;
pub mod kaneko;
pub mod toaplan;
pub mod vda;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static ALL_DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all registered Wave 2D 16-bit shmup board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    ALL_DRIVERS
        .get_or_init(|| {
            let mut out = Vec::new();
            out.extend_from_slice(cave::drivers());
            out.extend_from_slice(kaneko::drivers());
            out.extend_from_slice(toaplan::drivers());
            out.extend_from_slice(vda::drivers());
            out
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for Wave 2D 16-bit shmup boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(cave::rom_sets());
    out.extend(kaneko::rom_sets());
    out.extend(toaplan::rom_sets());
    out.extend(vda::rom_sets());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn shmup16_manifests_have_no_duplicate_shortnames_and_valid_drivers() {
        let drvs = drivers();
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), drvs.len(), "duplicate driver_id in shmup16");

        let sets = rom_sets();
        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shmup16 shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown shmup16 driver '{}'",
                s.shortname,
                s.driver_id
            );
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
    fn shmup16_has_no_global_shortname_or_driver_collisions() {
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
