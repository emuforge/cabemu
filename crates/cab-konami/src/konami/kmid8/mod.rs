//! Mid-80s Konami custom-ASIC 8-bit, Nemesis/Bubble System, Twin16, and WeCleMan drivers.

pub mod battlnts;
pub mod bladestl;
pub mod combatsc;
pub mod common;
pub mod contra;
pub mod ddribble;
pub mod divebomb;
pub mod fastlane;
pub mod flkatck;
pub mod hcastle;
pub mod hexion;
pub mod jackal;
pub mod labyrunr;
pub mod nemesis;
pub mod rockrage;
pub mod roms_16bit;
pub mod roms_asic8;
pub mod roms_k007121;
pub mod roms_nemesis;
pub mod twin16;
pub mod wecleman;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: contra::DRIVER_ID,
        family_name: "Konami Contra / Gryzor (GX633)",
        create: contra::create_driver,
    },
    DriverFactory {
        driver_id: combatsc::DRIVER_ID,
        family_name: "Konami Combat School (GX611)",
        create: combatsc::create_driver,
    },
    DriverFactory {
        driver_id: flkatck::DRIVER_ID,
        family_name: "Konami Flak Attack / MX5000 (GX669)",
        create: flkatck::create_driver,
    },
    DriverFactory {
        driver_id: hcastle::DRIVER_ID,
        family_name: "Konami Haunted Castle (GX768)",
        create: hcastle::create_driver,
    },
    DriverFactory {
        driver_id: fastlane::DRIVER_ID,
        family_name: "Konami Fast Lane (GX752)",
        create: fastlane::create_driver,
    },
    DriverFactory {
        driver_id: labyrunr::DRIVER_ID,
        family_name: "Konami Labyrinth Runner / Trick Trap (GX771)",
        create: labyrunr::create_driver,
    },
    DriverFactory {
        driver_id: battlnts::DRIVER_ID,
        family_name: "Konami Battlantis / Rack 'em Up (GX777/GX765)",
        create: battlnts::create_driver,
    },
    DriverFactory {
        driver_id: bladestl::DRIVER_ID,
        family_name: "Konami Blades of Steel (GX797)",
        create: bladestl::create_driver,
    },
    DriverFactory {
        driver_id: rockrage::DRIVER_ID,
        family_name: "Konami Rock'n Rage (GX620)",
        create: rockrage::create_driver,
    },
    DriverFactory {
        driver_id: jackal::DRIVER_ID,
        family_name: "Konami Jackal / Top Gunner (GX631)",
        create: jackal::create_driver,
    },
    DriverFactory {
        driver_id: ddribble::DRIVER_ID,
        family_name: "Konami Double Dribble (GX690)",
        create: ddribble::create_driver,
    },
    DriverFactory {
        driver_id: hexion::DRIVER_ID,
        family_name: "Konami Hexion (GX122)",
        create: hexion::create_driver,
    },
    DriverFactory {
        driver_id: divebomb::DRIVER_ID,
        family_name: "Konami Dive Bomber Squad",
        create: divebomb::create_driver,
    },
    DriverFactory {
        driver_id: nemesis::DRIVER_ID,
        family_name: "Konami Nemesis / Salamander / Bubble System (GX400/GX587)",
        create: nemesis::create_driver,
    },
    DriverFactory {
        driver_id: twin16::DRIVER_ID,
        family_name: "Konami Twin16 (GX785/GX687/GX870)",
        create: twin16::create_driver,
    },
    DriverFactory {
        driver_id: wecleman::DRIVER_ID,
        family_name: "Konami WEC Le Mans 24 / Hot Chase (GX602/GX763)",
        create: wecleman::create_driver,
    },
];

/// Returns all mid-80s Konami driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for mid-80s Konami boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend_from_slice(roms_k007121::ROM_SETS);
    out.extend_from_slice(roms_asic8::ROM_SETS);
    out.extend_from_slice(roms_nemesis::ROM_SETS);
    out.extend_from_slice(roms_16bit::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn kmid8_catalog_counts_and_uniqueness() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 16, "expected 16 kmid8 drivers");
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 16, "duplicate driver_id in kmid8");

        let sets = rom_sets();
        assert_eq!(sets.len(), 87, "expected 87 kmid8 ROM sets");
        let parents = sets.iter().filter(|s| s.parent.is_none()).count();
        assert_eq!(parents, 29, "expected 29 kmid8 parent sets");

        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate kmid8 shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown kmid8 driver '{}'",
                s.shortname,
                s.driver_id
            );
        }
    }

    #[test]
    fn kmid8_bubble_system_entries_are_bios_optional() {
        let sets = rom_sets();
        let bubsys = sets.iter().find(|s| s.shortname == "bubsys").expect("bubsys missing");
        for reg in bubsys.regions {
            for e in reg.entries {
                assert!(
                    e.flags.contains(cab_rom::RomFlags::BIOS_OPTIONAL),
                    "bubsys entry '{}' must be BIOS_OPTIONAL",
                    e.name
                );
            }
        }
        for name in ["gradius", "twinbee", "rf2", "gwarrior"] {
            let desc = sets.iter().find(|s| s.shortname == name).expect("bubble set missing");
            let maincpu =
                desc.regions.iter().find(|r| r.name == "maincpu").expect("maincpu missing");
            for e in maincpu.entries {
                assert!(
                    e.flags.contains(cab_rom::RomFlags::BIOS_OPTIONAL),
                    "{name} maincpu entry '{}' must be BIOS_OPTIONAL",
                    e.name
                );
            }
        }
    }
}
