//! Data East DECO 16-bit (M68000 + HuC6280 / Z80 / MC6809E / PIC16C57) arcade board drivers.
//!
//! Covers all 18 non-ARM DECO 16-bit 68000 board families (116 ROM sets total):
//! `cninja`, `rohga`, `cbuster`, `darkseal`, `dassault`, `boogwing`, `dietgo`,
//! `funkyjet`, `lemmings`, `vaportra`, `supbtime`, `tumbleb`, `madmotor`,
//! `dblewing`, `sshangha`, `pktgaldx`, `dreambal`, and `mirage`.

pub mod boogwing;
pub mod boogwing_roms;
pub mod cbuster;
pub mod cbuster_roms;
pub mod cninja;
pub mod cninja_roms;
pub mod common;
pub mod darkseal;
pub mod darkseal_roms;
pub mod dassault;
pub mod dassault_roms;
pub mod dblewing;
pub mod dblewing_roms;
pub mod dietgo;
pub mod dietgo_roms;
pub mod dreambal;
pub mod dreambal_roms;
pub mod funkyjet;
pub mod funkyjet_roms;
pub mod lemmings;
pub mod lemmings_roms;
pub mod madmotor;
pub mod madmotor_roms;
pub mod mirage;
pub mod mirage_roms;
pub mod pktgaldx;
pub mod pktgaldx_roms;
pub mod rohga;
pub mod rohga_roms;
pub mod sshangha;
pub mod sshangha_roms;
pub mod supbtime;
pub mod supbtime_roms;
pub mod tumbleb;
pub mod tumbleb_roms;
pub mod vaportra;
pub mod vaportra_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DECO16_68K_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: cninja::DRIVER_ID,
        family_name: cninja::FAMILY_NAME,
        create: cninja::create_driver,
    },
    DriverFactory {
        driver_id: rohga::DRIVER_ID,
        family_name: rohga::FAMILY_NAME,
        create: rohga::create_driver,
    },
    DriverFactory {
        driver_id: cbuster::DRIVER_ID,
        family_name: cbuster::FAMILY_NAME,
        create: cbuster::create_driver,
    },
    DriverFactory {
        driver_id: darkseal::DRIVER_ID,
        family_name: darkseal::FAMILY_NAME,
        create: darkseal::create_driver,
    },
    DriverFactory {
        driver_id: dassault::DRIVER_ID,
        family_name: dassault::FAMILY_NAME,
        create: dassault::create_driver,
    },
    DriverFactory {
        driver_id: boogwing::DRIVER_ID,
        family_name: boogwing::FAMILY_NAME,
        create: boogwing::create_driver,
    },
    DriverFactory {
        driver_id: dietgo::DRIVER_ID,
        family_name: dietgo::FAMILY_NAME,
        create: dietgo::create_driver,
    },
    DriverFactory {
        driver_id: funkyjet::DRIVER_ID,
        family_name: funkyjet::FAMILY_NAME,
        create: funkyjet::create_driver,
    },
    DriverFactory {
        driver_id: lemmings::DRIVER_ID,
        family_name: lemmings::FAMILY_NAME,
        create: lemmings::create_driver,
    },
    DriverFactory {
        driver_id: vaportra::DRIVER_ID,
        family_name: vaportra::FAMILY_NAME,
        create: vaportra::create_driver,
    },
    DriverFactory {
        driver_id: supbtime::DRIVER_ID,
        family_name: supbtime::FAMILY_NAME,
        create: supbtime::create_driver,
    },
    DriverFactory {
        driver_id: tumbleb::DRIVER_ID,
        family_name: tumbleb::FAMILY_NAME,
        create: tumbleb::create_driver,
    },
    DriverFactory {
        driver_id: madmotor::DRIVER_ID,
        family_name: madmotor::FAMILY_NAME,
        create: madmotor::create_driver,
    },
    DriverFactory {
        driver_id: dblewing::DRIVER_ID,
        family_name: dblewing::FAMILY_NAME,
        create: dblewing::create_driver,
    },
    DriverFactory {
        driver_id: sshangha::DRIVER_ID,
        family_name: sshangha::FAMILY_NAME,
        create: sshangha::create_driver,
    },
    DriverFactory {
        driver_id: pktgaldx::DRIVER_ID,
        family_name: pktgaldx::FAMILY_NAME,
        create: pktgaldx::create_driver,
    },
    DriverFactory {
        driver_id: dreambal::DRIVER_ID,
        family_name: dreambal::FAMILY_NAME,
        create: dreambal::create_driver,
    },
    DriverFactory {
        driver_id: mirage::DRIVER_ID,
        family_name: mirage::FAMILY_NAME,
        create: mirage::create_driver,
    },
];

/// Returns all registered DECO 16-bit 68000 driver factories (18 board families).
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DECO16_68K_DRIVERS
}

/// Returns all static ROM set descriptors for DECO 16-bit 68000 boards (116 ROM sets).
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(116);
    out.extend_from_slice(cninja_roms::ROM_SETS);
    out.extend_from_slice(rohga_roms::ROM_SETS);
    out.extend_from_slice(cbuster_roms::ROM_SETS);
    out.extend_from_slice(darkseal_roms::ROM_SETS);
    out.extend_from_slice(dassault_roms::ROM_SETS);
    out.extend_from_slice(boogwing_roms::ROM_SETS);
    out.extend_from_slice(dietgo_roms::ROM_SETS);
    out.extend_from_slice(funkyjet_roms::ROM_SETS);
    out.extend_from_slice(lemmings_roms::ROM_SETS);
    out.extend_from_slice(vaportra_roms::ROM_SETS);
    out.extend_from_slice(supbtime_roms::ROM_SETS);
    out.extend_from_slice(tumbleb_roms::ROM_SETS);
    out.extend_from_slice(madmotor_roms::ROM_SETS);
    out.extend_from_slice(dblewing_roms::ROM_SETS);
    out.extend_from_slice(sshangha_roms::ROM_SETS);
    out.extend_from_slice(pktgaldx_roms::ROM_SETS);
    out.extend_from_slice(dreambal_roms::ROM_SETS);
    out.extend_from_slice(mirage_roms::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn deco16_68k_catalog_has_all_18_families_and_unique_sets() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 18);
        let sets = rom_sets();
        assert_eq!(sets.len(), 116);

        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 18);

        let mut seen = HashSet::new();
        for set in &sets {
            assert!(
                drv_ids.contains(set.driver_id),
                "ROM set '{}' references unknown driver '{}'",
                set.shortname,
                set.driver_id
            );
            assert!(
                seen.insert(set.shortname.to_ascii_lowercase()),
                "duplicate ROM shortname '{}'",
                set.shortname
            );
        }
    }
}
