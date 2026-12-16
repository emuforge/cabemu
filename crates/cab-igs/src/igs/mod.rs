//! IGS arcade board drivers (`pgm`, `igs011`, `lordgun`, `iqblock`).
//!
//! Covers the IGS PolyGame Master (PGM) cartridge and Cave single-PCB platform
//! (`forge-m68000` + `forge-z80` + `forge-ics2115` + `forge-pgm-bios` +
//! `forge-arm7tdmi`), IGS011 blitter hardware, Lord of Gun / Alien Challenge
//! dual light-gun boards, and I.Q. Block / Grand Tour Z80 hardware.

mod igs011;
mod iqblock;
mod lordgun;
mod pgm;
mod pgm_arm;
mod pgm_crypt;
mod pgm_ics2115;
mod pgm_manifest;
mod pgm_prot;
mod pgm_rtc;
mod pgm_video;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// All registered IGS arcade board driver factories.
static IGS_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: pgm_manifest::DRIVER_ID,
        family_name: pgm_manifest::FAMILY_NAME,
        create: pgm::create_driver,
    },
    DriverFactory {
        driver_id: igs011::DRIVER_ID,
        family_name: igs011::FAMILY_NAME,
        create: igs011::create_driver,
    },
    DriverFactory {
        driver_id: lordgun::DRIVER_ID,
        family_name: lordgun::FAMILY_NAME,
        create: lordgun::create_driver,
    },
    DriverFactory {
        driver_id: iqblock::DRIVER_ID,
        family_name: iqblock::FAMILY_NAME,
        create: iqblock::create_driver,
    },
];

/// Returns all registered IGS arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    IGS_DRIVERS
}

/// Returns all static ROM set descriptors for IGS arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        pgm_manifest::ROM_SETS.len()
            + igs011::ROM_SETS.len()
            + lordgun::ROM_SETS.len()
            + iqblock::ROM_SETS.len(),
    );
    out.extend_from_slice(pgm_manifest::ROM_SETS);
    out.extend_from_slice(igs011::ROM_SETS);
    out.extend_from_slice(lordgun::ROM_SETS);
    out.extend_from_slice(iqblock::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::registry::{all_drivers, all_rom_sets};

    #[test]
    fn igs_catalog_counts_and_global_uniqueness() {
        let igs_drvs = drivers();
        assert_eq!(igs_drvs.len(), 4);

        let igs_sets = rom_sets();
        assert_eq!(pgm_manifest::ROM_SETS.len(), 150);
        assert_eq!(igs011::ROM_SETS.len(), 24);
        assert_eq!(lordgun::ROM_SETS.len(), 4);
        assert_eq!(iqblock::ROM_SETS.len(), 2);
        assert_eq!(igs_sets.len(), 180);

        // Verify zero duplicate driver IDs across the entire registry.
        let mut seen_drivers = HashSet::new();
        for drv in all_drivers() {
            assert!(
                seen_drivers.insert(drv.driver_id),
                "duplicate driver_id in global registry: {}",
                drv.driver_id
            );
        }

        // Verify zero duplicate shortnames across the entire registry and valid parents.
        let all_sets = all_rom_sets();
        let mut seen_shortnames = HashSet::new();
        for set in &all_sets {
            assert!(
                seen_shortnames.insert(set.shortname),
                "duplicate shortname in global registry: {}",
                set.shortname
            );
        }
        for set in &igs_sets {
            assert!(
                seen_drivers.contains(set.driver_id),
                "unknown driver_id {} for {}",
                set.driver_id,
                set.shortname
            );
            if let Some(p) = set.parent {
                assert!(
                    seen_shortnames.contains(p),
                    "clone {} references unknown parent {}",
                    set.shortname,
                    p
                );
            }
        }
    }
}
