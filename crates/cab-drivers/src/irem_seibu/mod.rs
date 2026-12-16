//! Wave 3B Track 3C Irem, Seibu Kaihatsu (non-SPI), and Toaplan V25/V30/GP9001
//! arcade board drivers.

pub mod irem_v30;
pub mod irem_z80;
pub mod seibu_classic;
pub mod seibu_v30;
pub mod toaplan_v30;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static ALL_DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all registered Irem, Seibu Kaihatsu (non-SPI), and Toaplan V25/V30/GP9001
/// arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    ALL_DRIVERS
        .get_or_init(|| {
            let mut out = Vec::new();
            out.extend_from_slice(irem_v30::drivers());
            out.extend_from_slice(irem_z80::drivers());
            out.extend_from_slice(seibu_v30::drivers());
            out.extend_from_slice(seibu_classic::drivers());
            out.extend_from_slice(toaplan_v30::drivers());
            out
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for Irem, Seibu Kaihatsu (non-SPI),
/// and Toaplan V25/V30/GP9001 arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(irem_v30::rom_sets());
    out.extend(irem_z80::rom_sets());
    out.extend(seibu_v30::rom_sets());
    out.extend(seibu_classic::rom_sets());
    out.extend(toaplan_v30::rom_sets());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn irem_seibu_manifests_have_no_duplicate_shortnames_and_valid_drivers() {
        let drvs = drivers();
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), drvs.len(), "duplicate driver_id in irem_seibu");

        let sets = rom_sets();
        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate irem_seibu shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown irem_seibu driver '{}'",
                s.shortname,
                s.driver_id
            );
        }

        let global_seen: HashSet<&str> =
            crate::registry::all_rom_sets().iter().map(|s| s.shortname).collect();
        for s in &sets {
            if let Some(parent) = s.parent {
                assert!(
                    global_seen.contains(parent),
                    "clone '{}' references unknown parent '{}'",
                    s.shortname,
                    parent
                );
            }
        }
    }

    #[test]
    fn irem_seibu_has_no_global_shortname_or_driver_collisions() {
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
