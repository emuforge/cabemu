//! Taito 68000 secondary board family drivers (`taito_b`, `taito_z`, `asuka`,
//! `rastan`, `taito_x`, `taito_h`, `darius`, `ninjaw`, `opwolf`, `othunder`,
//! `rbisland`, `volfied`, `warriorb`).

#[path = "asuka.rs"]
pub mod asuka;
#[path = "asuka_roms.rs"]
pub mod asuka_roms;
#[path = "cchip_prog.rs"]
pub mod cchip_prog;
#[path = "early68k.rs"]
pub mod early68k;
#[path = "early68k_roms.rs"]
pub mod early68k_roms;
#[path = "taito_b.rs"]
pub mod taito_b;
#[path = "taito_b_roms.rs"]
pub mod taito_b_roms;
#[path = "taito_z.rs"]
pub mod taito_z;
#[path = "taito_z_roms.rs"]
pub mod taito_z_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Static driver factories for all 13 Taito 68000 secondary arcade board families.
static M68K_SUB_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: taito_b::DRIVER_ID,
        family_name: "Taito B-System",
        create: taito_b::create_driver,
    },
    DriverFactory {
        driver_id: taito_z::DRIVER_ID,
        family_name: "Taito Z-System",
        create: taito_z::create_driver,
    },
    DriverFactory {
        driver_id: asuka::DRIVER_ID,
        family_name: "Taito Asuka",
        create: asuka::create_driver,
    },
    DriverFactory {
        driver_id: early68k::RASTAN_DRIVER_ID,
        family_name: "Taito Rastan",
        create: early68k::create_rastan_driver,
    },
    DriverFactory {
        driver_id: early68k::TAITO_X_DRIVER_ID,
        family_name: "Taito X-System",
        create: early68k::create_taito_x_driver,
    },
    DriverFactory {
        driver_id: early68k::TAITO_H_DRIVER_ID,
        family_name: "Taito H-System",
        create: early68k::create_taito_h_driver,
    },
    DriverFactory {
        driver_id: early68k::RBISLAND_DRIVER_ID,
        family_name: "Taito Rainbow Islands",
        create: early68k::create_rbisland_driver,
    },
    DriverFactory {
        driver_id: early68k::OPWOLF_DRIVER_ID,
        family_name: "Taito Operation Wolf",
        create: early68k::create_opwolf_driver,
    },
    DriverFactory {
        driver_id: early68k::OTHUNDER_DRIVER_ID,
        family_name: "Taito Operation Thunderbolt",
        create: early68k::create_othunder_driver,
    },
    DriverFactory {
        driver_id: early68k::VOLFIED_DRIVER_ID,
        family_name: "Taito Volfied",
        create: early68k::create_volfied_driver,
    },
    DriverFactory {
        driver_id: early68k::DARIUS_DRIVER_ID,
        family_name: "Taito Darius",
        create: early68k::create_darius_driver,
    },
    DriverFactory {
        driver_id: early68k::NINJAW_DRIVER_ID,
        family_name: "Taito Ninja Warriors / Darius II",
        create: early68k::create_ninjaw_driver,
    },
    DriverFactory {
        driver_id: early68k::WARRIORB_DRIVER_ID,
        family_name: "Taito Warrior Blade / Sagaia",
        create: early68k::create_warriorb_driver,
    },
];

/// Returns all registered Taito 68000 secondary board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    M68K_SUB_DRIVERS
}

/// Returns all static ROM set descriptors for Taito 68000 secondary boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(173);
    out.extend_from_slice(taito_b_roms::ROM_SETS);
    out.extend_from_slice(taito_z_roms::ROM_SETS);
    out.extend_from_slice(asuka_roms::ROM_SETS);
    out.extend_from_slice(early68k_roms::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn m68k_sub_catalog_integrity() {
        let factories = drivers();
        let sets = rom_sets();
        assert_eq!(factories.len(), 13);
        assert_eq!(sets.len(), 173);

        let driver_ids: HashSet<&str> = factories.iter().map(|f| f.driver_id).collect();
        assert_eq!(driver_ids.len(), factories.len());

        let mut shortnames = HashSet::new();
        for s in &sets {
            assert!(
                shortnames.insert(s.shortname),
                "duplicate Taito 68k shortname '{}'",
                s.shortname
            );
            assert!(
                driver_ids.contains(s.driver_id),
                "set '{}' references unknown driver_id '{}'",
                s.shortname,
                s.driver_id
            );
        }

        // Verify all parent references resolve within this catalog.
        for s in &sets {
            if let Some(p) = s.parent {
                assert!(
                    shortnames.contains(p),
                    "clone '{}' references missing parent '{p}'",
                    s.shortname
                );
            }
        }
    }
}
