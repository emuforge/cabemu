//! SNK Pre-NeoGeo (`snk`), SNK68 (`snk68`), Beast Busters (`bbusters`),
//! Prehistoric Isle (`prehisle`), and Lasso (`lasso`) arcade board drivers.

#[path = "bbusters.rs"]
pub mod bbusters;
#[path = "bbusters_roms.rs"]
pub mod bbusters_roms;
#[path = "lasso.rs"]
pub mod lasso;
#[path = "lasso_roms.rs"]
pub mod lasso_roms;
#[path = "prehisle.rs"]
pub mod prehisle;
#[path = "prehisle_roms.rs"]
pub mod prehisle_roms;
#[path = "snk.rs"]
pub mod snk;
#[path = "snk68.rs"]
pub mod snk68;
#[path = "snk68_roms.rs"]
pub mod snk68_roms;
#[path = "snk_roms.rs"]
pub mod snk_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Static driver factories for all 5 SNK pre-NeoGeo arcade board families.
static SNK_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: snk::DRIVER_ID,
        family_name: "SNK Pre-NeoGeo Triple-Z80",
        create: snk::create_driver,
    },
    DriverFactory {
        driver_id: snk68::DRIVER_ID,
        family_name: "SNK 68000 (SNK68 / Alpha68K)",
        create: snk68::create_driver,
    },
    DriverFactory {
        driver_id: bbusters::DRIVER_ID,
        family_name: "SNK Beast Busters",
        create: bbusters::create_driver,
    },
    DriverFactory {
        driver_id: prehisle::DRIVER_ID,
        family_name: "SNK Prehistoric Isle",
        create: prehisle::create_driver,
    },
    DriverFactory {
        driver_id: lasso::DRIVER_ID,
        family_name: "SNK / Jaleco Lasso",
        create: lasso::create_driver,
    },
];

/// Returns SNK pre-NeoGeo board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    SNK_DRIVERS
}

/// Returns static ROM set descriptors for SNK pre-NeoGeo boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut sets = Vec::with_capacity(96);
    sets.extend_from_slice(snk_roms::ROM_SETS);
    sets.extend_from_slice(snk68_roms::ROM_SETS);
    sets.extend_from_slice(bbusters_roms::ROM_SETS);
    sets.extend_from_slice(prehisle_roms::ROM_SETS);
    sets.extend_from_slice(lasso_roms::ROM_SETS);
    sets
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn snk_catalog_integrity_across_all_five_board_families() {
        let factories = drivers();
        let sets = rom_sets();
        assert_eq!(factories.len(), 5);
        assert_eq!(sets.len(), 89);

        let driver_ids: HashSet<&str> = factories.iter().map(|f| f.driver_id).collect();
        assert_eq!(driver_ids.len(), factories.len());

        let mut shortnames = HashSet::new();
        for set in &sets {
            assert!(
                shortnames.insert(set.shortname),
                "duplicate SNK shortname '{}'",
                set.shortname
            );
            assert!(
                driver_ids.contains(set.driver_id),
                "set '{}' references unknown driver_id '{}'",
                set.shortname,
                set.driver_id
            );
        }

        for set in &sets {
            if let Some(parent) = set.parent {
                assert!(
                    shortnames.contains(parent),
                    "clone '{}' references missing parent '{parent}'",
                    set.shortname
                );
            }
        }
    }
}
