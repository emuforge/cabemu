//! Video System, Dooyong, and Alpha68k arcade board drivers.

pub mod alpha68k;
pub mod dooyong;
pub mod vsystem;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static VDA_DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all registered Video System / Dooyong / Alpha68k driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    VDA_DRIVERS
        .get_or_init(|| {
            let mut out = Vec::new();
            out.extend_from_slice(vsystem::drivers());
            out.extend_from_slice(dooyong::drivers());
            out.extend_from_slice(alpha68k::drivers());
            out
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for Video System / Dooyong / Alpha68k boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(vsystem::rom_sets());
    out.extend(dooyong::rom_sets());
    out.extend(alpha68k::rom_sets());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn vda_manifests_have_no_duplicates_or_orphan_clones() {
        let drvs = drivers();
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), drvs.len(), "duplicate driver_id in vda");

        let sets = rom_sets();
        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate vda shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown vda driver '{}'",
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
}
