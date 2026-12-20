//! Konami `K056832` / `K054156` late-16-bit arcade board drivers.
//!
//! Covers all 8 Konami `K056832` / `K054156` board families (16 parents, 55 clones = 71 sets):
//! - `moo` - Wild West C.O.W.-Boys of Moo Mesa, Bucky O'Hare, Moo Mesa bootleg (`konami_moo`, 11 sets)
//! - `mystwarr` - Mystic Warriors, Violent Storm, Metamorphic Force, Monster Maulers / Dadandarn,
//!   Martial Champion, Gaiapolis (`konami_mystwarr`, 29 sets)
//! - `xexex` - Xexex / Orius (`konami_xexex`, 4 sets)
//! - `asterix` - Asterix (`konami_asterix`, 5 sets)
//! - `gijoe` - G.I. Joe (`konami_gijoe`, 6 sets)
//! - `lethal` - Lethal Enforcers (`konami_lethal`, 9 sets)
//! - `dbz` - Dragon Ball Z & Dragon Ball Z 2 - Super Battle (`konami_dbz`, 3 sets)
//! - `bishi` - Bishi Bashi Championship Mini Game Senshuken & Super Bishi Bashi Champ (`konami_bishi`, 4 sets)

pub mod asterix;
pub mod bishi;
pub mod common;
pub mod dbz;
pub mod gijoe;
pub mod lethal;
pub mod moo;
pub mod mystwarr;
mod roms;
pub mod xexex;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: moo::DRIVER_ID,
        family_name: "Konami Moo Mesa / Bucky O'Hare (K056832)",
        create: moo::create_driver,
    },
    DriverFactory {
        driver_id: mystwarr::DRIVER_ID,
        family_name: "Konami Pre-GX (Mystic Warriors / Violent Storm / Metamorphic Force / Gaiapolis / Martial Champion)",
        create: mystwarr::create_driver,
    },
    DriverFactory {
        driver_id: xexex::DRIVER_ID,
        family_name: "Konami Xexex / Orius (K056832 + K053250)",
        create: xexex::create_driver,
    },
    DriverFactory {
        driver_id: asterix::DRIVER_ID,
        family_name: "Konami Asterix (K056832 + K053244)",
        create: asterix::create_driver,
    },
    DriverFactory {
        driver_id: gijoe::DRIVER_ID,
        family_name: "Konami G.I. Joe (K056832 + K053246/47)",
        create: gijoe::create_driver,
    },
    DriverFactory {
        driver_id: lethal::DRIVER_ID,
        family_name: "Konami Lethal Enforcers (K056832 + K053244)",
        create: lethal::create_driver,
    },
    DriverFactory {
        driver_id: dbz::DRIVER_ID,
        family_name: "Konami Dragon Ball Z / DBZ 2 (K056832 + 2x K053936)",
        create: dbz::create_driver,
    },
    DriverFactory {
        driver_id: bishi::DRIVER_ID,
        family_name: "Konami Bishi Bashi Champ (K056832 + YMZ280B)",
        create: bishi::create_driver,
    },
];

/// Returns all `K056832`-generation Konami driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for `K056832`-generation Konami boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut sets = Vec::with_capacity(71);
    sets.extend_from_slice(roms::MOO_ROM_SETS);
    sets.extend_from_slice(roms::MYSTWARR_ROM_SETS);
    sets.extend_from_slice(roms::XEXEX_ROM_SETS);
    sets.extend_from_slice(roms::ASTERIX_ROM_SETS);
    sets.extend_from_slice(roms::GIJOE_ROM_SETS);
    sets.extend_from_slice(roms::LETHAL_ROM_SETS);
    sets.extend_from_slice(roms::DBZ_ROM_SETS);
    sets.extend_from_slice(roms::BISHI_ROM_SETS);
    sets
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn k056832_catalog_integrity() {
        let drvs = drivers();
        let sets = rom_sets();
        assert_eq!(drvs.len(), 8, "expected 8 Konami K056832 board drivers");
        assert_eq!(sets.len(), 71, "expected 71 Konami K056832 ROM sets");

        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), drvs.len(), "duplicate driver IDs in k056832");

        let mut names = HashSet::new();
        let mut parents = 0usize;
        for set in &sets {
            assert!(
                names.insert(set.shortname),
                "duplicate ROM shortname in k056832: {}",
                set.shortname
            );
            assert!(
                drv_ids.contains(set.driver_id),
                "unknown driver_id {} on set {}",
                set.driver_id,
                set.shortname
            );
            if set.parent.is_none() {
                parents += 1;
            }
        }
        assert_eq!(parents, 16, "expected 16 parent sets across k056832");

        for set in &sets {
            if let Some(p) = set.parent {
                assert!(
                    names.contains(p),
                    "clone {} references missing parent {}",
                    set.shortname,
                    p
                );
            }
        }
    }
}
